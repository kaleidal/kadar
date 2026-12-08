use std::ffi::c_void;

use anyhow::Result;

use super::{
    bits::Packed,
    device::Device,
    sys::{self, Id, call},
};

/// The visible picture and the surface size the driver encodes it in.
#[derive(Clone, Copy)]
pub struct Geometry {
    pub width: u32,
    pub height: u32,
    pub padded: (u32, u32),
}

impl Geometry {
    pub fn new(width: u32, height: u32, alignment: (u32, u32)) -> Self {
        Self {
            width,
            height,
            padded: (
                width.next_multiple_of(alignment.0),
                height.next_multiple_of(alignment.1),
            ),
        }
    }
}

/// One picture of an IDR-led, P-only stream.
pub struct Frame {
    pub idr: bool,
    pub order: u32,
    pub idr_id: u16,
    pub recon: Id,
    pub reference: Id,
    pub coded: Id,
}

/// The codec-specific parameter buffers and headers of a stream.
pub trait Syntax: Send {
    fn sequence(&self, batch: &mut Batch) -> Result<()>;
    fn sequence_header(&self) -> Packed;
    fn picture(&self, batch: &mut Batch, frame: &Frame) -> Result<()>;
    fn slice_header(&self, frame: &Frame) -> Packed;
    fn slice(&self, batch: &mut Batch, frame: &Frame) -> Result<()>;
}

/// The buffers of one picture, destroyed once the picture is submitted.
pub struct Batch<'a> {
    device: &'a Device,
    context: Id,
    buffers: Vec<Id>,
}

impl<'a> Batch<'a> {
    pub fn new(device: &'a Device, context: Id) -> Self {
        Self {
            device,
            context,
            buffers: Vec::new(),
        }
    }

    pub fn add<T>(&mut self, kind: i32, value: &T) -> Result<()> {
        self.create(kind, std::ptr::from_ref(value).cast(), size_of::<T>())
    }

    pub fn misc<T>(&mut self, kind: u32, data: T) -> Result<()> {
        self.add(sys::BUFFER_MISC, &sys::Misc { kind, data })
    }

    pub fn packed(&mut self, kind: u32, packed: &Packed) -> Result<()> {
        self.add(
            sys::BUFFER_PACKED_PARAMETERS,
            &sys::PackedHeader {
                kind,
                bit_length: packed.bit_length,
                has_emulation_bytes: 1,
                ..Default::default()
            },
        )?;
        self.create(
            sys::BUFFER_PACKED_DATA,
            packed.bytes.as_ptr().cast(),
            packed.bytes.len(),
        )
    }

    pub fn render(&mut self, surface: Id) -> Result<()> {
        let display = &self.device.display;
        call!(
            display.api,
            vaBeginPicture(display.raw, self.context, surface)
        )?;
        call!(
            display.api,
            vaRenderPicture(
                display.raw,
                self.context,
                self.buffers.as_mut_ptr(),
                self.buffers.len() as i32
            )
        )?;
        call!(display.api, vaEndPicture(display.raw, self.context))
    }

    fn create(&mut self, kind: i32, data: *const c_void, size: usize) -> Result<()> {
        let display = &self.device.display;
        let mut buffer = sys::INVALID_ID;
        call!(
            display.api,
            vaCreateBuffer(
                display.raw,
                self.context,
                kind,
                size as u32,
                1,
                data.cast_mut(),
                &mut buffer
            )
        )?;
        self.buffers.push(buffer);
        Ok(())
    }
}

impl Drop for Batch<'_> {
    fn drop(&mut self) {
        let display = &self.device.display;
        for buffer in &self.buffers {
            let _ = call!(display.api, vaDestroyBuffer(display.raw, *buffer));
        }
    }
}
