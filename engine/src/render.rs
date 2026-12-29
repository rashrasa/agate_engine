// TODO: give wgpu structs debug labels

use std::{num::NonZero, sync::Arc};

use wgpu::{
    Adapter, AddressMode, BindGroup, BindGroupDescriptor, BindGroupEntry,
    BindGroupLayoutDescriptor, BindGroupLayoutEntry, BindingType, BlendState, Buffer, BufferUsages,
    ColorWrites, CommandEncoderDescriptor, CompareFunction, CurrentSurfaceTexture, DepthBiasState,
    DepthStencilState, Device, DeviceDescriptor, ExperimentalFeatures, Extent3d, Features,
    FilterMode, Instance, InstanceDescriptor, Limits, MemoryHints, MipmapFilterMode, Operations,
    PowerPreference, PresentMode, Queue, RenderPassDepthStencilAttachment, RenderPipeline,
    RequestAdapterOptions, Sampler, SamplerDescriptor, ShaderModuleDescriptor, ShaderStages,
    StencilState, Surface, SurfaceConfiguration, Texture, TextureDescriptor, TextureDimension,
    TextureFormat, TextureUsages, TextureView, TextureViewDescriptor, Trace, VertexAttribute,
    VertexBufferLayout, VertexFormat, VertexStepMode, util::DeviceExt,
};
use winit::window::Window;

use crate::{
    Vector3,
    app::Globals,
    engine::{camera::Camera, resources::Resources, world::World},
    entities::default::{DefaultInstance, DefaultVertex},
};

pub struct Renderer {
    instance: Instance,
    device: Device,
    queue: Queue,
    adapter: Adapter,

    resources: Resources,

    target: Option<RenderTarget>,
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

        let resources = Resources::new(&device, &queue);

        Ok(Self {
            instance,
            device,
            queue,
            adapter,
            resources,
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

        let camera = Camera::new(Vector3::new(-8.5, 2., 1.), 0.1, 1000.0, 16.0 / 9.0, 89.0);

        let camera_bg_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: None,
            entries: &[BindGroupLayoutEntry {
                binding: 0,
                visibility: ShaderStages::VERTEX,
                ty: BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let camera_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(&camera.generate_view_proj()),
            usage: BufferUsages::COPY_DST | BufferUsages::UNIFORM,
        });

        let camera_bg = device.create_bind_group(&BindGroupDescriptor {
            label: Some("Camera Bind Group"),
            layout: &camera_bg_layout,
            entries: &[BindGroupEntry {
                binding: 0,
                resource: camera_buf.as_entire_binding(),
            }],
        });

        let globals = Globals { max_speed: 1.0 };

        let globals_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(&[globals]),
            usage: BufferUsages::COPY_DST | BufferUsages::UNIFORM,
        });

        let globals_bg_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: None,
            entries: &[BindGroupLayoutEntry {
                binding: 0,
                visibility: ShaderStages::VERTEX,
                ty: BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let globals_bg = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &globals_bg_layout,
            entries: &[BindGroupEntry {
                binding: 0,
                resource: globals_buf.as_entire_binding(),
            }],
        });

