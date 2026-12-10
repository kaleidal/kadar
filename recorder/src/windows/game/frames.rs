use std::ptr;

use anyhow::{Context, Result};
use windows::{
    Win32::{
        Foundation::{HANDLE, HWND},
        Graphics::{
            Direct3D::D3D11_SRV_DIMENSION_TEXTURE2D,
            Direct3D11::*,
            Dxgi::Common::{
                DXGI_FORMAT, DXGI_FORMAT_R16G16B16A16_FLOAT, DXGI_FORMAT_R32G32B32A32_FLOAT,
                DXGI_SAMPLE_DESC,
            },
        },
        System::Threading::ReleaseMutex,
    },
    core::Interface,
};

use super::{
    protocol::{self, CAPTURE_MEMORY, HookInfo, MemoryData, TextureData},
    shared::{self, Mapping},
};

/// The frames the hook shares: either a texture on the GPU, or two copies in
/// shared memory when the game's GPU can't share one.
pub struct Frames {
    pub view: ID3D11ShaderResourceView,
    pub size: (u32, u32),
    pub flip: bool,
    pub linear: bool,
    memory: Option<Memory>,
    _mapping: Mapping,
}

struct Memory {
    texture: ID3D11Texture2D,
    data: *mut MemoryData,
    pitch: usize,
}

unsafe impl Send for Frames {}

impl Frames {
    pub fn open(info: &HookInfo, window: HWND, device: &ID3D11Device) -> Result<Option<Self>> {
        let Some(mapping) = [window.0 as u64, u64::from(info.window)]
            .into_iter()
            .map(|window| {
                Mapping::open(
                    &protocol::name(&format!("{}_{window}_", protocol::TEXTURE), info.map_id),
                    info.map_size as usize,
                )
            })
            .find_map(Result::transpose)
            .transpose()?
        else {
            return Ok(None);
        };
        let format = DXGI_FORMAT(info.format as i32);
        let size = (info.width, info.height);
        let (texture, memory) = if info.kind == CAPTURE_MEMORY {
            let texture = writable(device, size, format)?;
            let memory = Memory {
                texture: texture.clone(),
                data: mapping.pointer(),
                pitch: info.pitch as usize,
            };
            (texture, Some(memory))
        } else {
            let handle = unsafe { (*mapping.pointer::<TextureData>()).handle };
            let mut texture: Option<ID3D11Texture2D> = None;
            unsafe { device.OpenSharedResource(HANDLE(handle as usize as *mut _), &mut texture) }?;
            (texture.context("Direct3D opened no shared texture")?, None)
        };
        Ok(Some(Self {
            view: view(device, &texture, format)?,
            size,
            flip: info.flip,
            linear: format == DXGI_FORMAT_R16G16B16A16_FLOAT
                || format == DXGI_FORMAT_R32G32B32A32_FLOAT,
            memory,
            _mapping: mapping,
        }))
    }

    /// Brings the newest frame into the view, false when the hook is
    /// writing both copies in shared memory right now.
    pub fn update(&self, context: &ID3D11DeviceContext, mutexes: [HANDLE; 2]) -> Result<bool> {
        let Some(memory) = &self.memory else {
            return Ok(true);
        };
        let last = unsafe { ptr::read_volatile(&raw const (*memory.data).last) };
        if !(0..=1).contains(&last) {
            return Ok(false);
        }
        let Some(index) = [last as usize, 1 - last as usize]
            .into_iter()
            .find(|index| shared::signalled(mutexes[*index]))
        else {
            return Ok(false);
        };
        let copied = memory.copy(context, index, self.size.1 as usize);
        unsafe { ReleaseMutex(mutexes[index]) }?;
        copied.map(|()| true)
    }
}

impl Memory {
    fn copy(&self, context: &ID3D11DeviceContext, index: usize, rows: usize) -> Result<()> {
        let source = unsafe {
            self.data
                .cast::<u8>()
                .add((*self.data).offsets[index] as usize)
        };
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        unsafe {
            context.Map(
                &self.texture,
                0,
                D3D11_MAP_WRITE_DISCARD,
                0,
                Some(&mut mapped),
            )
        }?;
        let row = self.pitch.min(mapped.RowPitch as usize);
        for y in 0..rows {
            unsafe {
                ptr::copy_nonoverlapping(
                    source.add(y * self.pitch),
                    mapped.pData.cast::<u8>().add(y * mapped.RowPitch as usize),
                    row,
                );
            }
        }
        unsafe { context.Unmap(&self.texture, 0) };
        Ok(())
    }
}

fn writable(
    device: &ID3D11Device,
    (width, height): (u32, u32),
    format: DXGI_FORMAT,
) -> Result<ID3D11Texture2D> {
    let description = D3D11_TEXTURE2D_DESC {
        Width: width,
        Height: height,
        MipLevels: 1,
        ArraySize: 1,
        Format: format,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Usage: D3D11_USAGE_DYNAMIC,
        BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
        CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32,
        MiscFlags: 0,
    };
    let mut texture = None;
    unsafe { device.CreateTexture2D(&description, None, Some(&mut texture)) }?;
    texture.context("Direct3D returned no texture")
}

fn view(
    device: &ID3D11Device,
    texture: &ID3D11Texture2D,
    format: DXGI_FORMAT,
) -> Result<ID3D11ShaderResourceView> {
    let description = D3D11_SHADER_RESOURCE_VIEW_DESC {
        Format: format,
        ViewDimension: D3D11_SRV_DIMENSION_TEXTURE2D,
        Anonymous: D3D11_SHADER_RESOURCE_VIEW_DESC_0 {
            Texture2D: D3D11_TEX2D_SRV {
                MostDetailedMip: 0,
                MipLevels: 1,
            },
        },
    };
    let mut view = None;
    unsafe {
        device.CreateShaderResourceView(
            &texture.cast::<ID3D11Resource>()?,
            Some(&description),
            Some(&mut view),
        )
    }?;
    view.context("Direct3D returned no shader resource view")
}
