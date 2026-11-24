use std::{
    fs,
    os::fd::{AsFd, AsRawFd},
    path::PathBuf,
};

use anyhow::{Context, Result, anyhow};
use rustix::fs::{major, minor};
use wayland_client::{
    Connection, Dispatch, QueueHandle, delegate_noop, protocol::wl_buffer::WlBuffer,
};
use wayland_protocols::wp::linux_dmabuf::zv1::client::{
    zwp_linux_buffer_params_v1::{self, Flags, ZwpLinuxBufferParamsV1},
    zwp_linux_dmabuf_v1::ZwpLinuxDmabufV1,
};

use super::State;
use crate::linux::{
    gpu::Bo,
    pipeline::{Format, Pipeline, Plane},
};

const FOURCCS: [u32; 2] = [u32::from_le_bytes(*b"XR24"), u32::from_le_bytes(*b"AR24")];
const LINEAR: u64 = 0;

#[derive(Default)]
pub struct Constraints {
    pub width: u32,
    pub height: u32,
    pub device: Option<u64>,
    pub formats: Vec<(u32, Vec<u64>)>,
}

pub struct Buffer {
    bo: Bo,
    wayland: WlBuffer,
}

impl Buffer {
    pub fn allocate(
        constraints: &Constraints,
        pipeline: &mut Pipeline,
        dmabuf: &ZwpLinuxDmabufV1,
        queue: &QueueHandle<State>,
    ) -> Result<Self> {
        let device = constraints
            .device
            .context("the desktop can't record the window into GPU buffers")?;
        let shared = same_gpu(device, pipeline.gbm().node);
        let (fourcc, modifiers) = FOURCCS
            .into_iter()
            .find_map(|fourcc| {
                let (_, offered) = constraints
                    .formats
                    .iter()
                    .find(|(format, _)| *format == fourcc)?;
                let importable = pipeline.modifiers(fourcc);
                let modifiers: Vec<u64> = offered
                    .iter()
                    .copied()
                    .filter(|modifier| importable.contains(modifier))
                    .filter(|modifier| shared || *modifier == LINEAR)
                    .collect();
                (!modifiers.is_empty()).then_some((fourcc, modifiers))
            })
            .context("the GPU and the desktop share no buffer format")?;
        let (width, height) = (constraints.width, constraints.height);
        let bo = pipeline.gbm().allocate(width, height, fourcc, &modifiers)?;
        if let Err(error) = pipeline.configure(Format {
            width,
            height,
            fourcc,
            modifier: bo.modifier,
        }) {
            pipeline.gbm().release(bo);
            return Err(error);
        }
        let params = dmabuf.create_params(queue, ());
        params.add(
            bo.fd.as_fd(),
            0,
            bo.offset,
            bo.stride,
            (bo.modifier >> 32) as u32,
            bo.modifier as u32,
        );
        let wayland = params.create_immed(
            width as i32,
            height as i32,
            fourcc,
            Flags::empty(),
            queue,
            (),
        );
        params.destroy();
        Ok(Self { bo, wayland })
    }

    pub fn wayland(&self) -> &WlBuffer {
        &self.wayland
    }

    pub fn key(&self) -> usize {
        self.bo.fd.as_raw_fd() as usize
    }

    pub fn plane(&self) -> Plane {
        Plane {
            fd: self.bo.fd.as_raw_fd(),
            offset: self.bo.offset,
            stride: self.bo.stride,
        }
    }

    pub fn release(self, pipeline: &mut Pipeline) {
        self.wayland.destroy();
        pipeline.forget(self.key());
        pipeline.gbm().release(self.bo);
    }
}

fn same_gpu(first: u64, second: u64) -> bool {
    first == second || gpu(first).is_some_and(|path| gpu(second) == Some(path))
}

fn gpu(device: u64) -> Option<PathBuf> {
    fs::canonicalize(format!(
        "/sys/dev/char/{}:{}/device",
        major(device),
        minor(device)
    ))
    .ok()
}

impl Dispatch<ZwpLinuxBufferParamsV1, ()> for State {
    fn event(
        state: &mut Self,
        _: &ZwpLinuxBufferParamsV1,
        event: zwp_linux_buffer_params_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let zwp_linux_buffer_params_v1::Event::Failed = event {
            state
                .ending
                .fail(anyhow!("the desktop refused the GPU buffer for the window"));
        }
    }
}

delegate_noop!(State: ignore ZwpLinuxDmabufV1);
delegate_noop!(State: ignore WlBuffer);
