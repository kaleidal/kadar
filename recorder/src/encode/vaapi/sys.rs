use std::ffi::{CStr, c_char, c_int, c_uint, c_void};

use anyhow::{Result, bail};
use libloading::Library;

pub type Display = *mut c_void;
pub type Status = c_int;
pub type Id = c_uint;
type MessageCallback = Option<unsafe extern "C" fn(*mut c_void, *const c_char)>;

pub const INVALID_ID: Id = 0xffff_ffff;
pub const ATTRIB_NOT_SUPPORTED: u32 = 0x8000_0000;

pub const PROFILE_H264_HIGH: i32 = 7;
pub const PROFILE_HEVC_MAIN: i32 = 17;
pub const ENTRYPOINT_ENCODE: i32 = 6;
pub const ENTRYPOINT_ENCODE_LOW_POWER: i32 = 8;

pub const ATTRIB_RT_FORMAT: i32 = 0;
pub const ATTRIB_RATE_CONTROL: i32 = 5;
pub const ATTRIB_PACKED_HEADERS: i32 = 10;
pub const ATTRIB_MAX_REFERENCES: i32 = 13;
pub const ATTRIB_PREDICTION_DIRECTION: i32 = 39;
pub const ATTRIB_HEVC_FEATURES: i32 = 50;
pub const ATTRIB_HEVC_BLOCK_SIZES: i32 = 51;

pub const RT_FORMAT_YUV420: u32 = 0x1;
pub const RC_CBR: u32 = 0x2;
pub const RC_VBR: u32 = 0x4;
pub const PACKED_SEQUENCE: u32 = 0x1;
pub const PACKED_SLICE: u32 = 0x4;
pub const PREDICTION_BI_NOT_EMPTY: u32 = 0x4;

pub const SURFACE_PIXEL_FORMAT: i32 = 1;
pub const SURFACE_MIN_WIDTH: i32 = 2;
pub const SURFACE_MIN_HEIGHT: i32 = 4;
pub const SURFACE_ALIGNMENT: i32 = 10;
pub const SURFACE_ATTRIB_SETTABLE: u32 = 0x2;
pub const GENERIC_INTEGER: i32 = 1;
pub const FOURCC_NV12: i32 = 0x3231_564e;
pub const PROGRESSIVE: c_int = 0x1;

pub const MEMORY_DRM_PRIME_2: u32 = 0x4000_0000;
pub const EXPORT_WRITE_ONLY: u32 = 0x2;
pub const EXPORT_SEPARATE_LAYERS: u32 = 0x4;

pub const BUFFER_CODED: i32 = 21;
pub const BUFFER_SEQUENCE: i32 = 22;
pub const BUFFER_PICTURE: i32 = 23;
pub const BUFFER_SLICE: i32 = 24;
pub const BUFFER_PACKED_PARAMETERS: i32 = 25;
pub const BUFFER_PACKED_DATA: i32 = 26;
pub const BUFFER_MISC: i32 = 27;

pub const MISC_FRAMERATE: u32 = 0;
pub const MISC_RATE_CONTROL: u32 = 1;
pub const MISC_HRD: u32 = 5;
pub const PACKED_HEADER_SEQUENCE: u32 = 1;
pub const PACKED_HEADER_SLICE: u32 = 3;

