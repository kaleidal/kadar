mod filmstrip;
mod waveforms;

use std::{path::Path, time::Duration};

use anyhow::{Context, Result};
use windows::{
    Win32::{
        Foundation::HMODULE,
        Graphics::{
            Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_11_1},
            Direct3D11::{
                D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_CREATE_DEVICE_VIDEO_SUPPORT,
                D3D11_SDK_VERSION, D3D11CreateDevice, ID3D11Multithread,
            },
        },
        Media::MediaFoundation::*,
        System::Com::{COINIT_MULTITHREADED, CoInitializeEx},
    },
    core::{GUID, HSTRING, Interface},
};

pub use filmstrip::filmstrip;
pub use waveforms::waveforms;

const TICKS_PER_SECOND: u64 = 10_000_000;

struct Startup;

impl Startup {
    fn new() -> Result<Self> {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        unsafe { MFStartup(MF_VERSION, MFSTARTUP_FULL) }?;
        Ok(Self)
    }
}

impl Drop for Startup {
    fn drop(&mut self) {
        let _ = unsafe { MFShutdown() };
    }
}

fn gpu() -> Result<IMFDXGIDeviceManager> {
    let mut device = None;
    unsafe {
        D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_HARDWARE,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_VIDEO_SUPPORT,
            Some(&[D3D_FEATURE_LEVEL_11_1, D3D_FEATURE_LEVEL_11_0]),
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            None,
        )
    }
    .context("couldn't open the GPU with Direct3D 11")?;
    let device = device.context("Direct3D returned no device")?;
    unsafe {
        let _ = device
            .cast::<ID3D11Multithread>()?
            .SetMultithreadProtected(true);
    }
    let mut token = 0;
    let mut manager = None;
    unsafe { MFCreateDXGIDeviceManager(&mut token, &mut manager) }?;
    let manager = manager.context("Media Foundation returned no device manager")?;
    unsafe { manager.ResetDevice(&device, token) }?;
    Ok(manager)
}

fn open(source: &Path, attributes: &IMFAttributes) -> Result<IMFSourceReader> {
    let reader =
        unsafe { MFCreateSourceReaderFromURL(&HSTRING::from(source.as_os_str()), attributes) }?;
    unsafe { reader.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false) }?;
    Ok(reader)
}

fn attributes(size: u32) -> Result<IMFAttributes> {
    let mut attributes = None;
    unsafe { MFCreateAttributes(&mut attributes, size) }?;
    attributes.context("Media Foundation returned no attributes")
}

fn streams(reader: &IMFSourceReader, major: GUID) -> Result<Vec<u32>> {
    let mut found = Vec::new();
    for stream in 0.. {
        let native = match unsafe { reader.GetNativeMediaType(stream, 0) } {
            Ok(native) => native,
            Err(error) if error.code() == MF_E_INVALIDSTREAMNUMBER => break,
            Err(error) => return Err(error.into()),
        };
        if unsafe { native.GetMajorType() }? == major {
            found.push(stream);
        }
    }
    Ok(found)
}

fn duration(reader: &IMFSourceReader) -> Result<Duration> {
    let length = unsafe {
        reader.GetPresentationAttribute(MF_SOURCE_READER_MEDIASOURCE.0 as u32, &MF_PD_DURATION)
    }?;
    Ok(from_ticks(u64::try_from(&length)?))
}

fn from_ticks(ticks: u64) -> Duration {
    Duration::from_nanos(ticks * (1_000_000_000 / TICKS_PER_SECOND))
}

fn ticks(at: Duration) -> i64 {
    (at.as_nanos() / u128::from(1_000_000_000 / TICKS_PER_SECOND)) as i64
}

fn pack(high: u32, low: u32) -> u64 {
    (u64::from(high) << 32) | u64::from(low)
}
