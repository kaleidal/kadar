use anyhow::Result;

use super::{
    bits::{Packed, Writer},
    level,
    picture::{Batch, Frame, Geometry, Syntax},
    sys,
};

const PROFILE_MAIN: u32 = 1;
const VPS: u8 = 32;
const SPS: u8 = 33;
const PPS: u8 = 34;
const IDR_W_RADL: u8 = 19;
const TRAIL_R: u8 = 1;
const SLICE_B: u32 = 0;
const SLICE_P: u32 = 1;
const SLICE_I: u32 = 2;
const INITIAL_QP: i32 = 30;
const POC_BITS: u32 = 12;
const BT709: u32 = 1;
const UNSPECIFIED_VIDEO_FORMAT: u32 = 5;

/// The coding tools and block sizes the driver supports.
#[derive(Clone, Copy)]
pub struct Tools {
    ctb_log2: u32,
    min_cb_log2: u32,
    min_tb_log2: u32,
    max_tb_log2: u32,
    depth_inter: u32,
    depth_intra: u32,
    amp: bool,
    sao: bool,
    temporal_mvp: bool,
    transform_skip: bool,
    cu_qp_delta: bool,
    cu_qp_depth: u32,
    pub alignment: u32,
}

impl Tools {
    pub fn new(features: u32, blocks: u32) -> Self {
        let field = |value: u32, shift: u32| (value >> shift) & 3;
        let mut tools = if blocks == sys::ATTRIB_NOT_SUPPORTED {
            Self {
                ctb_log2: 5,
                min_cb_log2: 3,
                min_tb_log2: 2,
                max_tb_log2: 5,
                depth_inter: 3,
                depth_intra: 3,
                amp: true,
                sao: false,
                temporal_mvp: false,
                transform_skip: false,
                cu_qp_delta: true,
                cu_qp_depth: 0,
                alignment: 16,
            }
        } else {
            let min_cb_log2 = field(blocks, 4) + 3;
            Self {
                ctb_log2: field(blocks, 0) + 3,
                min_cb_log2,
                min_tb_log2: field(blocks, 8) + 2,
                max_tb_log2: field(blocks, 6) + 2,
                depth_inter: field(blocks, 10),
                depth_intra: field(blocks, 14),
                amp: true,
                sao: false,
                temporal_mvp: false,
                transform_skip: false,
                cu_qp_delta: true,
                cu_qp_depth: 0,
                alignment: 1 << min_cb_log2,
            }
        };
        if features != sys::ATTRIB_NOT_SUPPORTED {
            tools.amp = field(features, 4) != 0;
            tools.sao = field(features, 6) != 0;
            tools.temporal_mvp = field(features, 10) != 0;
            tools.transform_skip = field(features, 20) != 0;
            tools.cu_qp_delta = field(features, 22) != 0;
            if tools.cu_qp_delta {
                tools.cu_qp_depth = tools.ctb_log2 - tools.min_cb_log2;
            }
        }
        tools
    }
}

pub struct Hevc {
    geometry: Geometry,
    tools: Tools,
    level: u8,
    framerate: u32,
    gop: u32,
    bits_per_second: u32,
    gpb: bool,
}

impl Hevc {
    pub fn new(
        geometry: Geometry,
        tools: Tools,
        framerate: u32,
        gop: u32,
        bits_per_second: u32,
        gpb: bool,
    ) -> Self {
        Self {
            level: level::hevc(geometry.width, geometry.height, framerate, bits_per_second),
            geometry,
            tools,
            framerate,
            gop,
            bits_per_second,
            gpb,
        }
    }

    fn ctus(&self) -> u32 {
        let ctb = 1 << self.tools.ctb_log2;
        self.geometry.padded.0.div_ceil(ctb) * self.geometry.padded.1.div_ceil(ctb)
    }

    fn slice_type(&self, frame: &Frame) -> u32 {
        match (frame.idr, self.gpb) {
            (true, _) => SLICE_I,
            (false, true) => SLICE_B,
            (false, false) => SLICE_P,
        }
    }

