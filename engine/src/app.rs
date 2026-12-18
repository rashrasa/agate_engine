use std::sync::Arc;

use log::trace;
use pollster::FutureExt;
use winit::{
    application::ApplicationHandler, event::WindowEvent, event_loop::EventLoop,
    window::WindowAttributes,
};

use crate::render::Renderer;

pub struct App {
    renderer: Option<Box<Renderer>>,
    started: bool,
}

impl App {
    pub fn new() -> Self {
        Self::default()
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
            renderer: None,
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
            let mut renderer = Renderer::new().block_on().unwrap();
            renderer.set_window(window).unwrap();

            self.renderer = Some(Box::new(renderer));
            self.started = true;
        }
    }
    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        if let Some(r) = &mut self.renderer {
            match event {
                WindowEvent::Resized(s) => {
                    r.handle_resize(s.width, s.height);
                }
                WindowEvent::MouseInput {
                    device_id,
                    state,
                    button,
                } => {
                    trace!("mouse input: {:#?}", button);
                }
                WindowEvent::CloseRequested => {
                    event_loop.exit();
                }
                WindowEvent::RedrawRequested => {
                    if let Some(r) = &mut self.renderer {
                        r.render();
                        r.request_redraw();
                    }
                }
                _ => {}
            }
        }
    }
}
