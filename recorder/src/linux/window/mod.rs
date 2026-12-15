mod access;
mod buffer;
mod list;
mod pacing;
mod session;
mod toplevels;

use std::{
    cell::RefCell,
    collections::HashMap,
    io::ErrorKind,
    os::fd::{AsRawFd, RawFd},
    rc::Rc,
};

use anyhow::Result;
use pipewire::{
    loop_::{IoSource, Loop},
    spa::support::system::IoFlags,
};
use wayland_client::backend::{ObjectId, WaylandError};
use wayland_client::{
    Connection, Dispatch, EventQueue, QueueHandle,
    globals::{GlobalListContents, registry_queue_init},
    protocol::wl_registry::WlRegistry,
};
use wayland_protocols::{
    ext::{
        foreign_toplevel_list::v1::client::ext_foreign_toplevel_list_v1::ExtForeignToplevelListV1,
        image_capture_source::v1::client::ext_foreign_toplevel_image_capture_source_manager_v1::ExtForeignToplevelImageCaptureSourceManagerV1,
        image_copy_capture::v1::client::ext_image_copy_capture_manager_v1::ExtImageCopyCaptureManagerV1,
    },
    wp::linux_dmabuf::zv1::client::zwp_linux_dmabuf_v1::ZwpLinuxDmabufV1,
};

use super::{capture::Ending, pipeline::Pipeline};
use crate::settings::Game;
use pacing::Pacing;
use session::Recording;
use toplevels::Details;

pub use list::list;

pub struct Window {
    connection: Connection,
    game: Game,
}

pub async fn find(game: Game) -> Result<Option<Window>> {
    Ok(access::connect()
        .await?
        .map(|connection| Window { connection, game }))
}

pub struct Capture<'l> {
    _wayland: IoSource<'l, RawFd>,
    _pacing: IoSource<'l, RawFd>,
}

pub fn capture<'l>(
    events: &'l Loop,
    window: Window,
    pipeline: Rc<RefCell<Pipeline>>,
    framerate: u32,
    ending: &Ending,
) -> Result<Capture<'l>> {
    let (globals, mut queue) = registry_queue_init::<State>(&window.connection)?;
    let handle = queue.handle();
    globals.bind::<ExtForeignToplevelListV1, _, _>(&handle, 1..=1, ())?;
    let mut state = State {
        game: window.game,
        sources: globals.bind(&handle, 1..=1, ())?,
        copies: globals.bind(&handle, 1..=1, ())?,
        dmabuf: globals.bind(&handle, 3..=5, ())?,
        toplevels: HashMap::new(),
        recording: None,
        pipeline,
        pacing: Pacing::new(framerate)?,
        ending: ending.clone(),
    };
    queue.roundtrip(&mut state)?;
    queue.flush()?;
    let wayland = window.connection.backend().poll_fd().as_raw_fd();
    let timer = state.pacing.timer().as_raw_fd();
    let stream = Rc::new(RefCell::new(Stream { queue, state }));
    let watch = |fd, step: fn(&mut Stream) -> Result<()>| {
        let stream = stream.clone();
        let ending = ending.clone();
        events.add_io(fd, IoFlags::IN, move |_| {
            if let Err(error) = step(&mut stream.borrow_mut()) {
                ending.fail(error);
            }
        })
    };
    Ok(Capture {
        _wayland: watch(wayland, Stream::receive),
        _pacing: watch(timer, Stream::tick),
    })
}

pub struct State {
    game: Game,
    sources: ExtForeignToplevelImageCaptureSourceManagerV1,
    copies: ExtImageCopyCaptureManagerV1,
    dmabuf: ZwpLinuxDmabufV1,
    toplevels: HashMap<ObjectId, Details>,
    recording: Option<Recording>,
    pipeline: Rc<RefCell<Pipeline>>,
    pacing: Pacing,
    ending: Ending,
}

impl Drop for State {
    fn drop(&mut self) {
        if let Some(recording) = self.recording.take() {
            recording.end(&mut self.pipeline.borrow_mut());
        }
    }
}

struct Stream {
    queue: EventQueue<State>,
    state: State,
}

impl Stream {
    fn receive(&mut self) -> Result<()> {
        if let Some(guard) = self.queue.prepare_read()
            && let Err(error) = guard.read()
            && !matches!(&error, WaylandError::Io(error) if error.kind() == ErrorKind::WouldBlock)
        {
            return Err(error.into());
        }
        self.queue.dispatch_pending(&mut self.state)?;
        self.queue.flush()?;
        Ok(())
    }

    fn tick(&mut self) -> Result<()> {
        self.state.pacing.elapsed()?;
        self.state.request(&self.queue.handle());
        self.queue.flush()?;
        Ok(())
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for State {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: <WlRegistry as wayland_client::Proxy>::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