        let render_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Render Pipeline Layout"),
                bind_group_layouts: &[Some(&camera_bg_layout), Some(&globals_bg_layout)],
                immediate_size: 0,
            });

        let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&render_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[
                    VertexBufferLayout {
                        array_stride: size_of::<DefaultVertex>() as u64,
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
                    },
                    VertexBufferLayout {
                        array_stride: size_of::<DefaultInstance>() as u64,
                        step_mode: VertexStepMode::Instance,
                        attributes: &[
                            VertexAttribute {
                                format: VertexFormat::Float32x4,
                                offset: 0,
                                shader_location: 2,
                            },
                            VertexAttribute {
                                format: VertexFormat::Float32x4,
                                offset: size_of::<[f32; 4]>() as u64,
                                shader_location: 3,
                            },
                            VertexAttribute {
                                format: VertexFormat::Float32x4,
                                offset: 2 * size_of::<[f32; 4]>() as u64,
                                shader_location: 4,
                            },
                            VertexAttribute {
                                format: VertexFormat::Float32x4,
                                offset: 3 * size_of::<[f32; 4]>() as u64,
                                shader_location: 5,
                            },
                            VertexAttribute {
                                format: VertexFormat::Float32x4,
                                offset: 4 * size_of::<[f32; 4]>() as u64,
                                shader_location: 6,
                            },
                        ],
                    },
                ],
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
            depth_stencil: Some(DepthStencilState {
                format: TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(CompareFunction::Less),
                stencil: StencilState::default(),
                bias: DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview_mask: None,
            cache: None,
        });

        let depth = Self::create_depth_texture(device, &config);

        let target = RenderTarget {
            window,
            surface,
            config,
            render_pipeline,

            camera,
            camera_bg,
            camera_buf,

            depth,
            globals,
            globals_buf,
            globals_bg,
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
            target.depth = Self::create_depth_texture(&self.device, &target.config);
        }
    }

    pub fn create_depth_texture(
        device: &Device,
        config: &SurfaceConfiguration,
    ) -> (Texture, TextureView, Sampler) {
        let texture = device.create_texture(&TextureDescriptor {
            label: None,
            size: Extent3d {
                width: config.width.max(1),
                height: config.height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Depth32Float,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });

        let view = texture.create_view(&TextureViewDescriptor::default());
        let sampler = device.create_sampler(&SamplerDescriptor {
            address_mode_u: AddressMode::ClampToEdge,
            address_mode_v: AddressMode::ClampToEdge,
            address_mode_w: AddressMode::ClampToEdge,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: MipmapFilterMode::Nearest,
            compare: Some(CompareFunction::Less),
            lod_min_clamp: 0.0,
            lod_max_clamp: 100.0,
            ..Default::default()
        });

        (texture, view, sampler)
    }

    /// Renders to the current render target once. Does not
    /// request another redraw.
    pub fn render(&self, world: &World) -> anyhow::Result<()> {
        if let Some(t) = &self.target {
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

            self.queue.write_buffer(
                &t.camera_buf,
                0,
                bytemuck::cast_slice(&t.camera.generate_view_proj()),
            );

            self.queue
                .write_buffer(&t.globals_buf, 0, bytemuck::cast_slice(&[t.globals]));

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
                    depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                        view: &t.depth.1,
                        depth_ops: Some(Operations {
                            load: wgpu::LoadOp::Clear(1.0),
                            store: wgpu::StoreOp::Store,
                        }),
                        stencil_ops: None,
                    }),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });

                render_pass.set_pipeline(&t.render_pipeline);
                for (mesh_id, entities) in world.entities_meshes() {
                    let n_entities = entities.len();

                    if n_entities == 0 {
                        continue;
                    }

                    let mut view = self
                        .queue
                        .write_buffer_with(
                            self.resources.instance_buffer(mesh_id),
                            0,
                            NonZero::new((n_entities * size_of::<DefaultInstance>()) as u64)
                                .unwrap(),
                        )
                        .unwrap();

                    for (i, e) in entities.iter().enumerate() {
                        let instance: DefaultInstance = e.instance();
                        view.slice(
                            (i * size_of::<DefaultInstance>())
                                ..((i + 1) * size_of::<DefaultInstance>()),
                        )
                        .copy_from_slice(bytemuck::cast_slice(instance.data.as_slice()));
                    }
                }

                for mesh in self.resources.mesh_ids() {
                    render_pass.set_vertex_buffer(0, self.resources.vertex_slice(mesh, ..));
                    render_pass.set_vertex_buffer(1, self.resources.instance_slice(mesh, ..));
                    render_pass.set_index_buffer(
                        self.resources.index_slice(mesh, ..),
                        wgpu::IndexFormat::Uint32,
                    );

                    render_pass.set_bind_group(0, &t.camera_bg, &[]);
                    render_pass.set_bind_group(1, &t.globals_bg, &[]);
                    render_pass.draw_indexed(
                        0..self.resources.num_indices(mesh) as u32,
                        0,
                        0..self.resources.num_instances(mesh) as u32,
                    );
                }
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

    pub fn add_mesh(
        &mut self,
        vertices: &[DefaultVertex],
        indices: &[u32],
    ) -> anyhow::Result<usize> {
        self.resources.add_mesh(vertices, indices)
    }

    pub fn add_instance(&mut self, mesh: usize, instance: DefaultInstance) -> u64 {
        self.resources.add_instance(mesh, instance)
    }

    pub fn mesh_exists(&mut self, mesh: usize) -> bool {
        self.resources.mesh_exists(mesh)
    }

    pub fn camera_mut(&mut self) -> Option<&mut Camera> {
        self.target.as_mut().map(|t| &mut t.camera)
    }

    pub fn globals_mut(&mut self) -> Option<&mut Globals> {
        self.target.as_mut().map(|t| &mut t.globals)
    }
}

struct RenderTarget {
    window: Arc<Window>,
    surface: Surface<'static>,
    config: SurfaceConfiguration,
    render_pipeline: RenderPipeline,

    camera: Camera,
    camera_buf: Buffer,
    camera_bg: BindGroup,

    depth: (Texture, TextureView, Sampler),

    pub globals: Globals,
    globals_buf: Buffer,
    globals_bg: BindGroup,
}

static_assertions::const_assert!(size_of::<DefaultInstance>() > 0);
