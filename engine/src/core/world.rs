use wgpu::Buffer;

use crate::{Entity, Matrix};

pub struct World {
    instances: Vec<Entity>,
}

impl World {
    pub fn new() -> Self {
        Self { instances: vec![] }
    }
    pub fn add_entity(&mut self, entity: Entity) -> anyhow::Result<usize> {
        self.instances.push(entity);
        Ok(self.instances.len() - 1)
    }
}
