use std::ffi::{CStr, c_char, c_void};

use anyhow::{Context as _, Result, bail};
use libloading::Library;

type Status = i32;
type Resource = *mut c_void;
type Array = *mut c_void;
type Stream = *mut c_void;

const MEMORY_DEVICE: u32 = 2;
const MEMORY_ARRAY: u32 = 3;
const REGISTER_READ_ONLY: u32 = 1;
const GL_DEVICES_ALL: u32 = 1;
const GL_TEXTURE_2D: u32 = 0x0de1;
const SCHEDULE_BLOCKING_SYNC: u32 = 4;

#[repr(C)]
#[derive(Default)]
struct Copy2d {
    src_x_in_bytes: usize,
    src_y: usize,
    src_memory_type: u32,
    src_host: usize,
    src_device: u64,
    src_array: usize,
    src_pitch: usize,
    dst_x_in_bytes: usize,
    dst_y: usize,
    dst_memory_type: u32,
    dst_host: usize,
    dst_device: u64,
    dst_array: usize,
    dst_pitch: usize,
    width_in_bytes: usize,
    height: usize,
}

macro_rules! functions {
    ($($name:ident: fn($($argument:ty),*);)*) => {
        #[allow(non_snake_case)]
        struct Functions { $($name: unsafe extern "C" fn($($argument),*) -> Status,)* }

        impl Functions {
            fn load(library: &Library) -> Result<Self> {
                Ok(Self { $($name: unsafe { *library.get(concat!(stringify!($name), "\0").as_bytes())? },)* })
            }
        }
    };
}

functions! {
    cuInit: fn(u32);
    cuGLGetDevices_v2: fn(*mut u32, *mut i32, u32, u32);
    cuDevicePrimaryCtxSetFlags_v2: fn(i32, u32);
    cuDevicePrimaryCtxRetain: fn(*mut *mut c_void, i32);
    cuDevicePrimaryCtxRelease_v2: fn(i32);
    cuCtxSetCurrent: fn(*mut c_void);
    cuMemAllocPitch_v2: fn(*mut u64, *mut usize, usize, usize, u32);
    cuMemFree_v2: fn(u64);
    cuGraphicsGLRegisterImage: fn(*mut Resource, u32, u32, u32);
    cuGraphicsUnregisterResource: fn(Resource);
    cuGraphicsMapResources: fn(u32, *mut Resource, Stream);
    cuGraphicsUnmapResources: fn(u32, *mut Resource, Stream);
    cuGraphicsSubResourceGetMappedArray: fn(*mut Array, Resource, u32, u32);
    cuMemcpy2D_v2: fn(*const Copy2d);
    cuStreamSynchronize: fn(Stream);
    cuGetErrorName: fn(Status, *mut *const c_char);
}

pub struct Cuda {
    pub context: *mut c_void,
    device: i32,
    functions: Functions,
    _library: Library,
}

pub struct Buffer {
    pub pointer: u64,
    pub pitch: usize,
}

pub struct Texture(Resource);

impl Cuda {
    pub fn for_current_gl_context() -> Result<Self> {
        let library = unsafe { Library::new("libcuda.so.1") }.context("CUDA isn't available")?;
        let functions = Functions::load(&library)?;
        let mut cuda = Self {
            context: std::ptr::null_mut(),
            device: -1,
            functions,
            _library: library,
        };
        cuda.check(unsafe { (cuda.functions.cuInit)(0) }, "cuInit")?;
        let mut count = 0;
        let mut device = 0;
        cuda.check(
            unsafe {
                (cuda.functions.cuGLGetDevices_v2)(&mut count, &mut device, 1, GL_DEVICES_ALL)
            },
            "cuGLGetDevices",
        )?;
        if count == 0 {
            bail!("the OpenGL context isn't on a CUDA device");
        }
        cuda.check(
            unsafe {
                (cuda.functions.cuDevicePrimaryCtxSetFlags_v2)(device, SCHEDULE_BLOCKING_SYNC)
            },
            "cuDevicePrimaryCtxSetFlags",
        )?;
        let mut context = std::ptr::null_mut();
        cuda.check(
            unsafe { (cuda.functions.cuDevicePrimaryCtxRetain)(&mut context, device) },
            "cuDevicePrimaryCtxRetain",
        )?;
        cuda.context = context;
        cuda.device = device;
        cuda.make_current()?;
        Ok(cuda)
    }

