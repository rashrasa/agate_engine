use std::collections::HashMap;

use winit::{
    event::{ElementState, KeyEvent},
    keyboard::{KeyCode, PhysicalKey},
};

#[derive(Debug, Default)]
pub struct InputController {
    pressed: HashMap<KeyCode, bool>,
}

impl InputController {
    pub fn new() -> Self {
        Self {
            pressed: HashMap::new(),
        }
    }

    pub fn handle_key_event(&mut self, event: KeyEvent) {
        if let PhysicalKey::Code(k) = event.physical_key {
            match event.state {
                ElementState::Pressed => {
                    self.pressed.insert(k, true);
                }
                ElementState::Released => {
                    self.pressed.insert(k, false);
                }
            }
        }
    }

    pub fn is_pressed(&self, key: &KeyCode) -> bool {
        if let Some(p) = self.pressed.get(key) {
            *p
        } else {
            false
        }
    }
}