pub const PICTURE_H264_INVALID: u32 = 0x1;
pub const PICTURE_H264_SHORT_TERM: u32 = 0x8;
pub const PICTURE_HEVC_INVALID: u32 = 0x1;
pub const PICTURE_HEVC_BEFORE: u32 = 0x10;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConfigAttrib {
    pub kind: i32,
    pub value: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union GenericUnion {
    pub integer: i32,
    pub pointer: *mut c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericValue {
    pub kind: i32,
    pub value: GenericUnion,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SurfaceAttrib {
    pub kind: i32,
    pub flags: u32,
    pub value: GenericValue,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct PrimeObject {
    pub fd: c_int,
    pub size: u32,
    pub modifier: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct PrimeLayer {
    pub drm_format: u32,
    pub num_planes: u32,
    pub object_index: [u32; 4],
    pub offset: [u32; 4],
    pub pitch: [u32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct PrimeDescriptor {
    pub fourcc: u32,
    pub width: u32,
    pub height: u32,
    pub num_objects: u32,
    pub objects: [PrimeObject; 4],
    pub num_layers: u32,
    pub layers: [PrimeLayer; 4],
}

#[repr(C)]
pub struct CodedSegment {
    pub size: u32,
    pub bit_offset: u32,
    pub status: u32,
    pub reserved: u32,
    pub buf: *mut c_void,
    pub next: *mut c_void,
    pub va_reserved: [u32; 4],
}

#[repr(C)]
#[derive(Default)]
pub struct PackedHeader {
    pub kind: u32,
    pub bit_length: u32,
    pub has_emulation_bytes: u8,
    pub va_reserved: [u32; 4],
}

#[repr(C)]
pub struct Misc<T> {
    pub kind: u32,
    pub data: T,
}

#[repr(C)]
#[derive(Default)]
pub struct RateControl {
    pub bits_per_second: u32,
    pub target_percentage: u32,
    pub window_size: u32,
    pub initial_qp: u32,
    pub min_qp: u32,
    pub basic_unit_size: u32,
    pub flags: u32,
    pub icq_quality_factor: u32,
    pub max_qp: u32,
    pub quality_factor: u32,
    pub target_frame_size: u32,
    pub va_reserved: [u32; 4],
}

#[repr(C)]
#[derive(Default)]
pub struct FrameRate {
    pub framerate: u32,
    pub flags: u32,
    pub va_reserved: [u32; 4],
}

#[repr(C)]
#[derive(Default)]
pub struct Hrd {
    pub initial_buffer_fullness: u32,
    pub buffer_size: u32,
    pub va_reserved: [u32; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PictureH264 {
    pub picture_id: Id,
    pub frame_idx: u32,
    pub flags: u32,
    pub top_field_order_cnt: i32,
    pub bottom_field_order_cnt: i32,
    pub va_reserved: [u32; 4],
}

impl PictureH264 {
    pub const INVALID: Self = Self {
        picture_id: INVALID_ID,
        frame_idx: 0,
        flags: PICTURE_H264_INVALID,
        top_field_order_cnt: 0,
        bottom_field_order_cnt: 0,
        va_reserved: [0; 4],
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PictureHevc {
    pub picture_id: Id,
    pub pic_order_cnt: i32,
    pub flags: u32,
    pub va_reserved: [u32; 4],
}

impl PictureHevc {
    pub const INVALID: Self = Self {
        picture_id: INVALID_ID,
        pic_order_cnt: 0,
        flags: PICTURE_HEVC_INVALID,
        va_reserved: [0; 4],
    };
}

#[repr(C)]
pub struct SequenceH264 {
    pub seq_parameter_set_id: u8,
    pub level_idc: u8,
    pub intra_period: u32,
    pub intra_idr_period: u32,
    pub ip_period: u32,
    pub bits_per_second: u32,
    pub max_num_ref_frames: u32,
    pub picture_width_in_mbs: u16,
    pub picture_height_in_mbs: u16,
    pub seq_fields: u32,
    pub bit_depth_luma_minus8: u8,
    pub bit_depth_chroma_minus8: u8,
    pub num_ref_frames_in_pic_order_cnt_cycle: u8,
    pub offset_for_non_ref_pic: i32,
    pub offset_for_top_to_bottom_field: i32,
    pub offset_for_ref_frame: [i32; 256],
    pub frame_cropping_flag: u8,
    pub frame_crop_left_offset: u32,
    pub frame_crop_right_offset: u32,
    pub frame_crop_top_offset: u32,
    pub frame_crop_bottom_offset: u32,
    pub vui_parameters_present_flag: u8,
    pub vui_fields: u32,
    pub aspect_ratio_idc: u8,
    pub sar_width: u32,
    pub sar_height: u32,
    pub num_units_in_tick: u32,
    pub time_scale: u32,
    pub va_reserved: [u32; 4],
}

#[repr(C)]
pub struct PictureParametersH264 {
    pub curr_pic: PictureH264,
    pub reference_frames: [PictureH264; 16],
    pub coded_buf: Id,
    pub pic_parameter_set_id: u8,
    pub seq_parameter_set_id: u8,
    pub last_picture: u8,
    pub frame_num: u16,
    pub pic_init_qp: u8,
    pub num_ref_idx_l0_active_minus1: u8,
    pub num_ref_idx_l1_active_minus1: u8,
    pub chroma_qp_index_offset: i8,
    pub second_chroma_qp_index_offset: i8,
    pub pic_fields: u32,
    pub va_reserved: [u32; 4],
}

#[repr(C)]
pub struct SliceH264 {
    pub macroblock_address: u32,
    pub num_macroblocks: u32,
    pub macroblock_info: Id,
    pub slice_type: u8,
    pub pic_parameter_set_id: u8,
    pub idr_pic_id: u16,
    pub pic_order_cnt_lsb: u16,
    pub delta_pic_order_cnt_bottom: i32,
    pub delta_pic_order_cnt: [i32; 2],
    pub direct_spatial_mv_pred_flag: u8,
    pub num_ref_idx_active_override_flag: u8,
    pub num_ref_idx_l0_active_minus1: u8,
    pub num_ref_idx_l1_active_minus1: u8,
    pub ref_pic_list0: [PictureH264; 32],
    pub ref_pic_list1: [PictureH264; 32],
    pub luma_log2_weight_denom: u8,
    pub chroma_log2_weight_denom: u8,
    pub luma_weight_l0_flag: u8,
    pub luma_weight_l0: [i16; 32],
    pub luma_offset_l0: [i16; 32],
    pub chroma_weight_l0_flag: u8,
    pub chroma_weight_l0: [[i16; 2]; 32],
    pub chroma_offset_l0: [[i16; 2]; 32],
    pub luma_weight_l1_flag: u8,
    pub luma_weight_l1: [i16; 32],
    pub luma_offset_l1: [i16; 32],
    pub chroma_weight_l1_flag: u8,
    pub chroma_weight_l1: [[i16; 2]; 32],
    pub chroma_offset_l1: [[i16; 2]; 32],
    pub cabac_init_idc: u8,
    pub slice_qp_delta: i8,
    pub disable_deblocking_filter_idc: u8,
    pub slice_alpha_c0_offset_div2: i8,
    pub slice_beta_offset_div2: i8,
    pub va_reserved: [u32; 4],
}

#[repr(C)]
pub struct SequenceHevc {
    pub general_profile_idc: u8,
    pub general_level_idc: u8,
    pub general_tier_flag: u8,
    pub intra_period: u32,
    pub intra_idr_period: u32,
    pub ip_period: u32,
    pub bits_per_second: u32,
    pub pic_width_in_luma_samples: u16,
    pub pic_height_in_luma_samples: u16,
    pub seq_fields: u32,
    pub log2_min_luma_coding_block_size_minus3: u8,
    pub log2_diff_max_min_luma_coding_block_size: u8,
    pub log2_min_transform_block_size_minus2: u8,
    pub log2_diff_max_min_transform_block_size: u8,
    pub max_transform_hierarchy_depth_inter: u8,
    pub max_transform_hierarchy_depth_intra: u8,
    pub pcm_sample_bit_depth_luma_minus1: u32,
    pub pcm_sample_bit_depth_chroma_minus1: u32,
    pub log2_min_pcm_luma_coding_block_size_minus3: u32,
    pub log2_max_pcm_luma_coding_block_size_minus3: u32,
    pub vui_parameters_present_flag: u8,
    pub vui_fields: u32,
    pub aspect_ratio_idc: u8,
    pub sar_width: u32,
    pub sar_height: u32,
    pub vui_num_units_in_tick: u32,
    pub vui_time_scale: u32,
    pub min_spatial_segmentation_idc: u16,
    pub max_bytes_per_pic_denom: u8,
    pub max_bits_per_min_cu_denom: u8,
    pub scc_fields: u32,
    pub va_reserved: [u32; 7],
}

#[repr(C)]
pub struct PictureParametersHevc {
    pub decoded_curr_pic: PictureHevc,
    pub reference_frames: [PictureHevc; 15],
    pub coded_buf: Id,
    pub collocated_ref_pic_index: u8,
    pub last_picture: u8,
    pub pic_init_qp: u8,
    pub diff_cu_qp_delta_depth: u8,
    pub pps_cb_qp_offset: i8,
    pub pps_cr_qp_offset: i8,
    pub num_tile_columns_minus1: u8,
    pub num_tile_rows_minus1: u8,
    pub column_width_minus1: [u8; 19],
    pub row_height_minus1: [u8; 21],
    pub log2_parallel_merge_level_minus2: u8,
    pub ctu_max_bitsize_allowed: u8,
    pub num_ref_idx_l0_default_active_minus1: u8,
    pub num_ref_idx_l1_default_active_minus1: u8,
    pub slice_pic_parameter_set_id: u8,
    pub nal_unit_type: u8,
    pub pic_fields: u32,
    pub hierarchical_level_plus1: u8,
    pub va_byte_reserved: u8,
    pub scc_fields: u16,
    pub va_reserved: [u32; 15],
}

#[repr(C)]
pub struct SliceHevc {
    pub slice_segment_address: u32,
    pub num_ctu_in_slice: u32,
    pub slice_type: u8,
    pub slice_pic_parameter_set_id: u8,
    pub num_ref_idx_l0_active_minus1: u8,
    pub num_ref_idx_l1_active_minus1: u8,
    pub ref_pic_list0: [PictureHevc; 15],
    pub ref_pic_list1: [PictureHevc; 15],
    pub luma_log2_weight_denom: u8,
    pub delta_chroma_log2_weight_denom: i8,
    pub delta_luma_weight_l0: [i8; 15],
    pub luma_offset_l0: [i8; 15],
    pub delta_chroma_weight_l0: [[i8; 2]; 15],
    pub chroma_offset_l0: [[i8; 2]; 15],
    pub delta_luma_weight_l1: [i8; 15],
    pub luma_offset_l1: [i8; 15],
    pub delta_chroma_weight_l1: [[i8; 2]; 15],
    pub chroma_offset_l1: [[i8; 2]; 15],
    pub max_num_merge_cand: u8,
    pub slice_qp_delta: i8,
    pub slice_cb_qp_offset: i8,
    pub slice_cr_qp_offset: i8,
    pub slice_beta_offset_div2: i8,
    pub slice_tc_offset_div2: i8,
    pub slice_fields: u32,
    pub pred_weight_table_bit_offset: u32,
    pub pred_weight_table_bit_length: u32,
    pub va_reserved: [u32; 6],
}

const _: () = {
    use std::mem::size_of;
    assert!(size_of::<SurfaceAttrib>() == 24);
    assert!(size_of::<PrimeDescriptor>() == 312);
    assert!(size_of::<CodedSegment>() == 48);
    assert!(size_of::<PackedHeader>() == 28);
    assert!(size_of::<RateControl>() == 60);
    assert!(size_of::<SequenceH264>() == 1132);
    assert!(size_of::<PictureParametersH264>() == 648);
    assert!(size_of::<SliceH264>() == 3140);
    assert!(size_of::<SequenceHevc>() == 116);
    assert!(size_of::<PictureParametersHevc>() == 576);
    assert!(size_of::<SliceHevc>() == 1076);
};

macro_rules! functions {
    ($($name:ident: fn($($argument:ty),*) -> $output:ty;)*) => {
        #[allow(non_snake_case)]
        pub struct Functions { $(pub $name: unsafe extern "C" fn($($argument),*) -> $output,)* }

        impl Functions {
            fn load(library: &Library) -> Result<Self> {
                Ok(Self { $($name: unsafe { *library.get(concat!(stringify!($name), "\0").as_bytes())? },)* })
            }
        }
    };
}

functions! {
    vaSetInfoCallback: fn(Display, MessageCallback, *mut c_void) -> MessageCallback;
    vaInitialize: fn(Display, *mut c_int, *mut c_int) -> Status;
    vaTerminate: fn(Display) -> Status;
    vaErrorStr: fn(Status) -> *const c_char;
    vaMaxNumEntrypoints: fn(Display) -> c_int;
    vaQueryConfigEntrypoints: fn(Display, i32, *mut i32, *mut c_int) -> Status;
    vaGetConfigAttributes: fn(Display, i32, i32, *mut ConfigAttrib, c_int) -> Status;
    vaCreateConfig: fn(Display, i32, i32, *mut ConfigAttrib, c_int, *mut Id) -> Status;
    vaDestroyConfig: fn(Display, Id) -> Status;
    vaQuerySurfaceAttributes: fn(Display, Id, *mut SurfaceAttrib, *mut c_uint) -> Status;
    vaCreateSurfaces: fn(Display, c_uint, c_uint, c_uint, *mut Id, c_uint, *mut SurfaceAttrib, c_uint) -> Status;
    vaDestroySurfaces: fn(Display, *mut Id, c_int) -> Status;
    vaExportSurfaceHandle: fn(Display, Id, u32, u32, *mut c_void) -> Status;
    vaCreateContext: fn(Display, Id, c_int, c_int, c_int, *mut Id, c_int, *mut Id) -> Status;
    vaDestroyContext: fn(Display, Id) -> Status;
    vaCreateBuffer: fn(Display, Id, i32, c_uint, c_uint, *mut c_void, *mut Id) -> Status;
    vaDestroyBuffer: fn(Display, Id) -> Status;
    vaMapBuffer: fn(Display, Id, *mut *mut c_void) -> Status;
    vaUnmapBuffer: fn(Display, Id) -> Status;
    vaBeginPicture: fn(Display, Id, Id) -> Status;
    vaRenderPicture: fn(Display, Id, *mut Id, c_int) -> Status;
    vaEndPicture: fn(Display, Id) -> Status;
    vaSyncSurface: fn(Display, Id) -> Status;
}

pub struct Api {
    pub functions: Functions,
    pub get_display: unsafe extern "C" fn(c_int) -> Display,
    _drm: Library,
    _library: Library,
}

impl Api {
    pub fn load() -> Result<Self> {
        let library = unsafe { Library::new("libva.so.2") }?;
        let drm = unsafe { Library::new("libva-drm.so.2") }?;
        Ok(Self {
            functions: Functions::load(&library)?,
            get_display: unsafe { *drm.get(b"vaGetDisplayDRM\0")? },
            _drm: drm,
            _library: library,
        })
    }

    pub fn check(&self, status: Status, call: &str) -> Result<()> {
        if status == 0 {
            return Ok(());
        }
        let message = unsafe { CStr::from_ptr((self.functions.vaErrorStr)(status)) };
        bail!("{call} failed: {}", message.to_string_lossy())
    }
}

macro_rules! call {
    ($api:expr, $function:ident($($argument:expr),* $(,)?)) => {
        $api.check(
            unsafe { ($api.functions.$function)($($argument),*) },
            stringify!($function),
        )
    };
}

pub(crate) use call;
