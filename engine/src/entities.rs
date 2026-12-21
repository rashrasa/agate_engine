pub mod camera;

use crate::{Matrix, Vector3};

pub struct Entity {
    model: Matrix<4, 4>,
    mesh: usize,
}

impl Entity {
    pub fn new(position: Vector3, mesh: usize) -> Self {
        let model = Matrix::new_translation(&position);
        Self { model, mesh }
    }

    pub fn model(&self) -> Matrix<4, 4> {
        self.model
    }

    pub fn mesh(&self) -> usize {
        self.mesh
    }
}
