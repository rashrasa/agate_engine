use std::{f32::consts::PI, sync::Arc, time::Instant};

use bytemuck::{Pod, Zeroable};
use pollster::FutureExt;
use rayon::iter::ParallelIterator;
use winit::{
    application::ApplicationHandler, event::WindowEvent, event_loop::EventLoop, keyboard::KeyCode,
    window::WindowAttributes,
};

use crate::{
    DefaultEntity, DefaultVertex, Float, World, engine::input::InputController, render::Renderer,
};

pub struct App {
    renderer: Box<Renderer>,
    world: World,
    input: InputController,
    started: bool,
    num_frames: u64,
    num_prints: u64,
    start: Instant,
    last: Instant,
}

#[repr(C)]
#[derive(Debug, Pod, Zeroable, Clone, Copy)]
pub struct Globals {
    pub max_speed: Float,
}

impl App {
    const CAMERA_SPEED: f32 = 20.0;
    const CAMERA_ANGULAR_SPEED: f32 = 2.0 * PI;

    pub fn new() -> Self {
        Self::default()
    }

    // App is where renderer and world communicate. App should
    // ensure that all changes are valid, such as validating that a mesh
    // id on an entity is actually valid in the renderer before adding it
    // to the world.

    pub fn add_mesh(
        &mut self,
        vertices: &[DefaultVertex],
        indices: &[u32],
    ) -> anyhow::Result<usize> {
        self.renderer.add_mesh(vertices, indices)
    }

    pub fn add_entity(&mut self, mut entity: DefaultEntity) -> anyhow::Result<usize> {
        let mesh = entity.mesh();
        if !self.renderer.mesh_exists(mesh) {
            anyhow::bail!("Mesh id {} is not valid", mesh)
        }
        let instance = entity.instance();

        let instance_id = self.renderer.add_instance(mesh, instance);
        entity.store_instance_id(instance_id);

        self.world.add_entity(entity)
    }

    pub fn run(&mut self) -> anyhow::Result<()> {
        let el = EventLoop::builder().build().unwrap();
        el.run_app(self)?;
        Ok(())
    }

    fn update(&mut self, dt: Float) {
        self.update_camera(dt);
        let max = self
            .world
            .par_entities_mut()
            .map(|e| {
                e.tick(dt);

                e.velocity().norm()
            })
            .reduce(|| f32::MIN, |a, b| a.max(b));
        if let Some(g) = self.renderer.globals_mut() {
            g.max_speed = max;
        }
    }

    fn update_camera(&mut self, dt: Float) {
        if let Some(c) = self.renderer.camera_mut() {
            if self.input.is_pressed(&KeyCode::KeyW) && !self.input.is_pressed(&KeyCode::KeyS) {
                c.forward(dt * Self::CAMERA_SPEED);
            }

            if !self.input.is_pressed(&KeyCode::KeyW) && self.input.is_pressed(&KeyCode::KeyS) {
                c.forward(dt * -Self::CAMERA_SPEED);
            }

            if !self.input.is_pressed(&KeyCode::KeyA) && self.input.is_pressed(&KeyCode::KeyD) {
                c.right(dt * Self::CAMERA_SPEED);
            }

            if self.input.is_pressed(&KeyCode::KeyA) && !self.input.is_pressed(&KeyCode::KeyD) {
                c.right(dt * -Self::CAMERA_SPEED);
            }

            if !self.input.is_pressed(&KeyCode::ShiftLeft) && self.input.is_pressed(&KeyCode::Space)
            {
                c.up(dt * Self::CAMERA_SPEED);
            }

            if self.input.is_pressed(&KeyCode::ShiftLeft) && !self.input.is_pressed(&KeyCode::Space)
            {
                c.up(dt * -Self::CAMERA_SPEED);
            }

            if self.input.is_pressed(&KeyCode::KeyQ) && !self.input.is_pressed(&KeyCode::KeyE) {
                c.look_left(dt * Self::CAMERA_ANGULAR_SPEED);
            }
            if !self.input.is_pressed(&KeyCode::KeyQ) && self.input.is_pressed(&KeyCode::KeyE) {
                c.look_left(dt * -Self::CAMERA_ANGULAR_SPEED);
            }
        }
    }
}

impl Default for App {
    fn default() -> Self {
        let start = Instant::now();
        Self {
            renderer: Box::new(Renderer::new().block_on().unwrap()),
            world: World::new(),
            started: false,
            input: InputController::new(),
            num_frames: 0,
            num_prints: 0,
            start,
            last: start,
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
                let now = Instant::now();
                let dt = (now - self.last).as_secs_f32();
                self.last = now;

                self.update(dt);
                self.renderer.render(&self.world).unwrap();
                self.renderer.request_redraw();

                let num_frames = self.num_frames;
                self.num_frames += 1;
                let num_prints = self.num_prints;
                let secs_elapsed = self.start.elapsed().as_secs_f32() - num_prints as f32;
                if secs_elapsed > 1.0 {
                    println!("FPS: {}", num_frames as f32 / secs_elapsed);
                    self.num_prints += 1;
                    self.num_frames = 0;
                }
            }
            _ => {}
        }
    }
}
