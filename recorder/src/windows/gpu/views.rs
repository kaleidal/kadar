use anyhow::{Context, Result};
use windows::Win32::Graphics::{Direct3D11::*, Dxgi::Common::DXGI_FORMAT};

pub fn source(
    device: &ID3D11Device,
    texture: &ID3D11Texture2D,
) -> Result<ID3D11ShaderResourceView> {
    let mut view = None;
    unsafe { device.CreateShaderResourceView(texture, None, Some(&mut view)) }?;
    view.context("Direct3D returned no shader resource view")
}

pub fn target(
    device: &ID3D11Device,
    texture: &ID3D11Texture2D,
    format: Option<DXGI_FORMAT>,
) -> Result<ID3D11RenderTargetView> {
    let description = format.map(|format| D3D11_RENDER_TARGET_VIEW_DESC {
        Format: format,
        ViewDimension: D3D11_RTV_DIMENSION_TEXTURE2D,
        Anonymous: D3D11_RENDER_TARGET_VIEW_DESC_0 {
            Texture2D: D3D11_TEX2D_RTV { MipSlice: 0 },
        },
    });
    let mut view = None;
    unsafe {
        device.CreateRenderTargetView(
            texture,
            description
                .as_ref()
                .map(|description| description as *const _),
            Some(&mut view),
        )
    }?;
    view.context("Direct3D returned no render target view")
}
