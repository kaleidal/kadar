use std::{mem::ManuallyDrop, sync::mpsc};

use anyhow::{Context, Result};
use windows::{
    Win32::{
        Media::Audio::*,
        System::{
            Com::{BLOB, CLSCTX_ALL, CoCreateInstance, StructuredStorage::PROPVARIANT},
            Variant::VT_BLOB,
        },
    },
    core::{Interface, Ref, implement},
};

#[implement(IActivateAudioInterfaceCompletionHandler)]
struct Completion(mpsc::Sender<()>);

impl IActivateAudioInterfaceCompletionHandler_Impl for Completion_Impl {
    fn ActivateCompleted(
        &self,
        _: Ref<IActivateAudioInterfaceAsyncOperation>,
    ) -> windows::core::Result<()> {
        let _ = self.0.send(());
        Ok(())
    }
}

pub fn everything_but_this_app() -> Result<IAudioClient> {
    let mut parameters = AUDIOCLIENT_ACTIVATION_PARAMS {
        ActivationType: AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
        Anonymous: AUDIOCLIENT_ACTIVATION_PARAMS_0 {
            ProcessLoopbackParams: AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS {
                TargetProcessId: std::process::id(),
                ProcessLoopbackMode: PROCESS_LOOPBACK_MODE_EXCLUDE_TARGET_PROCESS_TREE,
            },
        },
    };
    let mut variant = ManuallyDrop::new(PROPVARIANT::default());
    unsafe {
        let inner = &mut variant.Anonymous.Anonymous;
        inner.vt = VT_BLOB;
        inner.Anonymous.blob = BLOB {
            cbSize: size_of::<AUDIOCLIENT_ACTIVATION_PARAMS>() as u32,
            pBlobData: (&raw mut parameters).cast(),
        };
    }
    let (completed, done) = mpsc::channel();
    let handler: IActivateAudioInterfaceCompletionHandler = Completion(completed).into();
    let operation = unsafe {
        ActivateAudioInterfaceAsync(
            VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK,
            &IAudioClient::IID,
            Some(&*variant),
            &handler,
        )
    }?;
    done.recv().context("desktop audio capture didn't start")?;
    let mut result = windows::core::HRESULT(0);
    let mut client = None;
    unsafe { operation.GetActivateResult(&mut result, &mut client) }?;
    result.ok()?;
    Ok(client
        .context("desktop audio capture returned nothing")?
        .cast()?)
}

pub fn default_microphone() -> Result<IAudioClient> {
    let devices: IMMDeviceEnumerator =
        unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }?;
    let microphone = unsafe { devices.GetDefaultAudioEndpoint(eCapture, eConsole) }
        .context("there's no microphone")?;
    Ok(unsafe { microphone.Activate(CLSCTX_ALL, None) }?)
}
