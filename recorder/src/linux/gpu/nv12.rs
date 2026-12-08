use anyhow::{Result, anyhow};
use glow::HasContext;

use super::{
    blit::program,
    egl::{Dmabuf, Egl, Image},
};
use crate::encode::vaapi::{self, Exported};

const LUMA: &str = "#version 450 core
layout(binding = 0) uniform sampler2D frame;
out float luma;
void main() {
    ivec2 texel = min(ivec2(gl_FragCoord.xy), textureSize(frame, 0) - 1);
    vec3 rgb = texelFetch(frame, texel, 0).rgb;
    luma = dot(rgb, vec3(0.2126, 0.7152, 0.0722)) * (219.0 / 255.0) + 16.0 / 255.0;
}";

const CHROMA: &str = "#version 450 core
layout(binding = 0) uniform sampler2D frame;
out vec2 chroma;
void main() {
    ivec2 limit = textureSize(frame, 0) - 1;
    ivec2 origin = ivec2(gl_FragCoord.xy) * 2;
    vec3 rgb = (texelFetch(frame, min(origin, limit), 0).rgb
        + texelFetch(frame, min(origin + ivec2(1, 0), limit), 0).rgb
        + texelFetch(frame, min(origin + ivec2(0, 1), limit), 0).rgb
        + texelFetch(frame, min(origin + ivec2(1, 1), limit), 0).rgb) * 0.25;
    vec2 difference = vec2(
        dot(rgb, vec3(-0.1146, -0.3854, 0.5)),
        dot(rgb, vec3(0.5, -0.4542, -0.0458))
    );
    chroma = difference * (224.0 / 255.0) + 128.0 / 255.0;
}";

/// Converts RGB frames into BT.709 limited range NV12 encoder inputs.
pub struct Nv12 {
    luma: glow::Program,
    chroma: glow::Program,
    vertices: glow::VertexArray,
}

struct Plane {
    image: Image,
    framebuffer: glow::Framebuffer,
    width: i32,
    height: i32,
}

/// An encoder input imported as luma and chroma render targets.
pub struct Planes([Plane; 2]);

impl Nv12 {
    pub fn new(gl: &glow::Context) -> Result<Self> {
        unsafe {
            Ok(Self {
                luma: program(gl, LUMA)?,
                chroma: program(gl, CHROMA)?,
                vertices: gl.create_vertex_array().map_err(anyhow::Error::msg)?,
            })
        }
    }

    pub fn import(egl: &Egl, exported: &Exported) -> Result<Planes> {
        let [luma, chroma] = &exported.planes;
        let luma = target(egl, luma)?;
        match target(egl, chroma) {
            Ok(chroma) => Ok(Planes([luma, chroma])),
            Err(error) => {
                release_plane(egl, luma);
                Err(error)
            }
        }
    }

    pub fn draw(&self, gl: &glow::Context, frame: glow::Texture, planes: &Planes) {
        unsafe {
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(frame));
            gl.bind_vertex_array(Some(self.vertices));
            for (plane, program) in planes.0.iter().zip([self.luma, self.chroma]) {
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(plane.framebuffer));
                gl.viewport(0, 0, plane.width, plane.height);
                gl.use_program(Some(program));
                gl.draw_arrays(glow::TRIANGLES, 0, 3);
            }
            gl.bind_vertex_array(None);
            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            gl.finish();
        }
    }

    pub fn release(egl: &Egl, planes: Planes) {
        for plane in planes.0 {
            release_plane(egl, plane);
        }
    }

    pub fn destroy(&self, gl: &glow::Context) {
        unsafe {
            gl.delete_vertex_array(self.vertices);
            gl.delete_program(self.luma);
            gl.delete_program(self.chroma);
        }
    }
}

fn target(egl: &Egl, plane: &vaapi::Plane) -> Result<Plane> {
    let image = egl.import(&Dmabuf {
        fd: plane.fd,
        offset: plane.offset,
        stride: plane.pitch,
        width: plane.width,
        height: plane.height,
        fourcc: plane.fourcc,
        modifier: plane.modifier,
    })?;
    let gl = &egl.gl;
    unsafe {
        let framebuffer = match gl.create_framebuffer() {
            Ok(framebuffer) => framebuffer,
            Err(error) => {
                egl.release(image);
                return Err(anyhow::Error::msg(error));
            }
        };
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(framebuffer));
        gl.framebuffer_texture_2d(
            glow::FRAMEBUFFER,
            glow::COLOR_ATTACHMENT0,
            glow::TEXTURE_2D,
            Some(image.texture),
            0,
        );
        let status = gl.check_framebuffer_status(glow::FRAMEBUFFER);
        gl.bind_framebuffer(glow::FRAMEBUFFER, None);
        let target = Plane {
            image,
            framebuffer,
            width: plane.width as i32,
            height: plane.height as i32,
        };
        if status != glow::FRAMEBUFFER_COMPLETE {
            release_plane(egl, target);
            return Err(anyhow!(
                "the GPU can't draw into its encoder frames ({status:#x})"
            ));
        }
        Ok(target)
    }
}

fn release_plane(egl: &Egl, plane: Plane) {
    unsafe { egl.gl.delete_framebuffer(plane.framebuffer) };
    egl.release(plane.image);
}
