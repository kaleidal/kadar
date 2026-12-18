use anyhow::{Context, Result};
use windows::{
    Win32::{
        Foundation::{ERROR_FILE_NOT_FOUND, HANDLE, WAIT_OBJECT_0},
        System::{
            Memory::{
                FILE_MAP_ALL_ACCESS, FILE_MAP_READ, FILE_MAP_WRITE, MEMORY_MAPPED_VIEW_ADDRESS,
                MapViewOfFile, OpenFileMappingW, UnmapViewOfFile,
            },
            Threading::{
                EVENT_MODIFY_STATE, OpenEventW, OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE,
                WaitForSingleObject,
            },
        },
    },
    core::{HSTRING, Owned},
};

pub struct Mapping {
    view: MEMORY_MAPPED_VIEW_ADDRESS,
    _handle: Owned<HANDLE>,
}

unsafe impl Send for Mapping {}

impl Mapping {
    pub fn open(name: &HSTRING, size: usize) -> Result<Option<Self>> {
        let Some(handle) = missing_as_none(unsafe {
            OpenFileMappingW((FILE_MAP_READ | FILE_MAP_WRITE).0, false, name)
        })?
        else {
            return Ok(None);
        };
        let handle = unsafe { Owned::new(handle) };
        let view = unsafe { MapViewOfFile(*handle, FILE_MAP_ALL_ACCESS, 0, 0, size) };
        if view.Value.is_null() {
            return Err(windows::core::Error::from_thread())
                .with_context(|| format!("couldn't map {}", name.to_string_lossy()));
        }
        Ok(Some(Self {
            view,
            _handle: handle,
        }))
    }

    pub fn pointer<T>(&self) -> *mut T {
        self.view.Value.cast()
    }
}

impl Drop for Mapping {
    fn drop(&mut self) {
        let _ = unsafe { UnmapViewOfFile(self.view) };
    }
}

pub fn event(name: &HSTRING) -> Result<Option<Owned<HANDLE>>> {
    owned(unsafe {
        OpenEventW(
            EVENT_MODIFY_STATE | SYNCHRONIZATION_SYNCHRONIZE,
            false,
            name,
        )
    })
}

pub fn mutex(name: &HSTRING) -> Result<Option<Owned<HANDLE>>> {
    owned(unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, name) })
}

pub fn signalled(handle: HANDLE) -> bool {
    unsafe { WaitForSingleObject(handle, 0) == WAIT_OBJECT_0 }
}

fn owned(handle: windows::core::Result<HANDLE>) -> Result<Option<Owned<HANDLE>>> {
    Ok(missing_as_none(handle)?.map(|handle| unsafe { Owned::new(handle) }))
}

fn missing_as_none(handle: windows::core::Result<HANDLE>) -> windows::core::Result<Option<HANDLE>> {
    match handle {
        Ok(handle) => Ok(Some(handle)),
        Err(error) if error.code() == ERROR_FILE_NOT_FOUND.to_hresult() => Ok(None),
        Err(error) => Err(error),
    }
}
