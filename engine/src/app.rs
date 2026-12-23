use std::{f32::consts::PI, sync::Arc};

use pollster::FutureExt;
use winit::{
    application::ApplicationHandler, event::WindowEvent, event_loop::EventLoop, keyboard::KeyCode,
    window::WindowAttributes,
};

use crate::{Entity, Float, Vertex, World, engine::input::InputController, render::Renderer};

pub struct App {
    renderer: Box<Renderer>,
    world: World,
    input: InputController,
    started: bool,
}

impl App {
    const CAMERA_SPEED: f32 = 1.0;
    const CAMERA_ANGULAR_SPEED: f32 = 10.0 / 180.0 * PI;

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

    fn update(&mut self, dt: Float) {
        if let Some(c) = self.renderer.camera_mut() {
            let mut v_fwd = 0.0;
            let mut v_right = 0.0;
            let mut v_up = 0.0;
            let mut w_left = 0.0;

            if self.input.is_pressed(&KeyCode::KeyW) && !self.input.is_pressed(&KeyCode::KeyS) {
                v_fwd += Self::CAMERA_SPEED;
            }

            if !self.input.is_pressed(&KeyCode::KeyW) && self.input.is_pressed(&KeyCode::KeyS) {
                v_fwd += -Self::CAMERA_SPEED;
            }

            if !self.input.is_pressed(&KeyCode::KeyA) && self.input.is_pressed(&KeyCode::KeyD) {
                v_right += Self::CAMERA_SPEED;
            }

            if self.input.is_pressed(&KeyCode::KeyA) && !self.input.is_pressed(&KeyCode::KeyD) {
                v_right += -Self::CAMERA_SPEED;
            }

            if !self.input.is_pressed(&KeyCode::ShiftLeft) && self.input.is_pressed(&KeyCode::Space)
            {
                v_up += Self::CAMERA_SPEED;
            }

            if self.input.is_pressed(&KeyCode::ShiftLeft) && !self.input.is_pressed(&KeyCode::Space)
            {
                v_up += -Self::CAMERA_SPEED;
            }

            if self.input.is_pressed(&KeyCode::KeyQ) && !self.input.is_pressed(&KeyCode::KeyE) {
                w_left += Self::CAMERA_ANGULAR_SPEED;
            }
            if !self.input.is_pressed(&KeyCode::KeyQ) && self.input.is_pressed(&KeyCode::KeyE) {
                w_left += -Self::CAMERA_ANGULAR_SPEED;
            }

            c.forward(dt * v_fwd);
            c.right(dt * v_right);
            c.up(dt * v_up);
            c.look_left(dt * w_left);
        }
    }
}

impl Default for App {
    fn default() -> Self {
        Self {
            renderer: Box::new(Renderer::new().block_on().unwrap()),
            world: World::new(),
            started: false,
            input: InputController::new(),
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
        _window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        match event {
            WindowEvent::KeyboardInput {
                device_id: _,
                event,
                is_synthetic: _,
            } => {
                self.input.handle_key_event(event);
            }
            WindowEvent::Resized(s) => {
                self.renderer.handle_resize(s.width, s.height);
            }
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                self.update(1.0 / 240.0);
                self.renderer.render(&self.world).unwrap();
                self.renderer.request_redraw();
            }
            _ => {}
        }
    }
}