    fn profile_tier_level(&self, writer: &mut Writer) {
        writer.bits(2, 0);
        writer.flag(false);
        writer.bits(5, PROFILE_MAIN);
        writer.bits(32, (1 << (31 - 1)) | (1 << (31 - 2)));
        writer.flag(true);
        writer.flag(false);
        writer.flag(true);
        writer.flag(true);
        writer.bits(32, 0);
        writer.bits(12, 0);
        writer.bits(8, u32::from(self.level));
    }

    fn vps(&self) -> Writer {
        let mut vps = Writer::default();
        vps.bits(4, 0);
        vps.flag(true);
        vps.flag(true);
        vps.bits(6, 0);
        vps.bits(3, 0);
        vps.flag(true);
        vps.bits(16, 0xffff);
        self.profile_tier_level(&mut vps);
        vps.flag(false);
        vps.ue(1);
        vps.ue(0);
        vps.ue(0);
        vps.bits(6, 0);
        vps.ue(0);
        vps.flag(true);
        vps.bits(32, 1);
        vps.bits(32, self.framerate);
        vps.flag(true);
        vps.ue(0);
        vps.ue(0);
        vps.flag(false);
        vps.trailing();
        vps
    }

    fn sps(&self) -> Writer {
        let tools = &self.tools;
        let (width, height) = self.geometry.padded;
        let mut sps = Writer::default();
        sps.bits(4, 0);
        sps.bits(3, 0);
        sps.flag(true);
        self.profile_tier_level(&mut sps);
        sps.ue(0);
        sps.ue(1);
        sps.ue(width);
        sps.ue(height);
        let cropped = (width, height) != (self.geometry.width, self.geometry.height);
        sps.flag(cropped);
        if cropped {
            sps.ue(0);
            sps.ue((width - self.geometry.width) / 2);
            sps.ue(0);
            sps.ue((height - self.geometry.height) / 2);
        }
        sps.ue(0);
        sps.ue(0);
        sps.ue(POC_BITS - 4);
        sps.flag(false);
        sps.ue(1);
        sps.ue(0);
        sps.ue(0);
        sps.ue(tools.min_cb_log2 - 3);
        sps.ue(tools.ctb_log2 - tools.min_cb_log2);
        sps.ue(tools.min_tb_log2 - 2);
        sps.ue(tools.max_tb_log2 - tools.min_tb_log2);
        sps.ue(tools.depth_inter);
        sps.ue(tools.depth_intra);
        sps.flag(false);
        sps.flag(tools.amp);
        sps.flag(tools.sao);
        sps.flag(false);
        sps.ue(0);
        sps.flag(false);
        sps.flag(tools.temporal_mvp);
        sps.flag(false);
        sps.flag(true);
        self.vui(&mut sps);
        sps.flag(false);
        sps.trailing();
        sps
    }

    fn vui(&self, sps: &mut Writer) {
        sps.flag(false);
        sps.flag(false);
        sps.flag(true);
        sps.bits(3, UNSPECIFIED_VIDEO_FORMAT);
        sps.flag(false);
        sps.flag(true);
        sps.bits(8, BT709);
        sps.bits(8, BT709);
        sps.bits(8, BT709);
        sps.flag(false);
        sps.flag(false);
        sps.flag(false);
        sps.flag(false);
        sps.flag(false);
        sps.flag(true);
        sps.bits(32, 1);
        sps.bits(32, self.framerate);
        sps.flag(true);
        sps.ue(0);
        sps.flag(false);
        sps.flag(true);
        sps.flag(false);
        sps.flag(true);
        sps.flag(true);
        sps.ue(0);
        sps.ue(0);
        sps.ue(0);
        sps.ue(15);
        sps.ue(15);
    }

