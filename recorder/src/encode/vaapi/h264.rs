use anyhow::Result;

use super::{
    bits::{Packed, Writer},
    level,
    picture::{Batch, Frame, Geometry, Syntax},
    sys,
};

const PROFILE_HIGH: u32 = 100;
const CONSTRAINED_NO_B_FRAMES: u32 = 0b0000_1100;
const SPS: u8 = 7;
const PPS: u8 = 8;
const IDR: u8 = 5;
const NON_IDR: u8 = 1;
const SLICE_P: u32 = 0;
const SLICE_I: u32 = 2;
const ALL_SLICES: u32 = 5;
const INITIAL_QP: i32 = 30;
const POC_TYPE: u32 = 2;
const BT709: u32 = 1;
const UNSPECIFIED_VIDEO_FORMAT: u32 = 5;

pub struct H264 {
    geometry: Geometry,
    level: u8,
    framerate: u32,
    gop: u32,
    bits_per_second: u32,
    frame_num_bits: u32,
}

impl H264 {
    pub fn new(geometry: Geometry, framerate: u32, gop: u32, bits_per_second: u32) -> Self {
        let (width, height) = Self::macroblocks(&geometry);
        Self {
            level: level::h264(width, height, framerate, bits_per_second),
            geometry,
            framerate,
            gop,
            bits_per_second,
            frame_num_bits: (u32::BITS - gop.leading_zeros()).max(4),
        }
    }

    fn macroblocks(geometry: &Geometry) -> (u32, u32) {
        (geometry.padded.0 / 16, geometry.padded.1 / 16)
    }

    fn crop(&self) -> Option<(u32, u32)> {
        let (width, height) = self.geometry.padded;
        ((width, height) != (self.geometry.width, self.geometry.height)).then_some((
            (width - self.geometry.width) / 2,
            (height - self.geometry.height) / 2,
        ))
    }

    fn sps(&self) -> Writer {
        let (width, height) = Self::macroblocks(&self.geometry);
        let mut sps = Writer::default();
        sps.bits(8, PROFILE_HIGH);
        sps.bits(8, CONSTRAINED_NO_B_FRAMES);
        sps.bits(8, u32::from(self.level));
        sps.ue(0);
        sps.ue(1);
        sps.ue(0);
        sps.ue(0);
        sps.flag(false);
        sps.flag(false);
        sps.ue(self.frame_num_bits - 4);
        sps.ue(POC_TYPE);
        sps.ue(1);
        sps.flag(false);
        sps.ue(width - 1);
        sps.ue(height - 1);
        sps.flag(true);
        sps.flag(true);
        let crop = self.crop();
        sps.flag(crop.is_some());
        if let Some((right, bottom)) = crop {
            sps.ue(0);
            sps.ue(right);
            sps.ue(0);
            sps.ue(bottom);
        }
        sps.flag(true);
        self.vui(&mut sps);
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
        sps.flag(true);
        sps.bits(32, 1);
        sps.bits(32, 2 * self.framerate);
        sps.flag(true);
        sps.flag(false);
        sps.flag(false);
        sps.flag(false);
        sps.flag(true);
        sps.flag(true);
        sps.ue(0);
        sps.ue(0);
        sps.ue(15);
        sps.ue(15);
        sps.ue(0);
        sps.ue(1);
    }

    fn pps() -> Writer {
        let mut pps = Writer::default();
        pps.ue(0);
        pps.ue(0);
        pps.flag(true);
        pps.flag(false);
        pps.ue(0);
        pps.ue(0);
        pps.ue(0);
        pps.flag(false);
        pps.bits(2, 0);
        pps.se(INITIAL_QP - 26);
        pps.se(0);
        pps.se(0);
        pps.flag(false);
        pps.flag(false);
        pps.flag(false);
        pps.flag(true);
        pps.flag(false);
        pps.se(0);
        pps.trailing();
        pps
    }

    fn picture_order(frame: &Frame) -> i32 {
        2 * frame.order as i32
    }

    fn reference(frame: &Frame) -> sys::PictureH264 {
        let order = 2 * (frame.order as i32 - 1);
        sys::PictureH264 {
            picture_id: frame.reference,
            frame_idx: frame.order - 1,
            flags: sys::PICTURE_H264_SHORT_TERM,
            top_field_order_cnt: order,
            bottom_field_order_cnt: order,
            va_reserved: [0; 4],
        }
    }
}

