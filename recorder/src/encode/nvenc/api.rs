use anyhow::{Context, Result, bail};
use libloading::Library;

use super::sys::{self, NV_ENCODE_API_FUNCTION_LIST, NVENCSTATUS};

#[cfg(target_os = "linux")]
const LIBRARY: &str = "libnvidia-encode.so.1";
#[cfg(target_os = "windows")]
const LIBRARY: &str = "nvEncodeAPI64.dll";

pub const API_VERSION: u32 = sys::NVENCAPI_MAJOR_VERSION | (sys::NVENCAPI_MINOR_VERSION << 24);

pub const fn struct_version(version: u32) -> u32 {
    API_VERSION | (version << 16) | (0x7 << 28)
}

pub const fn extended_struct_version(version: u32) -> u32 {
    struct_version(version) | (1 << 31)
}

pub struct Api {
    pub functions: NV_ENCODE_API_FUNCTION_LIST,
    _library: Library,
}

impl Api {
    pub fn load() -> Result<Self> {
        let library = unsafe { Library::new(LIBRARY) }
            .with_context(|| format!("NVENC isn't available ({LIBRARY})"))?;
        let supported = unsafe {
            let max_version = library.get::<unsafe extern "C" fn(*mut u32) -> NVENCSTATUS>(
                b"NvEncodeAPIGetMaxSupportedVersion\0",
            )?;
            let mut version = 0;
            check(
                max_version(&mut version),
                "NvEncodeAPIGetMaxSupportedVersion",
            )?;
            version
        };
        let required = (sys::NVENCAPI_MAJOR_VERSION << 4) | sys::NVENCAPI_MINOR_VERSION;
        if supported < required {
            bail!(
                "the NVIDIA driver supports NVENC {}.{}, Kadar needs {}.{}",
                supported >> 4,
                supported & 0xf,
                sys::NVENCAPI_MAJOR_VERSION,
                sys::NVENCAPI_MINOR_VERSION
            );
        }
        let mut functions: NV_ENCODE_API_FUNCTION_LIST = unsafe { std::mem::zeroed() };
        functions.version = struct_version(2);
        unsafe {
            let create =
                library
                    .get::<unsafe extern "C" fn(*mut NV_ENCODE_API_FUNCTION_LIST) -> NVENCSTATUS>(
                        b"NvEncodeAPICreateInstance\0",
                    )?;
            check(create(&mut functions), "NvEncodeAPICreateInstance")?;
        }
        Ok(Self {
            functions,
            _library: library,
        })
    }
}

pub fn check(status: NVENCSTATUS, call: &str) -> Result<()> {
    if status == sys::NV_ENC_SUCCESS {
        return Ok(());
    }
    bail!("{call} failed with NVENC status {status}")
}

macro_rules! call {
    ($api:expr, $function:ident($($argument:expr),* $(,)?)) => {
        $crate::encode::nvenc::api::check(
            unsafe { ($api.functions.$function.expect(stringify!($function)))($($argument),*) },
            stringify!($function),
        )
    };
}

pub(crate) use call;
