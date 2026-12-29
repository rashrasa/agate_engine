use std::collections::HashMap;

use rayon::iter::{IntoParallelRefIterator, IntoParallelRefMutIterator, ParallelIterator};

use crate::DefaultEntity;

pub struct World {
    // mesh_id -> entities
    entities: HashMap<usize, Vec<DefaultEntity>>,
}

impl World {
    pub fn new() -> Self {
        Self {
            entities: HashMap::new(),
        }
    }

    pub fn add_entity(&mut self, entity: DefaultEntity) -> anyhow::Result<usize> {
        let list = self.entities.entry(entity.mesh()).or_default();
        list.push(entity);
        Ok(list.len() - 1)
    }

    pub fn entities(&self) -> impl Iterator<Item = &DefaultEntity> {
        self.entities.values().flatten()
    }

    /// mesh_id, entities
    pub fn entities_meshes(&self) -> impl Iterator<Item = (usize, &[DefaultEntity])> {
        self.entities.iter().map(|(k, v)| (*k, &v[..]))
    }

    pub fn par_entities_meshes(&self) -> impl ParallelIterator<Item = (usize, &[DefaultEntity])> {
        self.entities.par_iter().map(|(k, v)| (*k, &v[..]))
    }

    pub fn entities_mut(&mut self) -> impl Iterator<Item = &mut DefaultEntity> {
        self.entities.values_mut().flatten()
    }

    pub fn par_entities_mut(&mut self) -> impl ParallelIterator<Item = &mut DefaultEntity> {
        self.entities.par_iter_mut().map(|(_, v)| v).flatten()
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
