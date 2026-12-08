use std::{ffi::c_void, os::fd::RawFd, path::Path};

use anyhow::{Context, Result, bail};
use glow::HasContext;
use khronos_egl as egl;

use super::gbm::Gbm;

type Instance = egl::DynamicInstance<egl::EGL1_5>;
type QueryModifiers = unsafe extern "system" fn(
    egl::EGLDisplay,
    i32,
    i32,
    *mut u64,
    *mut egl::Boolean,
    *mut i32,
) -> egl::Boolean;
type ImageTarget = unsafe extern "system" fn(u32, *mut c_void);

const PLATFORM_GBM: egl::Enum = 0x31d7;
const LINUX_DMA_BUF: egl::Enum = 0x3270;
const LINUX_DRM_FOURCC: egl::Attrib = 0x3271;
const PLANE0_FD: egl::Attrib = 0x3272;
const PLANE0_OFFSET: egl::Attrib = 0x3273;
const PLANE0_PITCH: egl::Attrib = 0x3274;
const PLANE0_MODIFIER_LO: egl::Attrib = 0x3443;
const PLANE0_MODIFIER_HI: egl::Attrib = 0x3444;
const EXTENSIONS: [&str; 2] = [
    "EGL_EXT_image_dma_buf_import_modifiers",
    "EGL_KHR_surfaceless_context",
];

pub struct Dmabuf {
    pub fd: RawFd,
    pub offset: u32,
    pub stride: u32,
    pub width: u32,
    pub height: u32,
    pub fourcc: u32,
    pub modifier: u64,
}

pub struct Image {
    image: egl::Image,
    pub texture: glow::Texture,
}

pub struct Egl {
    pub gl: glow::Context,
    instance: Instance,
    display: egl::Display,
    context: egl::Context,
    query_modifiers: QueryModifiers,
    image_target: ImageTarget,
    pub gbm: Gbm,
}

impl Egl {
    pub fn open(node: &Path) -> Result<Self> {
        let gbm = Gbm::open(node)?;
        let instance = unsafe { Instance::load_required() }.context("couldn't load EGL")?;
        let display = unsafe {
            instance.get_platform_display(PLATFORM_GBM, gbm.device, &[egl::ATTRIB_NONE])
        }?;
        instance.initialize(display)?;
        let extensions = instance
            .query_string(Some(display), egl::EXTENSIONS)?
            .to_string_lossy();
        if let Some(missing) = EXTENSIONS.iter().find(|extension| {
            !extensions
                .split(' ')
                .any(|available| available == **extension)
        }) {
            bail!("the GPU driver doesn't support {missing}");
        }
        instance.bind_api(egl::OPENGL_API)?;
        let config = instance
            .choose_first_config(
                display,
                &[
                    egl::SURFACE_TYPE,
                    0,
                    egl::RENDERABLE_TYPE,
                    egl::OPENGL_BIT,
                    egl::NONE,
                ],
            )?
            .context("the GPU driver has no OpenGL configuration")?;
        let context = instance.create_context(
            display,
            config,
            None,
            &[
                egl::CONTEXT_MAJOR_VERSION,
                4,
                egl::CONTEXT_MINOR_VERSION,
                5,
                egl::CONTEXT_OPENGL_PROFILE_MASK,
                egl::CONTEXT_OPENGL_CORE_PROFILE_BIT,
                egl::NONE,
            ],
        )?;
        instance.make_current(display, None, None, Some(context))?;
        let gl = unsafe {
            glow::Context::from_loader_function(|name| {
                instance
                    .get_proc_address(name)
                    .map_or(std::ptr::null(), |function| function as *const c_void)
            })
        };
        let query_modifiers = unsafe {
            std::mem::transmute::<extern "system" fn(), QueryModifiers>(function(
                &instance,
                "eglQueryDmaBufModifiersEXT",
            )?)
        };
        let image_target = unsafe {
            std::mem::transmute::<extern "system" fn(), ImageTarget>(function(
                &instance,
                "glEGLImageTargetTexture2DOES",
            )?)
        };
        Ok(Self {
            gl,
            instance,
            display,
            context,
            query_modifiers,
            image_target,
            gbm,
        })
    }

    pub fn modifiers(&self, fourcc: u32) -> Vec<u64> {
        let query = |modifiers: *mut u64,
                     external: *mut egl::Boolean,
                     capacity: i32,
                     count: &mut i32| unsafe {
            (self.query_modifiers)(
                self.display.as_ptr(),
                fourcc as i32,
                capacity,
                modifiers,
                external,
                count,
            ) == egl::TRUE
        };
        let mut count = 0;
        if !query(std::ptr::null_mut(), std::ptr::null_mut(), 0, &mut count) || count == 0 {
            return Vec::new();
        }
        let mut modifiers = vec![0u64; count as usize];
        let mut external = vec![egl::FALSE; count as usize];
        if !query(
            modifiers.as_mut_ptr(),
            external.as_mut_ptr(),
            count,
            &mut count,
        ) {
            return Vec::new();
        }
        modifiers
            .into_iter()
            .zip(external)
            .filter(|(_, external)| *external == egl::FALSE)
            .map(|(modifier, _)| modifier)
            .collect()
    }

    pub fn import(&self, buffer: &Dmabuf) -> Result<Image> {
        let attributes = [
            egl::WIDTH as egl::Attrib,
            buffer.width as egl::Attrib,
            egl::HEIGHT as egl::Attrib,
            buffer.height as egl::Attrib,
            LINUX_DRM_FOURCC,
            buffer.fourcc as egl::Attrib,
            PLANE0_FD,
            buffer.fd as egl::Attrib,
            PLANE0_OFFSET,
            buffer.offset as egl::Attrib,
            PLANE0_PITCH,
            buffer.stride as egl::Attrib,
            PLANE0_MODIFIER_LO,
            (buffer.modifier & 0xffff_ffff) as egl::Attrib,
            PLANE0_MODIFIER_HI,
            (buffer.modifier >> 32) as egl::Attrib,
            egl::ATTRIB_NONE,
        ];
        let image = self.instance.create_image(
            self.display,
            unsafe { egl::Context::from_ptr(egl::NO_CONTEXT) },
            LINUX_DMA_BUF,
            unsafe { egl::ClientBuffer::from_ptr(std::ptr::null_mut()) },
            &attributes,
        )?;
        let texture = unsafe { self.gl.create_texture() }.map_err(anyhow::Error::msg)?;
        unsafe {
            self.gl.bind_texture(glow::TEXTURE_2D, Some(texture));
            (self.image_target)(glow::TEXTURE_2D, image.as_ptr());
            self.gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_MIN_FILTER,
                glow::NEAREST as i32,
            );
            self.gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_MAG_FILTER,
                glow::NEAREST as i32,
            );
            self.gl.bind_texture(glow::TEXTURE_2D, None);
        }
        Ok(Image { image, texture })
    }

    pub fn release(&self, image: Image) {
        unsafe { self.gl.delete_texture(image.texture) };
        self.instance
            .destroy_image(self.display, image.image)
            .expect("EGL image was created by this display");
    }
}

impl Drop for Egl {
    fn drop(&mut self) {
        let _ = self.instance.make_current(self.display, None, None, None);
        let _ = self.instance.destroy_context(self.display, self.context);
        let _ = self.instance.terminate(self.display);
    }
}

fn function(instance: &Instance, name: &str) -> Result<extern "system" fn()> {
    instance
        .get_proc_address(name)
        .with_context(|| format!("the GPU driver doesn't provide {name}"))
}
