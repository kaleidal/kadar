use anyhow::{Context, Result, anyhow};
use windows::{
    Win32::Graphics::{
        Direct3D::{D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST, Fxc::D3DCompile, ID3DBlob},
        Direct3D11::*,
    },
    core::{PCSTR, s},
};

const SOURCE: &str = include_str!("shaders.hlsl");

pub struct Shaders {
    vertex: ID3D11VertexShader,
    pub luma: ID3D11PixelShader,
    pub chroma: ID3D11PixelShader,
    pub thumbnail: ID3D11PixelShader,
    game: [ID3D11PixelShader; 4],
    smooth: ID3D11SamplerState,
}

impl Shaders {
    pub fn new(device: &ID3D11Device) -> Result<Self> {
        let mut vertex = None;
        unsafe {
            device.CreateVertexShader(
                &compile(s!("fullscreen"), s!("vs_5_0"))?,
                None,
                Some(&mut vertex),
            )
        }?;
        let pixel = |entry| -> Result<ID3D11PixelShader> {
            let mut shader = None;
            unsafe {
                device.CreatePixelShader(&compile(entry, s!("ps_5_0"))?, None, Some(&mut shader))
            }?;
            shader.context("Direct3D returned no pixel shader")
        };
        let mut smooth = None;
        unsafe {
            device.CreateSamplerState(
                &D3D11_SAMPLER_DESC {
                    Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR,
                    AddressU: D3D11_TEXTURE_ADDRESS_CLAMP,
                    AddressV: D3D11_TEXTURE_ADDRESS_CLAMP,
                    AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
                    MaxLOD: f32::MAX,
                    ..Default::default()
                },
                Some(&mut smooth),
            )
        }?;
        Ok(Self {
            vertex: vertex.context("Direct3D returned no vertex shader")?,
            luma: pixel(s!("luma"))?,
            chroma: pixel(s!("chroma"))?,
            thumbnail: pixel(s!("thumbnail"))?,
            game: [
                pixel(s!("game_upright"))?,
                pixel(s!("game_flipped"))?,
                pixel(s!("game_linear"))?,
                pixel(s!("game_linear_flipped"))?,
            ],
            smooth: smooth.context("Direct3D returned no sampler")?,
        })
    }

    /// Draws a game's frame upright and gamma encoded, whichever way up and
    /// in whichever light the game rendered it.
    pub fn game(&self, flip: bool, linear: bool) -> &ID3D11PixelShader {
        &self.game[usize::from(flip) | usize::from(linear) << 1]
    }

    pub fn draw(
        &self,
        context: &ID3D11DeviceContext,
        pixel: &ID3D11PixelShader,
        source: &ID3D11ShaderResourceView,
        target: &ID3D11RenderTargetView,
        (width, height): (u32, u32),
    ) {
        unsafe {
            context.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            context.VSSetShader(&self.vertex, None);
            context.PSSetShader(pixel, None);
            context.PSSetSamplers(0, Some(&[Some(self.smooth.clone())]));
            context.PSSetShaderResources(0, Some(&[Some(source.clone())]));
            context.OMSetRenderTargets(Some(&[Some(target.clone())]), None);
            context.RSSetViewports(Some(&[D3D11_VIEWPORT {
                Width: width as f32,
                Height: height as f32,
                MaxDepth: 1.0,
                ..Default::default()
            }]));
            context.Draw(3, 0);
            context.OMSetRenderTargets(Some(&[None]), None);
            context.PSSetShaderResources(0, Some(&[None]));
        }
    }
}

fn compile(entry: PCSTR, target: PCSTR) -> Result<Vec<u8>> {
    let mut code: Option<ID3DBlob> = None;
    let mut errors: Option<ID3DBlob> = None;
    let compiled = unsafe {
        D3DCompile(
            SOURCE.as_ptr().cast(),
            SOURCE.len(),
            s!("shaders.hlsl"),
            None,
            None,
            entry,
            target,
            0,
            0,
            &mut code,
            Some(&mut errors),
        )
    };
    if let Err(error) = compiled {
        let message = errors.map(|errors| blob(&errors)).unwrap_or_default();
        return Err(anyhow!("{error}: {}", String::from_utf8_lossy(&message)));
    }
    Ok(blob(&code.context("the shader compiler returned nothing")?))
}

fn blob(blob: &ID3DBlob) -> Vec<u8> {
    unsafe {
        std::slice::from_raw_parts(blob.GetBufferPointer().cast::<u8>(), blob.GetBufferSize())
    }
    .to_vec()
}
