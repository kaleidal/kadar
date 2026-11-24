use std::{
    sync::{Arc, Mutex},
    time::Instant,
};

use anyhow::{Result, anyhow};
use pipewire::{
    self as pw,
    core::CoreRc,
    properties::properties,
    spa::{
        param::{
            ParamType,
            audio::{AudioFormat, AudioInfoRaw},
        },
        pod::{Object, Pod, Value, serialize::PodSerializer},
        sys::{SPA_AUDIO_CHANNEL_FL, SPA_AUDIO_CHANNEL_FR, SPA_AUDIO_CHANNEL_MONO},
        utils::{Direction, SpaTypes},
    },
    stream::{Stream, StreamFlags, StreamRc, StreamState},
};

use super::capture::{Connection, Failure};
use crate::{
    encode::opus::{Encoder, SAMPLE_RATE, samples_duration},
    replay::Replay,
};

#[derive(Clone, Copy)]
pub enum Input {
    Desktop,
    Microphone,
}

impl Input {
    fn name(self) -> &'static str {
        match self {
            Self::Desktop => "Desktop",
            Self::Microphone => "Microphone",
        }
    }

    fn channels(self) -> u16 {
        match self {
            Self::Desktop => 2,
            Self::Microphone => 1,
        }
    }

    fn bitrate(self) -> i32 {
        match self {
            Self::Desktop => 160_000,
            Self::Microphone => 96_000,
        }
    }
}

pub struct Track {
    encoder: Encoder,
    channels: usize,
    index: usize,
    replay: Arc<Mutex<Replay>>,
    epoch: Instant,
}

pub fn connect(
    core: &CoreRc,
    input: Input,
    replay: &Arc<Mutex<Replay>>,
    epoch: Instant,
    failure: &Failure,
) -> Result<Connection<Track>> {
    let (encoder, format) = Encoder::new(input.name(), input.channels(), input.bitrate())?;
    let index = replay
        .lock()
        .expect("replay buffer is poisoned")
        .add_audio(format);
    let mut properties = properties! {
        *pw::keys::MEDIA_TYPE => "Audio",
        *pw::keys::MEDIA_CATEGORY => "Capture",
        *pw::keys::NODE_NAME => format!("kadar-{}", input.name().to_lowercase()),
    };
    if matches!(input, Input::Desktop) {
        properties.insert(*pw::keys::STREAM_CAPTURE_SINK, "true");
    }
    let stream = StreamRc::new(core.clone(), &format!("Kadar {}", input.name()), properties)?;
    let track = Track {
        encoder,
        channels: usize::from(input.channels()),
        index,
        replay: replay.clone(),
        epoch,
    };
    let listener = stream
        .add_local_listener_with_user_data(track)
        .state_changed({
            let failure = failure.clone();
            move |_, _, _, state| {
                if let StreamState::Error(message) = state {
                    failure.report(anyhow!("{} audio stopped: {message}", input.name()));
                }
            }
        })
        .process({
            let failure = failure.clone();
            move |stream, track| {
                if let Err(error) = process(stream, track) {
                    failure.report(error);
                }
            }
        })
        .register()?;
    let format = raw_format(input.channels());
    stream.connect(
        Direction::Input,
        None,
        StreamFlags::AUTOCONNECT | StreamFlags::MAP_BUFFERS,
        &mut [Pod::from_bytes(&format).expect("serialized pods are valid")],
    )?;
    Ok(Connection::new(stream, listener))
}

fn process(stream: &Stream, track: &mut Track) -> Result<()> {
    let Some(mut buffer) = stream.dequeue_buffer() else {
        return Ok(());
    };
    let data = &mut buffer.datas_mut()[0];
    let (offset, size) = (data.chunk().offset() as usize, data.chunk().size() as usize);
    let Some(bytes) = data.data() else {
        return Ok(());
    };
    let bytes = &bytes[offset..offset + size];
    let samples: &[f32] =
        unsafe { std::slice::from_raw_parts(bytes.as_ptr().cast(), bytes.len() / 4) };
    let captured = track
        .epoch
        .elapsed()
        .saturating_sub(samples_duration(samples.len() / track.channels));
    let (replay, index) = (&track.replay, track.index);
    track.encoder.push(samples, captured, |packet| {
        replay
            .lock()
            .expect("replay buffer is poisoned")
            .push_audio(index, packet);
    })
}

pub(crate) fn raw_format(channels: u16) -> Vec<u8> {
    let mut info = AudioInfoRaw::new();
    info.set_format(AudioFormat::F32LE);
    info.set_rate(SAMPLE_RATE);
    info.set_channels(u32::from(channels));
    let mut position = [0; 64];
    if channels == 1 {
        position[0] = SPA_AUDIO_CHANNEL_MONO;
    } else {
        position[0] = SPA_AUDIO_CHANNEL_FL;
        position[1] = SPA_AUDIO_CHANNEL_FR;
    }
    info.set_position(position);
    let object = Object {
        type_: SpaTypes::ObjectParamFormat.as_raw(),
        id: ParamType::EnumFormat.as_raw(),
        properties: info.into(),
    };
    PodSerializer::serialize(std::io::Cursor::new(Vec::new()), &Value::Object(object))
        .expect("pods serialize into memory")
        .0
        .into_inner()
}
