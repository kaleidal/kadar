use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop};
use wayland_protocols::ext::{
    foreign_toplevel_list::v1::client::ext_foreign_toplevel_handle_v1::ExtForeignToplevelHandleV1,
    image_capture_source::v1::client::{
        ext_foreign_toplevel_image_capture_source_manager_v1::ExtForeignToplevelImageCaptureSourceManagerV1,
        ext_image_capture_source_v1::ExtImageCaptureSourceV1,
    },
    image_copy_capture::v1::client::{
        ext_image_copy_capture_frame_v1::{self, ExtImageCopyCaptureFrameV1},
        ext_image_copy_capture_manager_v1::{ExtImageCopyCaptureManagerV1, Options},
        ext_image_copy_capture_session_v1::{self, ExtImageCopyCaptureSessionV1},
    },
};

use super::{
    State,
    buffer::{Buffer, Constraints},
};
use crate::linux::pipeline::Pipeline;

pub struct Recording {
    session: ExtImageCopyCaptureSessionV1,
    offered: Constraints,
    constraints: Option<Constraints>,
    buffer: Option<Buffer>,
    frame: Option<ExtImageCopyCaptureFrameV1>,
    recorded: bool,
    source: ExtImageCaptureSourceV1,
}

impl Recording {
    pub fn end(self, pipeline: &mut Pipeline) {
        if let Some(frame) = self.frame {
            frame.destroy();
        }
        if let Some(buffer) = self.buffer {
            buffer.release(pipeline);
        }
        self.session.destroy();
        self.source.destroy();
    }
}

impl State {
    pub fn record(&mut self, toplevel: &ExtForeignToplevelHandleV1, queue: &QueueHandle<Self>) {
        let source = self.sources.create_source(toplevel, queue, ());
        self.recording = Some(Recording {
            session: self
                .copies
                .create_session(&source, Options::PaintCursors, queue, ()),
            offered: Constraints::default(),
            constraints: None,
            buffer: None,
            frame: None,
            recorded: false,
            source,
        });
    }

    pub fn request(&mut self, queue: &QueueHandle<Self>) {
        let Some(recording) = self.recording.as_mut() else {
            return;
        };
        let ready = recording.frame.is_none()
            && (recording.buffer.is_some() || recording.constraints.is_some());
        if !ready || !self.pacing.due() {
            return;
        }
        let mut pipeline = self.pipeline.borrow_mut();
        if let Some(constraints) = recording.constraints.take() {
            if let Some(buffer) = recording.buffer.take() {
                buffer.release(&mut pipeline);
            }
            match Buffer::allocate(&constraints, &mut pipeline, &self.dmabuf, queue) {
                Ok(buffer) => recording.buffer = Some(buffer),
                Err(error) => return self.ending.fail(error),
            }
        }
        let buffer = recording.buffer.as_ref().expect("the buffer was allocated");
        let frame = recording.session.create_frame(queue, ());
        frame.attach_buffer(buffer.wayland());
        frame.capture();
        recording.frame = Some(frame);
        self.pacing.requested();
    }

    fn present(&mut self) {
        let recording = self
            .recording
            .as_mut()
            .expect("frames belong to a recording");
        let buffer = recording
            .buffer
            .as_ref()
            .expect("frames are captured into a buffer");
        recording.recorded = true;
        if let Err(error) = self
            .pipeline
            .borrow_mut()
            .frame(buffer.key(), buffer.plane())
        {
            self.ending.fail(error);
        }
    }
}

impl Dispatch<ExtImageCopyCaptureSessionV1, ()> for State {
    fn event(
        state: &mut Self,
        _: &ExtImageCopyCaptureSessionV1,
        event: ext_image_copy_capture_session_v1::Event,
        _: &(),
        _: &Connection,
        queue: &QueueHandle<Self>,
    ) {
        let recording = state
            .recording
            .as_mut()
            .expect("sessions belong to a recording");
        let offered = &mut recording.offered;
        match event {
            ext_image_copy_capture_session_v1::Event::BufferSize { width, height } => {
                (offered.width, offered.height) = (width, height);
            }
            ext_image_copy_capture_session_v1::Event::DmabufDevice { device } => {
                offered.device = device.try_into().ok().map(u64::from_ne_bytes);
            }
            ext_image_copy_capture_session_v1::Event::DmabufFormat { format, modifiers } => {
                let (modifiers, _) = modifiers.as_chunks();
                let modifiers = modifiers.iter().copied().map(u64::from_ne_bytes).collect();
                offered.formats.push((format, modifiers));
            }
            ext_image_copy_capture_session_v1::Event::Done => {
                recording.constraints = Some(std::mem::take(offered));
                state.request(queue);
            }
            ext_image_copy_capture_session_v1::Event::Stopped if recording.recorded => {
                state.ending.finish();
            }
            ext_image_copy_capture_session_v1::Event::Stopped => {
                let recording = state.recording.take().expect("the recording just stopped");
                recording.end(&mut state.pipeline.borrow_mut());
            }
            _ => {}
        }
    }
}

impl Dispatch<ExtImageCopyCaptureFrameV1, ()> for State {
    fn event(
        state: &mut Self,
        frame: &ExtImageCopyCaptureFrameV1,
        event: ext_image_copy_capture_frame_v1::Event,
        _: &(),
        _: &Connection,
        queue: &QueueHandle<Self>,
    ) {
        match event {
            ext_image_copy_capture_frame_v1::Event::Ready => state.present(),
            ext_image_copy_capture_frame_v1::Event::Failed { .. } => {}
            _ => return,
        }
        frame.destroy();
        state
            .recording
            .as_mut()
            .expect("frames belong to a recording")
            .frame = None;
        state.request(queue);
    }
}

delegate_noop!(State: ExtForeignToplevelImageCaptureSourceManagerV1);
delegate_noop!(State: ExtImageCaptureSourceV1);
delegate_noop!(State: ExtImageCopyCaptureManagerV1);