    pub fn make_current(&self) -> Result<()> {
        self.check(
            unsafe { (self.functions.cuCtxSetCurrent)(self.context) },
            "cuCtxSetCurrent",
        )
    }

    pub fn allocate(&self, width_in_bytes: usize, height: usize) -> Result<Buffer> {
        let mut buffer = Buffer {
            pointer: 0,
            pitch: 0,
        };
        self.check(
            unsafe {
                (self.functions.cuMemAllocPitch_v2)(
                    &mut buffer.pointer,
                    &mut buffer.pitch,
                    width_in_bytes,
                    height,
                    16,
                )
            },
            "cuMemAllocPitch",
        )?;
        Ok(buffer)
    }

    pub fn free(&self, buffer: Buffer) {
        unsafe { (self.functions.cuMemFree_v2)(buffer.pointer) };
    }

    pub fn register(&self, texture: glow::Texture) -> Result<Texture> {
        let mut resource = std::ptr::null_mut();
        self.check(
            unsafe {
                (self.functions.cuGraphicsGLRegisterImage)(
                    &mut resource,
                    texture.0.get(),
                    GL_TEXTURE_2D,
                    REGISTER_READ_ONLY,
                )
            },
            "cuGraphicsGLRegisterImage",
        )?;
        Ok(Texture(resource))
    }

    pub fn unregister(&self, texture: Texture) {
        unsafe { (self.functions.cuGraphicsUnregisterResource)(texture.0) };
    }

    pub fn copy(
        &self,
        texture: &mut Texture,
        buffer: &Buffer,
        width_in_bytes: usize,
        height: usize,
    ) -> Result<()> {
        let null = std::ptr::null_mut();
        self.check(
            unsafe { (self.functions.cuGraphicsMapResources)(1, &mut texture.0, null) },
            "cuGraphicsMapResources",
        )?;
        let mut array = std::ptr::null_mut();
        let copied = self
            .check(
                unsafe {
                    (self.functions.cuGraphicsSubResourceGetMappedArray)(
                        &mut array, texture.0, 0, 0,
                    )
                },
                "cuGraphicsSubResourceGetMappedArray",
            )
            .and_then(|()| {
                let copy = Copy2d {
                    src_memory_type: MEMORY_ARRAY,
                    src_array: array as usize,
                    dst_memory_type: MEMORY_DEVICE,
                    dst_device: buffer.pointer,
                    dst_pitch: buffer.pitch,
                    width_in_bytes,
                    height,
                    ..Default::default()
                };
                self.check(
                    unsafe { (self.functions.cuMemcpy2D_v2)(&copy) },
                    "cuMemcpy2D",
                )
            })
            .and_then(|()| {
                self.check(
                    unsafe { (self.functions.cuStreamSynchronize)(null) },
                    "cuStreamSynchronize",
                )
            });
        self.check(
            unsafe { (self.functions.cuGraphicsUnmapResources)(1, &mut texture.0, null) },
            "cuGraphicsUnmapResources",
        )?;
        copied
    }

    fn check(&self, status: Status, call: &str) -> Result<()> {
        if status == 0 {
            return Ok(());
        }
        let mut name = std::ptr::null();
        unsafe { (self.functions.cuGetErrorName)(status, &mut name) };
        let name = if name.is_null() {
            status.to_string()
        } else {
            unsafe { CStr::from_ptr(name) }
                .to_string_lossy()
                .into_owned()
        };
        bail!("{call} failed with {name}")
    }
}

impl Drop for Cuda {
    fn drop(&mut self) {
        if self.device >= 0 {
            unsafe { (self.functions.cuDevicePrimaryCtxRelease_v2)(self.device) };
        }
    }
}
