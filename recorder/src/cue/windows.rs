use std::time::Duration;

use anyhow::Result;
use windows::Win32::{
    Media::{
        Audio::{
            AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM,
            AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, IAudioClient, IAudioRenderClient,
            IMMDeviceEnumerator, MMDeviceEnumerator, WAVEFORMATEX, eConsole, eRender,
        },
        Multimedia::WAVE_FORMAT_IEEE_FLOAT,
    },
    System::Com::{
        CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
    },
};

const BYTES_PER_SAMPLE: u16 = 4;
const HUNDRED_NANOSECONDS: f64 = 10_000_000.0;
const TAIL: Duration = Duration::from_millis(80);

pub fn play(samples: &[f32], rate: u32) -> Result<()> {
    unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.ok()?;
    let played = render(samples, rate);
    unsafe { CoUninitialize() };
    played
}

fn render(samples: &[f32], rate: u32) -> Result<()> {
    let length = samples.len() as f64 / f64::from(rate);
    unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let client: IAudioClient = devices
            .GetDefaultAudioEndpoint(eRender, eConsole)?
            .Activate(CLSCTX_ALL, None)?;
        let format = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_IEEE_FLOAT as u16,
            nChannels: 1,
            nSamplesPerSec: rate,
            nAvgBytesPerSec: rate * u32::from(BYTES_PER_SAMPLE),
            nBlockAlign: BYTES_PER_SAMPLE,
            wBitsPerSample: BYTES_PER_SAMPLE * 8,
            cbSize: 0,
        };
        client.Initialize(
            AUDCLNT_SHAREMODE_SHARED,
            AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
            ((length + 0.1) * HUNDRED_NANOSECONDS) as i64,
            0,
            &format,
            None,
        )?;
        let frames = (client.GetBufferSize()? as usize).min(samples.len());
        let renderer: IAudioRenderClient = client.GetService()?;
        let buffer = renderer.GetBuffer(frames as u32)?;
        std::ptr::copy_nonoverlapping(samples.as_ptr(), buffer.cast::<f32>(), frames);
        renderer.ReleaseBuffer(frames as u32, 0)?;
        client.Start()?;
        std::thread::sleep(Duration::from_secs_f64(length) + TAIL);
        client.Stop()?;
    }
    Ok(())
}
