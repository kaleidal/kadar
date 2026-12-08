use std::{
    ffi::c_void,
    fs::{File, OpenOptions},
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        unix::fs::MetadataExt,
    },
    path::{Path, PathBuf},
};

use anyhow::{Result, bail};
use libloading::Library;

const NVIDIA: &str = "0x10de";
const USE_RENDERING: u32 = 1 << 2;

macro_rules! functions {
    ($($name:ident: fn($($argument:ty),*) $(-> $output:ty)?;)*) => {
        struct Functions { $($name: unsafe extern "C" fn($($argument),*) $(-> $output)?,)* }

        impl Functions {
            fn load(library: &Library) -> Result<Self> {
                Ok(Self { $($name: unsafe { *library.get(concat!(stringify!($name), "\0").as_bytes())? },)* })
            }
        }
    };
}

functions! {
    gbm_create_device: fn(i32) -> *mut c_void;
    gbm_device_destroy: fn(*mut c_void);
    gbm_bo_create_with_modifiers2: fn(*mut c_void, u32, u32, u32, *const u64, u32, u32) -> *mut c_void;
    gbm_bo_get_plane_count: fn(*mut c_void) -> i32;
    gbm_bo_get_fd: fn(*mut c_void) -> i32;
    gbm_bo_get_stride: fn(*mut c_void) -> u32;
    gbm_bo_get_offset: fn(*mut c_void, i32) -> u32;
    gbm_bo_get_modifier: fn(*mut c_void) -> u64;
    gbm_bo_destroy: fn(*mut c_void);
}

pub struct Gbm {
    pub device: *mut c_void,
    pub node: u64,
    functions: Functions,
    _node: File,
    _library: Library,
}

pub struct Bo {
    pointer: *mut c_void,
    pub fd: OwnedFd,
    pub stride: u32,
    pub offset: u32,
    pub modifier: u64,
}

impl Gbm {
    pub fn open(node: &Path) -> Result<Self> {
        let node = OpenOptions::new().read(true).write(true).open(node)?;
        let library = unsafe { Library::new("libgbm.so.1") }?;
        let functions = Functions::load(&library)?;
        let device = unsafe { (functions.gbm_create_device)(node.as_raw_fd()) };
        if device.is_null() {
            bail!("couldn't open the GPU through GBM");
        }
        Ok(Self {
            device,
            node: node.metadata()?.rdev(),
            functions,
            _node: node,
            _library: library,
        })
    }

    pub fn allocate(&self, width: u32, height: u32, fourcc: u32, modifiers: &[u64]) -> Result<Bo> {
        let functions = &self.functions;
        let pointer = unsafe {
            (functions.gbm_bo_create_with_modifiers2)(
                self.device,
                width,
                height,
                fourcc,
                modifiers.as_ptr(),
                modifiers.len() as u32,
                USE_RENDERING,
            )
        };
        if pointer.is_null() {
            bail!("couldn't allocate a {width}x{height} GPU buffer");
        }
        let planes = unsafe { (functions.gbm_bo_get_plane_count)(pointer) };
        let fd = unsafe { (functions.gbm_bo_get_fd)(pointer) };
        if planes != 1 || fd < 0 {
            unsafe { (functions.gbm_bo_destroy)(pointer) };
            bail!("the GPU gave a buffer that can't be shared");
        }
        Ok(Bo {
            pointer,
            fd: unsafe { OwnedFd::from_raw_fd(fd) },
            stride: unsafe { (functions.gbm_bo_get_stride)(pointer) },
            offset: unsafe { (functions.gbm_bo_get_offset)(pointer, 0) },
            modifier: unsafe { (functions.gbm_bo_get_modifier)(pointer) },
        })
    }

    pub fn release(&self, bo: Bo) {
        unsafe { (self.functions.gbm_bo_destroy)(bo.pointer) }
    }
}

impl Drop for Gbm {
    fn drop(&mut self) {
        unsafe { (self.functions.gbm_device_destroy)(self.device) }
    }
}

/// The GPU render nodes, NVIDIA's first so NVENC is preferred.
pub fn render_nodes() -> Result<Vec<PathBuf>> {
    let mut nodes = Vec::new();
    for entry in std::fs::read_dir("/sys/class/drm")? {
        let name = entry?
            .file_name()
            .into_string()
            .expect("DRM node names are ASCII");
        if !name.starts_with("renderD") {
            continue;
        }
        let vendor = std::fs::read_to_string(format!("/sys/class/drm/{name}/device/vendor"))?;
        nodes.push((
            vendor.trim() != NVIDIA,
            PathBuf::from(format!("/dev/dri/{name}")),
        ));
    }
    if nodes.is_empty() {
        bail!("there's no GPU");
    }
    nodes.sort();
    Ok(nodes.into_iter().map(|(_, node)| node).collect())
}
