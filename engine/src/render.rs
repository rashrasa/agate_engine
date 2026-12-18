// TODO: give wgpu structs debug labels

pub mod vec_buf;

use std::sync::Arc;

use bytemuck::{Pod, Zeroable};
use wgpu::{
    Adapter, BlendState, BufferUsages, ColorWrites, CommandEncoderDescriptor,
    CurrentSurfaceTexture, Device, DeviceDescriptor, ExperimentalFeatures, Features, Instance,
    InstanceDescriptor, Limits, MemoryHints, PowerPreference, PresentMode, Queue, RenderPipeline,
    RequestAdapterOptions, ShaderModuleDescriptor, Surface, SurfaceConfiguration, TextureUsages,
    TextureViewDescriptor, Trace, VertexAttribute, VertexBufferLayout, VertexFormat,
    VertexStepMode,
};
use winit::window::Window;

use crate::{Float, Index, VecBuf};

pub struct Renderer {
    instance: Instance,
    device: Device,
    queue: Queue,
    adapter: Adapter,

    target: Option<RenderTarget>,

    vertex: VecBuf<Vertex>,
    index: VecBuf<Index>,
}

impl Renderer {
    pub async fn new() -> anyhow::Result<Self> {
        let instance = Instance::new(InstanceDescriptor::new_without_display_handle());
        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                power_preference: PowerPreference::HighPerformance,
                force_fallback_adapter: false,
                compatible_surface: None,
            })
            .await?;

        let (device, queue) = adapter
            .request_device(&DeviceDescriptor {
                label: Some("Device"),
                required_features: Features::default(),
                required_limits: Limits::defaults(),
                experimental_features: ExperimentalFeatures::disabled(),
                memory_hints: MemoryHints::Performance,
                trace: Trace::Off,
            })
            .await?;

        let vertex = VecBuf::with_capacity(&device, &queue, 1024, BufferUsages::VERTEX);
        let index = VecBuf::with_capacity(&device, &queue, 1024, BufferUsages::INDEX);

        let vertex_layout = VertexBufferLayout {
            array_stride: size_of::<Vertex>() as u64,
            step_mode: VertexStepMode::Vertex,
            attributes: &[
                VertexAttribute {
                    format: VertexFormat::Float32x3,
                    offset: 0,
                    shader_location: 0,
                },
                VertexAttribute {
                    format: VertexFormat::Float32x3,
                    offset: size_of::<[f32; 3]>() as u64,
                    shader_location: 1,
                },
            ],
        };

        Ok(Self {
            instance,
            device,
            queue,
            vertex,
            index,
            adapter,
            target: None,
        })
    }

    /// Sets the render target to [`window`].
    ///
    /// Re-creates the render pipeline and other wgpu data.
    pub fn set_window(&mut self, window: Arc<Window>) -> anyhow::Result<()> {
        let device = &self.device;

        let surface: Surface<'static> = self.instance.create_surface(Arc::clone(&window))?;
        let caps = surface.get_capabilities(&self.adapter);
        let size = window.inner_size();

        let config = SurfaceConfiguration {
            usage: TextureUsages::RENDER_ATTACHMENT,
            format: caps
                .formats
                .iter()
                .find(|f| f.is_srgb())
                .copied()
                .unwrap_or(caps.formats[0]),
            width: size.width,
            height: size.height,
            present_mode: PresentMode::Immediate,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };

        surface.configure(device, &config);

        let shader = device.create_shader_module(ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(include_str!("assets/main.wgsl").into()),
        });

        let render_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Render Pipeline Layout"),
                bind_group_layouts: &[],
                immediate_size: 0,
            });

        let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&render_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(BlendState::REPLACE),
                    write_mask: ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview_mask: None,
            cache: None,
        });

        let target = RenderTarget {
            window,
            surface,
            config,
            render_pipeline,
            is_surface_configured: true,
        };
        self.target = Some(target);

        Ok(())
    }

    pub fn handle_resize(&mut self, width: u32, height: u32) {
        if let Some(target) = &mut self.target
            && width > 0
            && height > 0
        {
            target.config.width = width;
            target.config.height = height;
            target.surface.configure(&self.device, &target.config);
        }
    }

    /// Renders to the current render target once. Does not
    /// request another redraw.
    pub fn render(&self) -> anyhow::Result<()> {
        if let Some(t) = &self.target {
            if !t.is_surface_configured {
                return Ok(());
            }

            let output = match t.surface.get_current_texture() {
                CurrentSurfaceTexture::Success(text) => text,
                CurrentSurfaceTexture::Suboptimal(text) => text,
                CurrentSurfaceTexture::Timeout
                | CurrentSurfaceTexture::Occluded
                | CurrentSurfaceTexture::Validation => {
                    return Ok(());
                }
                CurrentSurfaceTexture::Outdated => {
                    t.surface.configure(&self.device, &t.config);
                    return Ok(());
                }
                CurrentSurfaceTexture::Lost => {
                    anyhow::bail!("Lost connection to device");
                }
            };

            let view = output
                .texture
                .create_view(&TextureViewDescriptor::default());
            let mut encoder = self
                .device
                .create_command_encoder(&CommandEncoderDescriptor { label: None });

            {
                let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: None,
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        resolve_target: None,
                        depth_slice: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color {
                                r: 0.1,
                                g: 0.1,
                                b: 0.1,
                                a: 1.0,
                            }),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });

                render_pass.set_pipeline(&t.render_pipeline);
                render_pass.draw(0..3, 0..1);
            }

            self.queue.submit(std::iter::once(encoder.finish()));

            output.present();
        }

        Ok(())
    }

    pub fn request_redraw(&self) {
        if let Some(t) = &self.target {
            t.window.request_redraw();
        }
    }
}

#[repr(C)]
#[derive(Pod, Zeroable, Clone, Copy)]
pub struct Vertex {
    pub position: [Float; 3],
    pub color: [Float; 3],
    pub _padding: [Float; 2],
}

struct RenderTarget {
    window: Arc<Window>,
    surface: Surface<'static>,
    config: SurfaceConfiguration,
    render_pipeline: RenderPipeline,

    is_surface_configured: bool,
}