impl Syntax for H264 {
    fn sequence(&self, batch: &mut Batch) -> Result<()> {
        let (width, height) = Self::macroblocks(&self.geometry);
        let crop = self.crop();
        let seq_fields =
            1 | (1 << 2) | (1 << 5) | ((self.frame_num_bits - 4) << 6) | (POC_TYPE << 10);
        let vui_fields = (1 << 1) | (1 << 2) | (15 << 3) | (15 << 8) | (1 << 13) | (1 << 15);
        batch.add(
            sys::BUFFER_SEQUENCE,
            &sys::SequenceH264 {
                level_idc: self.level,
                intra_period: self.gop,
                intra_idr_period: self.gop,
                ip_period: 1,
                bits_per_second: self.bits_per_second,
                max_num_ref_frames: 1,
                picture_width_in_mbs: width as u16,
                picture_height_in_mbs: height as u16,
                seq_fields,
                frame_cropping_flag: u8::from(crop.is_some()),
                frame_crop_right_offset: crop.map_or(0, |(right, _)| right),
                frame_crop_bottom_offset: crop.map_or(0, |(_, bottom)| bottom),
                vui_parameters_present_flag: 1,
                vui_fields,
                num_units_in_tick: 1,
                time_scale: 2 * self.framerate,
                ..unsafe { std::mem::zeroed() }
            },
        )
    }

    fn sequence_header(&self) -> Packed {
        let mut packed = Packed::default();
        packed.push(&[0x60 | SPS], self.sps());
        packed.push(&[0x60 | PPS], Self::pps());
        packed
    }

    fn picture(&self, batch: &mut Batch, frame: &Frame) -> Result<()> {
        let mut reference_frames = [sys::PictureH264::INVALID; 16];
        if !frame.idr {
            reference_frames[0] = Self::reference(frame);
        }
        let order = Self::picture_order(frame);
        let pic_fields = u32::from(frame.idr) | (1 << 1) | (1 << 3) | (1 << 8);
        batch.add(
            sys::BUFFER_PICTURE,
            &sys::PictureParametersH264 {
                curr_pic: sys::PictureH264 {
                    picture_id: frame.recon,
                    frame_idx: frame.order,
                    flags: 0,
                    top_field_order_cnt: order,
                    bottom_field_order_cnt: order,
                    va_reserved: [0; 4],
                },
                reference_frames,
                coded_buf: frame.coded,
                frame_num: frame.order as u16,
                pic_init_qp: INITIAL_QP as u8,
                pic_fields,
                ..unsafe { std::mem::zeroed() }
            },
        )
    }

    fn slice_header(&self, frame: &Frame) -> Packed {
        let mut slice = Writer::default();
        slice.ue(0);
        slice.ue(ALL_SLICES + if frame.idr { SLICE_I } else { SLICE_P });
        slice.ue(0);
        slice.bits(
            self.frame_num_bits,
            frame.order & ((1 << self.frame_num_bits) - 1),
        );
        if frame.idr {
            slice.ue(u32::from(frame.idr_id));
            slice.flag(false);
            slice.flag(false);
        } else {
            slice.flag(false);
            slice.flag(false);
            slice.flag(false);
            slice.ue(0);
        }
        slice.se(0);
        let (reference, kind) = if frame.idr { (3, IDR) } else { (1, NON_IDR) };
        let mut packed = Packed::default();
        packed.push(&[(reference << 5) | kind], slice);
        packed
    }

    fn slice(&self, batch: &mut Batch, frame: &Frame) -> Result<()> {
        let (width, height) = Self::macroblocks(&self.geometry);
        let mut ref_pic_list0 = [sys::PictureH264::INVALID; 32];
        if !frame.idr {
            ref_pic_list0[0] = Self::reference(frame);
        }
        batch.add(
            sys::BUFFER_SLICE,
            &sys::SliceH264 {
                num_macroblocks: width * height,
                macroblock_info: sys::INVALID_ID,
                slice_type: (if frame.idr { SLICE_I } else { SLICE_P }) as u8,
                idr_pic_id: frame.idr_id,
                direct_spatial_mv_pred_flag: 1,
                ref_pic_list0,
                ref_pic_list1: [sys::PictureH264::INVALID; 32],
                ..unsafe { std::mem::zeroed() }
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h264() -> H264 {
        H264::new(Geometry::new(1920, 1080, (16, 16)), 60, 60, 30_000_000)
    }

    #[test]
    fn muxer_reads_the_parameter_sets() {
        let configuration = crate::mp4::h264::configuration(&h264().sequence_header().bytes)
            .expect("the parameter sets parse");
        assert_eq!(configuration[8..12], [1, 100, 0x0c, 42]);
        assert_eq!(
            configuration[configuration.len() - 4..],
            [0xfd, 0xf8, 0xf8, 0]
        );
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
        let packed = h264().slice_header(&frame);
        assert_eq!(packed.bytes, [0, 0, 0, 1, 0x21, 0x9a, 0x08, 0xc0]);
        assert_eq!(packed.bit_length, 58);
    }
}
