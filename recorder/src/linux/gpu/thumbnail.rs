use anyhow::Result;
use glow::HasContext;

use super::Blit;
use crate::output::Thumbnail;

pub fn capture(gl: &glow::Context, blit: &Blit, width: i32) -> Result<Thumbnail> {
    let height = (i64::from(blit.height) * i64::from(width) / i64::from(blit.width)) as i32;
    let level = ((blit.width / width).max(1).ilog2() as i32).min(blit.levels - 1);
    let (source_width, source_height) =
        ((blit.width >> level).max(1), (blit.height >> level).max(1));
    let mut pixels = vec![0; width as usize * height as usize * 4];
    unsafe {
        gl.bind_texture(glow::TEXTURE_2D, Some(blit.target));
        gl.generate_mipmap(glow::TEXTURE_2D);
        gl.bind_texture(glow::TEXTURE_2D, None);
        let source = gl.create_framebuffer().map_err(anyhow::Error::msg)?;
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(source));
        gl.framebuffer_texture_2d(
            glow::READ_FRAMEBUFFER,
            glow::COLOR_ATTACHMENT0,
            glow::TEXTURE_2D,
            Some(blit.target),
            level,
        );
        let texture = gl.create_texture().map_err(anyhow::Error::msg)?;
        gl.bind_texture(glow::TEXTURE_2D, Some(texture));
        gl.tex_storage_2d(glow::TEXTURE_2D, 1, glow::RGBA8, width, height);
        gl.bind_texture(glow::TEXTURE_2D, None);
        let destination = gl.create_framebuffer().map_err(anyhow::Error::msg)?;
        gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(destination));
        gl.framebuffer_texture_2d(
            glow::DRAW_FRAMEBUFFER,
            glow::COLOR_ATTACHMENT0,
            glow::TEXTURE_2D,
            Some(texture),
            0,
        );
        gl.blit_framebuffer(
            0,
            0,
            source_width,
            source_height,
            0,
            0,
            width,
            height,
            glow::COLOR_BUFFER_BIT,
            glow::LINEAR,
        );
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(destination));
        gl.read_pixels(
            0,
            0,
            width,
            height,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            glow::PixelPackData::Slice(Some(&mut pixels)),
        );
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER, None);
        gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, None);
        gl.delete_framebuffer(destination);
        gl.delete_framebuffer(source);
        gl.delete_texture(texture);
    }
    Ok(Thumbnail {
        width: width as u32,
        height: height as u32,
        pixels,
    })
}
