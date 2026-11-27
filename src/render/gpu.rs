//! wgpu renderer: one device, one surface per monitor, two pipelines.

use super::frame::{Frame, Inst, PileVert};
use crate::sprites::{ATLAS_H, ATLAS_W, Sprites};
use anyhow::{Result, anyhow};
use bytemuck::{Pod, Zeroable};
use raw_window_handle::{
    RawDisplayHandle, RawWindowHandle, WaylandDisplayHandle, WaylandWindowHandle,
};
use std::ptr::NonNull;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    screen: [f32; 2],
    litter_size: [f32; 2],
    litter_uv: [f32; 4],
}

pub struct Gpu {
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    format: wgpu::TextureFormat,
    inst_pipeline: wgpu::RenderPipeline,
    pile_pipeline: wgpu::RenderPipeline,
    bgl: wgpu::BindGroupLayout,
    atlas: wgpu::Texture,
    atlas_view: wgpu::TextureView,
    sampler: wgpu::Sampler,
    atlas_generation: u64,
}

pub struct Target {
    pub surface: wgpu::Surface<'static>,
    pub width: u32,
    pub height: u32,
    configured: bool,
    uniform: wgpu::Buffer,
    bind: wgpu::BindGroup,
    inst_buf: Option<(wgpu::Buffer, u64)>,
    pile_buf: Option<(wgpu::Buffer, u64)>,
    /// Last frame was empty (nothing visible) — skip redundant clears.
    pub was_empty: bool,
}

/// # Safety
/// `display` and `surface` must be valid Wayland pointers that outlive the returned surface.
pub unsafe fn create_surface(
    instance: &wgpu::Instance,
    display: *mut std::ffi::c_void,
    surface: *mut std::ffi::c_void,
) -> Result<wgpu::Surface<'static>> {
    let dh = RawDisplayHandle::Wayland(WaylandDisplayHandle::new(
        NonNull::new(display).ok_or(anyhow!("null display"))?,
    ));
    let wh = RawWindowHandle::Wayland(WaylandWindowHandle::new(
        NonNull::new(surface).ok_or(anyhow!("null surface"))?,
    ));
    let s = unsafe {
        instance.create_surface_unsafe(wgpu::SurfaceTargetUnsafe::RawHandle {
            raw_display_handle: Some(dh),
            raw_window_handle: wh,
        })
    }?;
    Ok(s)
}

pub fn new_instance() -> wgpu::Instance {
    let mut desc = wgpu::InstanceDescriptor::new_without_display_handle_from_env();
    if std::env::var("WGPU_BACKEND").is_err() {
        desc.backends = wgpu::Backends::VULKAN | wgpu::Backends::GL;
    }
    wgpu::Instance::new(desc)
}

