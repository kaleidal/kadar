//! The shared memory layout and object names of OBS's graphics hook, which
//! must match `graphics-hook-info.h` from the OBS release Kadar ships.

pub const HOOK_MAJOR: u32 = 1;

pub const RESTART: &str = "CaptureHook_Restart";
pub const STOP: &str = "CaptureHook_Stop";
pub const READY: &str = "CaptureHook_HookReady";
pub const EXIT: &str = "CaptureHook_Exit";
pub const INIT: &str = "CaptureHook_Initialize";
pub const KEEPALIVE: &str = "CaptureHook_KeepAlive";
pub const TEXTURE_MUTEXES: [&str; 2] = ["CaptureHook_TextureMutex1", "CaptureHook_TextureMutex2"];
pub const HOOK_INFO: &str = "CaptureHook_HookInfo";
pub const TEXTURE: &str = "CaptureHook_Texture";

pub const CAPTURE_MEMORY: u32 = 0;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Offsets {
    pub d3d8_present: u32,
    pub d3d9_present: u32,
    pub d3d9_present_ex: u32,
    pub d3d9_present_swap: u32,
    pub d3d9_class: u32,
    pub d3d9_is_ex_class: u32,
    pub dxgi_present: u32,
    pub dxgi_resize: u32,
    pub dxgi_present1: u32,
    pub ddraw: [u32; 8],
    pub dxgi_release: u32,
    pub d3d12_execute_command_lists: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HookInfo {
    pub major: u32,
    pub minor: u32,
    pub kind: u32,
    pub window: u32,
    pub format: u32,
    pub width: u32,
    pub height: u32,
    pub base_width: u32,
    pub base_height: u32,
    pub pitch: u32,
    pub map_id: u32,
    pub map_size: u32,
    pub flip: bool,
    pub frame_interval: u64,
    pub use_scale: bool,
    pub force_memory: bool,
    pub capture_overlay: bool,
    pub allow_srgb_alias: bool,
    pub offsets: Offsets,
    pub reserved: [u32; 126],
}

const _: () = assert!(size_of::<HookInfo>() == 648);

#[repr(C)]
pub struct MemoryData {
    pub last: i32,
    pub offsets: [u32; 2],
}

#[repr(C)]
pub struct TextureData {
    pub handle: u32,
}

pub fn name(base: &str, id: impl std::fmt::Display) -> windows::core::HSTRING {
    format!("{base}{id}").into()
}
