use anyhow::{Result, anyhow};
use glow::HasContext;

const VERTEX: &str = "#version 450 core
void main() {
    vec2 corner = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);
    gl_Position = vec4(corner * 2.0 - 1.0, 0.0, 1.0);
}";

const FRAGMENT: &str = "#version 450 core
layout(binding = 0) uniform sampler2D frame;
out vec4 color;
void main() {
    color = vec4(texelFetch(frame, ivec2(gl_FragCoord.xy), 0).rgb, 1.0);
}";

pub struct Blit {
    pub target: glow::Texture,
    pub width: i32,
    pub height: i32,
    pub levels: i32,
    program: glow::Program,
    framebuffer: glow::Framebuffer,
    vertices: glow::VertexArray,
}

impl Blit {
    pub fn new(gl: &glow::Context, width: u32, height: u32) -> Result<Self> {
        let (width, height) = (width as i32, height as i32);
        unsafe {
            let program = program(gl, FRAGMENT)?;
            let target = gl.create_texture().map_err(anyhow::Error::msg)?;
            gl.bind_texture(glow::TEXTURE_2D, Some(target));
            let levels = width.max(height).ilog2() as i32 + 1;
            gl.tex_storage_2d(glow::TEXTURE_2D, levels, glow::RGBA8, width, height);
            gl.bind_texture(glow::TEXTURE_2D, None);
            let framebuffer = gl.create_framebuffer().map_err(anyhow::Error::msg)?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(framebuffer));
            gl.framebuffer_texture_2d(
                glow::FRAMEBUFFER,
                glow::COLOR_ATTACHMENT0,
                glow::TEXTURE_2D,
                Some(target),
                0,
            );
            let status = gl.check_framebuffer_status(glow::FRAMEBUFFER);
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            if status != glow::FRAMEBUFFER_COMPLETE {
                return Err(anyhow!(
                    "the capture framebuffer is incomplete ({status:#x})"
                ));
            }
            let vertices = gl.create_vertex_array().map_err(anyhow::Error::msg)?;
            Ok(Self {
                target,
                program,
                framebuffer,
                vertices,
                width,
                height,
                levels,
            })
        }
    }

    pub fn draw(&self, gl: &glow::Context, frame: glow::Texture) {
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.framebuffer));
            gl.viewport(0, 0, self.width, self.height);
            gl.use_program(Some(self.program));
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(frame));
            gl.bind_vertex_array(Some(self.vertices));
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            gl.bind_vertex_array(None);
            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
        }
    }

    pub fn destroy(self, gl: &glow::Context) {
        unsafe {
            gl.delete_vertex_array(self.vertices);
            gl.delete_framebuffer(self.framebuffer);
            gl.delete_texture(self.target);
            gl.delete_program(self.program);
        }
    }
}

/// Links a fragment shader with a vertex shader that covers the whole target.
pub unsafe fn program(gl: &glow::Context, fragment: &str) -> Result<glow::Program> {
    unsafe {
        let program = gl.create_program().map_err(anyhow::Error::msg)?;
        let shaders = [
            (glow::VERTEX_SHADER, VERTEX),
            (glow::FRAGMENT_SHADER, fragment),
        ]
        .map(|(kind, source)| {
            let shader = gl.create_shader(kind).expect("OpenGL can create shaders");
            gl.shader_source(shader, source);
            gl.compile_shader(shader);
            gl.attach_shader(program, shader);
            shader
        });
        gl.link_program(program);
        for shader in shaders {
            gl.detach_shader(program, shader);
            gl.delete_shader(shader);
        }
        if !gl.get_program_link_status(program) {
            let log = gl.get_program_info_log(program);
            gl.delete_program(program);
            return Err(anyhow!("the capture shader didn't link: {log}"));
        }
        Ok(program)
    }
}
