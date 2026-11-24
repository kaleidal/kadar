use std::{
    cell::RefCell,
    os::fd::{OwnedFd, RawFd},
    rc::Rc,
};

use anyhow::{Context, Result, anyhow, bail};
use pipewire::{
    self as pw,
    properties::properties,
    spa::{
        self,
        param::{
            ParamType,
            video::{VideoFlags, VideoInfoRaw},
        },
        pod::Pod,
        utils::Direction,
    },
    stream::{Stream, StreamFlags, StreamRc, StreamState},
};

use super::{
    capture::{Connection, Failure},
    format,
    pipeline::{Format, Pipeline, Plane},
};

pub struct Source {
    pub remote: OwnedFd,
    pub node: u32,
}

pub fn connect(
    context: &pw::context::ContextRc,
    source: Source,
    pipeline: Rc<RefCell<Pipeline>>,
    framerate: u32,
    failure: &Failure,
) -> Result<Connection<Rc<RefCell<Pipeline>>>> {
    let formats: Vec<_> = format::FORMATS
        .iter()
        .filter_map(|(video, fourcc)| {
            let modifiers = pipeline.borrow().modifiers(*fourcc);
            (!modifiers.is_empty()).then(|| format::dmabuf(*video, &modifiers, framerate))
        })
        .collect();
    if formats.is_empty() {
        bail!("the GPU can't import any screen format");
    }
    let core = context.connect_fd_rc(source.remote, None)?;
    let stream = StreamRc::new(
        core,
        "Kadar",
        properties! {
            *pw::keys::MEDIA_TYPE => "Video",
            *pw::keys::MEDIA_CATEGORY => "Capture",
            *pw::keys::MEDIA_ROLE => "Screen",
        },
    )?;
    let listener = stream
        .add_local_listener_with_user_data(pipeline)
        .state_changed({
            let failure = failure.clone();
            move |_, _, _, state| {
                if let StreamState::Error(message) = state {
                    failure.report(anyhow!("the screen stream stopped: {message}"));
                }
            }
        })
        .param_changed({
            let failure = failure.clone();
            move |stream, pipeline, id, param| {
                if id != ParamType::Format.as_raw() {
                    return;
                }
                if let Some(param) = param
                    && let Err(error) = negotiated(stream, &mut pipeline.borrow_mut(), param)
                {
                    failure.report(error);
                }
            }
        })
        .remove_buffer(|_, pipeline, buffer| pipeline.borrow_mut().forget(buffer as usize))
        .process({
            let failure = failure.clone();
            move |stream, pipeline| {
                if let Err(error) = process(stream, &mut pipeline.borrow_mut()) {
                    failure.report(error);
                }
            }
        })
        .register()?;
    stream.connect(
        Direction::Input,
        Some(source.node),
        StreamFlags::AUTOCONNECT,
        &mut format::pods(&formats),
    )?;
    Ok(Connection::new(stream, listener))
}

fn negotiated(stream: &Stream, pipeline: &mut Pipeline, param: &Pod) -> Result<()> {
    let mut info = VideoInfoRaw::new();
    info.parse(param)
        .map_err(|error| anyhow!("couldn't read the screen format: {error}"))?;
    if info
        .flags()
        .contains(VideoFlags::MODIFIER_FIXATION_REQUIRED)
    {
        return Ok(());
    }
    if !info.flags().contains(VideoFlags::MODIFIER) {
        bail!("the screen isn't shared as GPU buffers");
    }
    let fourcc = format::drm_fourcc(info.format())
        .with_context(|| format!("the screen is shared as {:?}", info.format()))?;
    let size = info.size();
    pipeline.configure(Format {
        width: size.width,
        height: size.height,
        fourcc,
        modifier: info.modifier(),
    })?;
    stream.update_params(&mut format::pods(&[format::dmabuf_buffers()]))?;
    Ok(())
}

fn process(stream: &Stream, pipeline: &mut Pipeline) -> Result<()> {
    let mut newest = unsafe { stream.dequeue_raw_buffer() };
    if newest.is_null() {
        return Ok(());
    }
    loop {
        let next = unsafe { stream.dequeue_raw_buffer() };
        if next.is_null() {
            break;
        }
        unsafe { stream.queue_raw_buffer(newest) };
        newest = next;
    }
    let result = match unsafe { plane(newest) } {
        Some(plane) => pipeline.frame(newest as usize, plane),
        None => Ok(()),
    };
    unsafe { stream.queue_raw_buffer(newest) };
    result
}

unsafe fn plane(buffer: *mut pw::sys::pw_buffer) -> Option<Plane> {
    let buffer = unsafe { &*(*buffer).buffer };
    if buffer.n_datas == 0 {
        return None;
    }
    let data = unsafe { &*buffer.datas };
    let chunk = unsafe { &*data.chunk };
    let usable = data.type_ == spa::sys::SPA_DATA_DmaBuf
        && chunk.flags & spa::sys::SPA_CHUNK_FLAG_CORRUPTED as i32 == 0;
    usable.then_some(Plane {
        fd: data.fd as RawFd,
        offset: chunk.offset,
        stride: chunk.stride as u32,
    })
}