    fn pps(&self) -> Writer {
        let tools = &self.tools;
        let mut pps = Writer::default();
        pps.ue(0);
        pps.ue(0);
        pps.flag(false);
        pps.flag(false);
        pps.bits(3, 0);
        pps.flag(false);
        pps.flag(false);
        pps.ue(0);
        pps.ue(0);
        pps.se(INITIAL_QP - 26);
        pps.flag(false);
        pps.flag(tools.transform_skip);
        pps.flag(tools.cu_qp_delta);
        if tools.cu_qp_delta {
            pps.ue(tools.cu_qp_depth);
        }
        pps.se(0);
        pps.se(0);
        pps.flag(false);
        pps.flag(false);
        pps.flag(false);
        pps.flag(false);
        pps.flag(false);
        pps.flag(false);
        pps.flag(true);
        pps.flag(false);
        pps.flag(false);
        pps.flag(false);
        pps.ue(0);
        pps.flag(false);
        pps.flag(false);
        pps.trailing();
        pps
    }

    fn nal_type(frame: &Frame) -> u8 {
        if frame.idr { IDR_W_RADL } else { TRAIL_R }
    }

    fn reference(frame: &Frame) -> sys::PictureHevc {
        sys::PictureHevc {
            picture_id: frame.reference,
            pic_order_cnt: frame.order as i32 - 1,
            flags: sys::PICTURE_HEVC_BEFORE,
            va_reserved: [0; 4],
        }
    }
}

impl Syntax for Hevc {
    fn sequence(&self, batch: &mut Batch) -> Result<()> {
        let tools = &self.tools;
        let seq_fields = 1
            | (u32::from(tools.amp) << 11)
            | (u32::from(tools.sao) << 12)
            | (u32::from(tools.temporal_mvp) << 15);
        batch.add(
            sys::BUFFER_SEQUENCE,
            &sys::SequenceHevc {
                general_profile_idc: PROFILE_MAIN as u8,
                general_level_idc: self.level,
                intra_period: self.gop,
                intra_idr_period: self.gop,
                ip_period: 1,
                bits_per_second: self.bits_per_second,
                pic_width_in_luma_samples: self.geometry.padded.0 as u16,
                pic_height_in_luma_samples: self.geometry.padded.1 as u16,
                seq_fields,
                log2_min_luma_coding_block_size_minus3: (tools.min_cb_log2 - 3) as u8,
                log2_diff_max_min_luma_coding_block_size: (tools.ctb_log2 - tools.min_cb_log2)
                    as u8,
                log2_min_transform_block_size_minus2: (tools.min_tb_log2 - 2) as u8,
                log2_diff_max_min_transform_block_size: (tools.max_tb_log2 - tools.min_tb_log2)
                    as u8,
                max_transform_hierarchy_depth_inter: tools.depth_inter as u8,
                max_transform_hierarchy_depth_intra: tools.depth_intra as u8,
                ..unsafe { std::mem::zeroed() }
            },
        )
    }

    fn sequence_header(&self) -> Packed {
        let mut packed = Packed::default();
        packed.push(&[VPS << 1, 1], self.vps());
        packed.push(&[SPS << 1, 1], self.sps());
        packed.push(&[PPS << 1, 1], self.pps());
        packed
    }

    fn picture(&self, batch: &mut Batch, frame: &Frame) -> Result<()> {
        let tools = &self.tools;
        let mut reference_frames = [sys::PictureHevc::INVALID; 15];
        if !frame.idr {
            reference_frames[0] = Self::reference(frame);
        }
        let coding_type: u32 = if frame.idr { 1 } else { 2 };
        let pic_fields = u32::from(frame.idr)
            | (coding_type << 1)
            | (1 << 4)
            | (u32::from(tools.transform_skip) << 8)
            | (u32::from(tools.cu_qp_delta) << 9)
            | (1 << 16);
        batch.add(
            sys::BUFFER_PICTURE,
            &sys::PictureParametersHevc {
                decoded_curr_pic: sys::PictureHevc {
                    picture_id: frame.recon,
                    pic_order_cnt: frame.order as i32,
                    flags: 0,
                    va_reserved: [0; 4],
                },
                reference_frames,
                coded_buf: frame.coded,
                collocated_ref_pic_index: if tools.temporal_mvp { 0 } else { 0xff },
                pic_init_qp: INITIAL_QP as u8,
                diff_cu_qp_delta_depth: tools.cu_qp_depth as u8,
                nal_unit_type: Self::nal_type(frame),
                pic_fields,
                ..unsafe { std::mem::zeroed() }
            },
        )
    }