impl Gpu {
    pub fn new(instance: wgpu::Instance, probe: &wgpu::Surface) -> Result<Gpu> {
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            compatible_surface: Some(probe),
            power_preference: wgpu::PowerPreference::LowPower,
            ..Default::default()
        }))?;
        log::info!(
            "GPU: {} ({:?})",
            adapter.get_info().name,
            adapter.get_info().backend
        );
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
                label: Some("hyprseasons"),
                required_limits:
                    wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits()),
                ..Default::default()
            }))?;
        let caps = probe.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| {
                matches!(
                    f,
                    wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Rgba8Unorm
                )
            })
            .unwrap_or(caps.formats[0]);
        if !caps
            .alpha_modes
            .contains(&wgpu::CompositeAlphaMode::PreMultiplied)
        {
            log::warn!(
                "surface has no premultiplied alpha ({:?}); transparency may not work",
                caps.alpha_modes
            );
        }

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("hyprseasons"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let blend = wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                operation: wgpu::BlendOperation::Add,
            },
        };
        let target = [Some(wgpu::ColorTargetState {
            format,
            blend: Some(blend),
            write_mask: wgpu::ColorWrites::ALL,
        })];
        let inst_attrs = wgpu::vertex_attr_array![
            0 => Float32x2, 1 => Float32x2, 2 => Float32x2, 3 => Float32x4, 4 => Float32, 5 => Float32, 6 => Float32x4
        ];
        let inst_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("sprites"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_inst"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Inst>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &inst_attrs,
                })],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_inst"),
                compilation_options: Default::default(),
                targets: &target,
            }),
            multiview_mask: None,
            cache: None,
        });
        let pile_attrs = wgpu::vertex_attr_array![
            0 => Float32x2, 1 => Float32, 2 => Float32, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4
        ];
        let pile_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("piles"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_pile"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<PileVert>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &pile_attrs,
                })],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_pile"),
                compilation_options: Default::default(),
                targets: &target,
            }),
            multiview_mask: None,
            cache: None,
        });
        let atlas = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("atlas"),
            size: wgpu::Extent3d {
                width: ATLAS_W,
                height: ATLAS_H,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let atlas_view = atlas.create_view(&Default::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        Ok(Gpu {
            adapter,
            device,
            queue,
            format,
            inst_pipeline,
            pile_pipeline,
            bgl,
            atlas,
            atlas_view,
            sampler,
            atlas_generation: 0,
        })
    }

    pub fn target(&self, surface: wgpu::Surface<'static>) -> Target {
        let uniform = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: std::mem::size_of::<Uniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&self.atlas_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        Target {
            surface,
            width: 0,
            height: 0,
            configured: false,
            uniform,
            bind,
            inst_buf: None,
            pile_buf: None,
            was_empty: false,
        }
    }

    pub fn resize(&self, t: &mut Target, w: u32, h: u32) {
        if w == 0 || h == 0 || (t.configured && t.width == w && t.height == h) {
            return;
        }
        t.width = w;
        t.height = h;
        let caps = t.surface.get_capabilities(&self.adapter);
        let alpha = if caps
            .alpha_modes
            .contains(&wgpu::CompositeAlphaMode::PreMultiplied)
        {
            wgpu::CompositeAlphaMode::PreMultiplied
        } else {
            caps.alpha_modes[0]
        };
        let present = if caps.present_modes.contains(&wgpu::PresentMode::Mailbox) {
            wgpu::PresentMode::Mailbox
        } else {
            wgpu::PresentMode::Fifo
        };
        t.surface.configure(
            &self.device,
            &wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format: self.format,
                view_formats: vec![],
                alpha_mode: alpha,
                width: w,
                height: h,
                desired_maximum_frame_latency: 2,
                present_mode: present,
                color_space: wgpu::SurfaceColorSpace::Auto,
            },
        );
        t.configured = true;
    }

    /// Push freshly painted sprites to the GPU.
    pub fn upload_sprites(&mut self, sprites: &mut Sprites) {
        if sprites.generation != self.atlas_generation {
            self.atlas_generation = sprites.generation;
        }
        for up in sprites.uploads.drain(..) {
            self.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &self.atlas,
                    mip_level: 0,
                    origin: wgpu::Origin3d {
                        x: up.x,
                        y: up.y,
                        z: 0,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                &up.data,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(up.w * 4),
                    rows_per_image: Some(up.h),
                },
                wgpu::Extent3d {
                    width: up.w,
                    height: up.h,
                    depth_or_array_layers: 1,
                },
            );
        }
    }

    fn ensure(
        device: &wgpu::Device,
        slot: &mut Option<(wgpu::Buffer, u64)>,
        bytes: u64,
        usage: wgpu::BufferUsages,
    ) {
        if slot.as_ref().is_none_or(|(_, cap)| *cap < bytes) {
            let cap = bytes.next_power_of_two().max(4096);
            let buf = device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: cap,
                usage: usage | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            *slot = Some((buf, cap));
        }
    }

    /// Draw one frame. Returns false if the surface needs reconfiguring.
    pub fn render(&self, t: &mut Target, frame: &Frame) -> bool {
        if !t.configured {
            return false;
        }
        let empty = frame.back.is_empty() && frame.front.is_empty() && frame.piles.is_empty();
        if empty && t.was_empty {
            return true; // still transparent from last time, no need to redraw
        }
        t.was_empty = empty;
        let tex = match t.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(x)
            | wgpu::CurrentSurfaceTexture::Suboptimal(x) => x,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                t.configured = false;
                return false;
            }
            _ => return true,
        };
        let litter = frame.litter.map(|r| r.uv).unwrap_or([0.0; 4]);
        let u = Uniforms {
            screen: [t.width as f32, t.height as f32],
            litter_size: [
                frame.litter.map_or(1.0, |r| r.w),
                frame.litter.map_or(1.0, |r| r.h),
            ],
            litter_uv: litter,
        };
        self.queue
            .write_buffer(&t.uniform, 0, bytemuck::bytes_of(&u));
        let n_back = frame.back.len();
        let n_front = frame.front.len();
        if n_back + n_front > 0 {
            let mut all = Vec::with_capacity(n_back + n_front);
            all.extend_from_slice(&frame.back);
            all.extend_from_slice(&frame.front);
            let bytes = bytemuck::cast_slice::<Inst, u8>(&all);
            Self::ensure(
                &self.device,
                &mut t.inst_buf,
                bytes.len() as u64,
                wgpu::BufferUsages::VERTEX,
            );
            self.queue
                .write_buffer(&t.inst_buf.as_ref().unwrap().0, 0, bytes);
        }
        if !frame.piles.is_empty() {
            let bytes = bytemuck::cast_slice::<PileVert, u8>(&frame.piles);
            Self::ensure(
                &self.device,
                &mut t.pile_buf,
                bytes.len() as u64,
                wgpu::BufferUsages::VERTEX,
            );
            self.queue
                .write_buffer(&t.pile_buf.as_ref().unwrap().0, 0, bytes);
        }
        let view = tex.texture.create_view(&Default::default());
        let mut enc = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_bind_group(0, &t.bind, &[]);
            let stride = std::mem::size_of::<Inst>() as u64;
            if n_back > 0 {
                pass.set_pipeline(&self.inst_pipeline);
                pass.set_vertex_buffer(
                    0,
                    t.inst_buf
                        .as_ref()
                        .unwrap()
                        .0
                        .slice(..n_back as u64 * stride),
                );
                pass.draw(0..6, 0..n_back as u32);
            }
            if !frame.piles.is_empty() {
                pass.set_pipeline(&self.pile_pipeline);
                let bytes = (frame.piles.len() * std::mem::size_of::<PileVert>()) as u64;
                pass.set_vertex_buffer(0, t.pile_buf.as_ref().unwrap().0.slice(..bytes));
                pass.draw(0..frame.piles.len() as u32, 0..1);
            }
            if n_front > 0 {
                pass.set_pipeline(&self.inst_pipeline);
                let start = n_back as u64 * stride;
                pass.set_vertex_buffer(
                    0,
                    t.inst_buf
                        .as_ref()
                        .unwrap()
                        .0
                        .slice(start..start + n_front as u64 * stride),
                );
                pass.draw(0..6, 0..n_front as u32);
            }
        }
        self.queue.submit(Some(enc.finish()));
        self.queue.present(tex);
        true
    }
}
