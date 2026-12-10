use std::{
    cell::RefCell,
    rc::Rc,
    sync::{Arc, Mutex},
    time::Instant,
};

use anyhow::Result;
use pipewire::{
    self as pw,
    main_loop::MainLoopRc,
    stream::{StreamListener, StreamRc},
};

use super::{
    audio::{self, Input},
    pipeline::Pipeline,
    screen,
    window::{self, Window},
};
use crate::{
    encode::Quality,
    output::{Output, Thumbnail},
};
use tokio::sync::oneshot;

pub enum Video {
    Screen(screen::Source),
    Window(Window),
}

pub struct Capture {
    pub video: Video,
    pub framerate: u32,
    pub quality: Quality,
    pub microphone: bool,
    pub output: Arc<Mutex<Output>>,
    pub snapshots: pw::channel::Receiver<oneshot::Sender<Thumbnail>>,
}

#[derive(Clone)]
pub struct Ending {
    error: Rc<RefCell<Option<anyhow::Error>>>,
    mainloop: MainLoopRc,
}

impl Ending {
    pub fn fail(&self, error: anyhow::Error) {
        self.error.borrow_mut().get_or_insert(error);
        self.mainloop.quit();
    }

    pub fn finish(&self) {
        self.mainloop.quit();
    }
}

pub struct Connection<D> {
    stream: StreamRc,
    _listener: StreamListener<D>,
}

impl<D> Connection<D> {
    pub fn new(stream: StreamRc, listener: StreamListener<D>) -> Self {
        Self {
            stream,
            _listener: listener,
        }
    }
}

impl<D> Drop for Connection<D> {
    fn drop(&mut self) {
        let _ = self.stream.disconnect();
    }
}

pub fn run(capture: Capture, quit: pw::channel::Receiver<()>) -> Result<()> {
    pw::init();
    let epoch = Instant::now();
    let mainloop = MainLoopRc::new(None)?;
    let context = pw::context::ContextRc::new(&mainloop, None)?;
    let ending = Ending {
        error: Rc::new(RefCell::new(None)),
        mainloop: mainloop.clone(),
    };

    let pipeline = Rc::new(RefCell::new(Pipeline::new(
        capture.framerate,
        capture.output.clone(),
        capture.quality,
        epoch,
    )?));
    let (_screen, _window) = match capture.video {
        Video::Screen(source) => (
            Some(screen::connect(
                &context,
                source,
                pipeline.clone(),
                capture.framerate,
                &ending,
            )?),
            None,
        ),
        Video::Window(window) => (
            None,
            Some(window::capture(
                mainloop.loop_(),
                window,
                pipeline.clone(),
                capture.framerate,
                &ending,
            )?),
        ),
    };
    let core = context.connect_rc(None)?;
    let mut inputs = vec![Input::Desktop];
    if capture.microphone {
        inputs.push(Input::Microphone);
    }
    let _audio = inputs
        .into_iter()
        .map(|input| audio::connect(&core, input, &capture.output, epoch, &ending))
        .collect::<Result<Vec<_>>>()?;

    let repeats = mainloop.loop_().add_timer({
        let pipeline = pipeline.clone();
        let ending = ending.clone();
        move |_| {
            if let Err(error) = pipeline.borrow_mut().repeat() {
                ending.fail(error);
            }
        }
    });
    let interval = pipeline.borrow().interval();
    repeats
        .update_timer(Some(interval), Some(interval))
        .into_result()?;
    let _snapshots = capture.snapshots.attach(mainloop.loop_(), {
        move |reply: oneshot::Sender<Thumbnail>| match pipeline.borrow().thumbnail() {
            Ok(Some(thumbnail)) => {
                let _ = reply.send(thumbnail);
            }
            Ok(None) => {}
            Err(error) => eprintln!("Couldn't capture a thumbnail: {error:#}"),
        }
    });
    let _quit = quit.attach(mainloop.loop_(), {
        let mainloop = mainloop.clone();
        move |()| mainloop.quit()
    });
    mainloop.run();
    ending.error.take().map_or(Ok(()), Err)
}
