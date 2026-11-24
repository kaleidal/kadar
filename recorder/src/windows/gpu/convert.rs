use anyhow::Result;
use windows::Win32::Graphics::{
    Direct3D11::*,
    Dxgi::Common::{DXGI_FORMAT_R8_UNORM, DXGI_FORMAT_R8G8_UNORM},
};

use super::{Shaders, views};

pub struct Nv12 {
    sources: Vec<ID3D11ShaderResourceView>,
    planes: Vec<(ID3D11RenderTargetView, ID3D11RenderTargetView)>,
    size: (u32, u32),
}

impl Nv12 {
    pub fn new(
        device: &ID3D11Device,
        sources: &[ID3D11Texture2D],
        targets: &[ID3D11Texture2D],
        size: (u32, u32),
    ) -> Result<Self> {
        Ok(Self {
            sources: sources
                .iter()
                .map(|texture| views::source(device, texture))
                .collect::<Result<_>>()?,
            planes: targets
                .iter()
                .map(|texture| {
                    Ok((
                        views::target(device, texture, Some(DXGI_FORMAT_R8_UNORM))?,
                        views::target(device, texture, Some(DXGI_FORMAT_R8G8_UNORM))?,
                    ))
                })
                .collect::<Result<_>>()?,
            size,
        })
    }

    pub fn convert(&self, context: &ID3D11DeviceContext, shaders: &Shaders, slot: usize) {
        let (luma, chroma) = &self.planes[slot];
        let source = &self.sources[slot];
        shaders.draw(context, &shaders.luma, source, luma, self.size);
        shaders.draw(
            context,
            &shaders.chroma,
            source,
            chroma,
            (self.size.0 / 2, self.size.1 / 2),
        );
    }
}
