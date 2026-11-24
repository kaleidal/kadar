use std::time::Duration;

use anyhow::Result;
use pipewire::{
    self as pw,
    main_loop::MainLoopRc,
    properties::properties,
    spa::{pod::Pod, utils::Direction},
    stream::{StreamFlags, StreamRc},
};

use crate::linux::audio::raw_format;

const BYTES_PER_SAMPLE: usize = 4;
const GRACE: Duration = Duration::from_secs(2);

struct Playback {
    samples: Vec<f32>,
    position: usize,
    flushed: bool,
}

pub fn play(samples: &[f32], rate: u32) -> Result<()> {
    pw::init();
    let mainloop = MainLoopRc::new(None)?;
    let context = pw::context::ContextRc::new(&mainloop, None)?;
    let core = context.connect_rc(None)?;
    let stream = StreamRc::new(
        core,
        "Kadar",
        properties! {
            *pw::keys::MEDIA_TYPE => "Audio",
            *pw::keys::MEDIA_CATEGORY => "Playback",
            *pw::keys::MEDIA_ROLE => "Notification",
        },
    )?;
    let playback = Playback {
        samples: samples.to_vec(),
        position: 0,
        flushed: false,
    };
    let _listener = stream
        .add_local_listener_with_user_data(playback)
        .process(|stream, playback| {
            if let Some(mut buffer) = stream.dequeue_buffer() {
                let data = &mut buffer.datas_mut()[0];
                let written = data.data().map_or(0, |bytes| {
                    let frames = (bytes.len() / BYTES_PER_SAMPLE)
                        .min(playback.samples.len() - playback.position);
                    for (target, sample) in bytes
                        .as_chunks_mut::<BYTES_PER_SAMPLE>()
                        .0
                        .iter_mut()
                        .zip(&playback.samples[playback.position..][..frames])
                    {
                        target.copy_from_slice(&sample.to_le_bytes());
                    }
                    frames
                });
                playback.position += written;
                let chunk = data.chunk_mut();
                *chunk.offset_mut() = 0;
                *chunk.stride_mut() = BYTES_PER_SAMPLE as i32;
                *chunk.size_mut() = (written * BYTES_PER_SAMPLE) as u32;
            }
            if playback.position == playback.samples.len() && !playback.flushed {
                playback.flushed = true;
                let _ = stream.flush(true);
            }
        })
        .drained({
            let mainloop = mainloop.clone();
            move |_, _| mainloop.quit()
        })
        .register()?;
    let format = raw_format(1);
    stream.connect(
        Direction::Output,
        None,
        StreamFlags::AUTOCONNECT | StreamFlags::MAP_BUFFERS,
        &mut [Pod::from_bytes(&format).expect("serialized pods are valid")],
    )?;
    let timeout = mainloop.loop_().add_timer({
        let mainloop = mainloop.clone();
        move |_| mainloop.quit()
    });
    timeout.update_timer(
        Some(Duration::from_secs_f32(samples.len() as f32 / rate as f32) + GRACE),
        None,
    );
    mainloop.run();
    stream.disconnect()?;
    Ok(())
}
