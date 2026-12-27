use crate::Entity;

pub struct World {
    entities: Vec<Entity>,
}

impl World {
    pub fn new() -> Self {
        Self { entities: vec![] }
    }
    pub fn add_entity(&mut self, entity: Entity) -> anyhow::Result<usize> {
        self.entities.push(entity);
        Ok(self.entities.len() - 1)
    }

    pub fn entities(&self) -> impl Iterator<Item = &Entity> {
        self.entities.iter()
    }

    pub fn entities_mut(&mut self) -> impl Iterator<Item = &mut Entity> {
        self.entities.iter_mut()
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
