use std::{f32::consts::PI, sync::Arc};

use log::trace;
use pollster::FutureExt;
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::EventLoop,
    keyboard::{KeyCode, PhysicalKey},
    window::WindowAttributes,
};

use crate::{Entity, Vertex, World, render::Renderer};

pub struct App {
    renderer: Box<Renderer>,
    world: World,
    started: bool,
}

impl App {
    pub fn new() -> Self {
        Self::default()
    }

    // App is where renderer and world communicate. App should
    // ensure that all changes are valid, such as validating that a mesh
    // id on an entity is actually valid in the renderer before adding it
    // to the world.

    pub fn add_mesh(&mut self, vertices: &[Vertex], indices: &[u32]) -> anyhow::Result<usize> {
        self.renderer.add_mesh(vertices, indices)
    }

    pub fn add_entity(&mut self, entity: Entity) -> anyhow::Result<usize> {
        if !self.renderer.mesh_exists(entity.mesh()) {
            anyhow::bail!("Mesh id {} is not valid", entity.mesh())
        }

        self.renderer.add_instance(entity.model().into());

        self.world.add_entity(entity)
    }

    pub fn run(&mut self) -> anyhow::Result<()> {
        let el = EventLoop::builder().build().unwrap();
        el.run_app(self)?;
        Ok(())
    }
}

impl Default for App {
    fn default() -> Self {
        Self {
            renderer: Box::new(Renderer::new().block_on().unwrap()),
            world: World::new(),
            started: false,
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        if !self.started {
            let attrs = WindowAttributes::default()
                .with_active(true)
                .with_title("agate_engine")
                .with_visible(true);
            let window = Arc::new(event_loop.create_window(attrs).unwrap());

            self.renderer.set_window(window).unwrap();
            self.started = true;
        }
    }
    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        match event {
            WindowEvent::KeyboardInput {
                device_id,
                event,
                is_synthetic,
            } => {
                if let PhysicalKey::Code(k) = event.physical_key {
                    match k {
                        KeyCode::KeyW => {
                            if let Some(c) = self.renderer.camera_mut() {
                                c.forward(1.0);
                            }
                        }
                        KeyCode::KeyS => {
                            if let Some(c) = self.renderer.camera_mut() {
                                c.forward(-1.0);
                            }
                        }
                        KeyCode::KeyD => {
                            if let Some(c) = self.renderer.camera_mut() {
                                c.right(1.0);
                            }
                        }
                        KeyCode::KeyA => {
                            if let Some(c) = self.renderer.camera_mut() {
                                c.right(-1.0);
                            }
                        }
                        KeyCode::Space => {
                            if let Some(c) = self.renderer.camera_mut() {
                                c.up(1.0);
                            }
                        }
                        KeyCode::ShiftLeft => {
                            if let Some(c) = self.renderer.camera_mut() {
                                c.up(-1.0);
                            }
                        }
                        KeyCode::KeyQ => {
                            if let Some(c) = self.renderer.camera_mut() {
                                c.look_left(10.0 * PI / 180.0);
                            }
                        }
                        KeyCode::KeyE => {
                            if let Some(c) = self.renderer.camera_mut() {
                                c.look_left(-10.0 * PI / 180.0);
                            }
                        }
                        _ => {}
                    }
                }
            }
            WindowEvent::Resized(s) => {
                self.renderer.handle_resize(s.width, s.height);
            }
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                self.renderer.render(&self.world).unwrap();
                self.renderer.request_redraw();
            }
            _ => {}
        }
    }
}
