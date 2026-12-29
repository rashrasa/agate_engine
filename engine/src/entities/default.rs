use bytemuck::{Pod, Zeroable};
use nalgebra::UnitQuaternion;

use crate::{Float, Matrix, Vector};

pub struct DefaultEntity {
    position: Vector<3>,
    velocity: Vector<3>,
    rotation: UnitQuaternion<Float>,
    scale: Vector<3>,

    mesh: usize,
    instance: u64,
}

impl DefaultEntity {
    pub fn new(position: Vector<3>, mesh: usize) -> Self {
        Self {
            position,
            velocity: Vector::<3>::zeros(),
            rotation: UnitQuaternion::identity(),
            scale: Vector::<3>::new(0.1, 0.1, 0.1),

            mesh,

            // TODO: Invalid state at creation, find better solution
            instance: 0,
        }
    }

    pub fn tick(&mut self, dt: Float) {
        crate::GLOBAL_INTEGRATOR.integrate(dt, &mut self.position, |_| self.velocity);
    }

    pub fn model(&self) -> Matrix<4, 4> {
        let model = self.rotation.to_rotation_matrix() * Matrix::<3, 3>::from_diagonal(&self.scale);
        let mut model = model.to_homogeneous();
        model.m14 = self.position.x;
        model.m24 = self.position.y;
        model.m34 = self.position.z;

        model
    }

    pub fn instance(&self) -> DefaultInstance {
        self.model().into()
    }

    pub fn velocity(&self) -> &Vector<3> {
        &self.velocity
    }

    pub fn mesh(&self) -> usize {
        self.mesh
    }

    pub fn instance_id(&self) -> u64 {
        self.instance
    }

    // TODO: temporary solution
    pub fn store_instance_id(&mut self, instance_id: u64) {
        self.instance = instance_id;
    }
}

#[repr(C)]
#[derive(Debug, Pod, Zeroable, Clone, Copy)]
pub struct DefaultVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
}

#[repr(C)]
#[derive(Debug, Pod, Zeroable, Clone, Copy)]
pub struct DefaultInstance {
    pub data: [[f32; 4]; 4],
}

impl From<[[f32; 4]; 4]> for DefaultInstance {
    fn from(value: [[f32; 4]; 4]) -> Self {
        Self { data: value }
    }
}

impl From<Matrix<4, 4>> for DefaultInstance {
    fn from(value: Matrix<4, 4>) -> Self {
        Self { data: value.into() }
    }
}