    fn slice_header(&self, frame: &Frame) -> Packed {
        let tools = &self.tools;
        let slice_type = self.slice_type(frame);
        let mut slice = Writer::default();
        slice.flag(true);
        if frame.idr {
            slice.flag(false);
        }
        slice.ue(0);
        slice.ue(slice_type);
        if !frame.idr {
            slice.bits(POC_BITS, frame.order & ((1 << POC_BITS) - 1));
            slice.flag(false);
            slice.ue(1);
            slice.ue(0);
            slice.ue(0);
            slice.flag(true);
            if tools.temporal_mvp {
                slice.flag(true);
            }
        }
        if tools.sao {
            slice.flag(true);
            slice.flag(true);
        }
        if slice_type != SLICE_I {
            slice.flag(false);
            if slice_type == SLICE_B {
                slice.flag(false);
                if tools.temporal_mvp {
                    slice.flag(true);
                }
            }
            slice.ue(0);
        }
        slice.se(0);
        slice.flag(false);
        slice.trailing();
        let mut packed = Packed::default();
        packed.push(&[Self::nal_type(frame) << 1, 1], slice);
        packed
    }

    fn slice(&self, batch: &mut Batch, frame: &Frame) -> Result<()> {
        let tools = &self.tools;
        let slice_type = self.slice_type(frame);
        let mut ref_pic_list0 = [sys::PictureHevc::INVALID; 15];
        let mut ref_pic_list1 = [sys::PictureHevc::INVALID; 15];
        if !frame.idr {
            ref_pic_list0[0] = Self::reference(frame);
            if slice_type == SLICE_B {
                ref_pic_list1[0] = ref_pic_list0[0];
            }
        }
        let temporal_mvp = tools.temporal_mvp && !frame.idr;
        let slice_fields = 1
            | (u32::from(temporal_mvp) << 4)
            | (u32::from(tools.sao) << 5)
            | (u32::from(tools.sao) << 6)
            | (1 << 13);
        batch.add(
            sys::BUFFER_SLICE,
            &sys::SliceHevc {
                num_ctu_in_slice: self.ctus(),
                slice_type: slice_type as u8,
                ref_pic_list0,
                ref_pic_list1,
                max_num_merge_cand: 5,
                slice_fields,
                ..unsafe { std::mem::zeroed() }
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hevc() -> Hevc {
        let unknown = sys::ATTRIB_NOT_SUPPORTED;
        let geometry = Geometry::new(1920, 1080, (16, 16));
        Hevc::new(
            geometry,
            Tools::new(unknown, unknown),
            60,
            60,
            30_000_000,
            false,
        )
    }

    #[test]
    fn muxer_reads_the_parameter_sets() {
        let configuration = crate::mp4::hevc::configuration(&hevc().sequence_header().bytes)
            .expect("the parameter sets parse");
        assert_eq!(configuration[8..13], [1, 0x01, 0x60, 0x00, 0x00]);
        assert_eq!(configuration[14..20], [0xb0, 0, 0, 0, 0, 0]);
        assert_eq!(configuration[20], 153);
        assert_eq!(configuration[24..27], [0xfd, 0xf8, 0xf8]);
    }

    #[test]
    fn writes_p_slice_headers() {
        let frame = Frame {
            idr: false,
            order: 1,
            idr_id: 0,
            recon: 0,
            reference: 1,
            coded: 2,
        };
        let packed = hevc().slice_header(&frame);
        assert_eq!(
            packed.bytes,
            [0, 0, 0, 1, 0x02, 0x01, 0xd0, 0x00, 0x97, 0x68]
        );
        assert_eq!(packed.bit_length, 80);
    }
}
