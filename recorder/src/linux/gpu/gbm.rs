use std::{
    ffi::c_void,
    fs::{File, OpenOptions},
    os::fd::AsRawFd,
};

use anyhow::{Context, Result, bail};
use libloading::Library;

const NVIDIA: &str = "0x10de";

pub struct Gbm {
    pub device: *mut c_void,
    destroy: unsafe extern "C" fn(*mut c_void),
    _node: File,
    _library: Library,
}

impl Gbm {
    pub fn open() -> Result<Self> {
        let node = OpenOptions::new()
            .read(true)
            .write(true)
            .open(render_node()?)?;
        let library = unsafe { Library::new("libgbm.so.1") }?;
        let (device, destroy) = unsafe {
            let create =
                *library.get::<unsafe extern "C" fn(i32) -> *mut c_void>(b"gbm_create_device\0")?;
            let destroy =
                *library.get::<unsafe extern "C" fn(*mut c_void)>(b"gbm_device_destroy\0")?;
            (create(node.as_raw_fd()), destroy)
        };
        if device.is_null() {
            bail!("couldn't open the GPU through GBM");
        }
        Ok(Self {
            device,
            destroy,
            _node: node,
            _library: library,
        })
    }
}

impl Drop for Gbm {
    fn drop(&mut self) {
        unsafe { (self.destroy)(self.device) }
    }
}

fn render_node() -> Result<String> {
    for entry in std::fs::read_dir("/sys/class/drm")? {
        let name = entry?
            .file_name()
            .into_string()
            .expect("DRM node names are ASCII");
        if !name.starts_with("renderD") {
            continue;
        }
        let vendor = std::fs::read_to_string(format!("/sys/class/drm/{name}/device/vendor"))?;
        if vendor.trim() == NVIDIA {
            return Ok(format!("/dev/dri/{name}"));
        }
    }
    None.context("there's no NVIDIA GPU")
}
