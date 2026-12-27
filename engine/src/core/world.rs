use std::collections::HashMap;

use crate::Entity;

pub struct World {
    // mesh_id -> entities
    entities: HashMap<usize, Vec<Entity>>,
}

impl World {
    pub fn new() -> Self {
        Self {
            entities: HashMap::new(),
        }
    }
    pub fn add_entity(&mut self, entity: Entity) -> anyhow::Result<usize> {
        let list = self.entities.entry(entity.mesh()).or_default();
        list.push(entity);
        Ok(list.len() - 1)
    }

    pub fn entities(&self) -> impl Iterator<Item = &Entity> {
        self.entities.values().flatten()
    }

    /// mesh_id, entities
    pub fn entities_meshes(&self) -> impl Iterator<Item = (usize, &[Entity])> {
        self.entities.iter().map(|(k, v)| (*k, &v[..]))
    }

    pub fn entities_mut(&mut self) -> impl Iterator<Item = &mut Entity> {
        self.entities.values_mut().flatten()
    }

    pub fn num_entities(&self) -> usize {
        self.entities.len()
    }
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}
