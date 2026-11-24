use anyhow::Result;
use windows::Win32::Graphics::{Direct3D11::*, Dxgi::Common::DXGI_FORMAT_R8G8B8A8_UNORM};

use super::{Shaders, texture, views};
use crate::output::Thumbnail;

const WIDTH: u32 = 640;
const BYTES_PER_PIXEL: usize = 4;

pub struct Thumbnails {
    sources: Vec<ID3D11ShaderResourceView>,
    target: ID3D11Texture2D,
    view: ID3D11RenderTargetView,
    staging: ID3D11Texture2D,
    size: (u32, u32),
}

impl Thumbnails {
    pub fn new(
        device: &ID3D11Device,
        sources: &[ID3D11Texture2D],
        (width, height): (u32, u32),
    ) -> Result<Self> {
        let size = (
            WIDTH,
            (u64::from(height) * u64::from(WIDTH) / u64::from(width)).max(1) as u32,
        );
        let target = texture(
            device,
            size,
            DXGI_FORMAT_R8G8B8A8_UNORM,
            D3D11_BIND_RENDER_TARGET,
        )?;
        Ok(Self {
            sources: sources
                .iter()
                .map(|texture| views::source(device, texture))
                .collect::<Result<_>>()?,
            view: views::target(device, &target, None)?,
            staging: texture(device, size, DXGI_FORMAT_R8G8B8A8_UNORM, D3D11_BIND_FLAG(0))?,
            target,
            size,
        })
    }

    pub fn capture(
        &self,
        context: &ID3D11DeviceContext,
        shaders: &Shaders,
        slot: usize,
    ) -> Result<Thumbnail> {
        shaders.draw(
            context,
            &shaders.thumbnail,
            &self.sources[slot],
            &self.view,
            self.size,
        );
        let (width, height) = (self.size.0 as usize, self.size.1 as usize);
        let row = width * BYTES_PER_PIXEL;
        let mut pixels = Vec::with_capacity(row * height);
        unsafe {
            context.CopyResource(&self.staging, &self.target);
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            context.Map(&self.staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
            let rows = std::slice::from_raw_parts(
                mapped.pData.cast::<u8>(),
                mapped.RowPitch as usize * height,
            );
            for line in rows.chunks(mapped.RowPitch as usize) {
                pixels.extend_from_slice(&line[..row]);
            }
            context.Unmap(&self.staging, 0);
        }
        Ok(Thumbnail {
            width: self.size.0,
            height: self.size.1,
            pixels,
        })
    }
}
