pub mod camera;

use std::f32::consts::PI;

use nalgebra::UnitQuaternion;

use crate::{Float, Matrix, Vector};

pub struct Entity {
    position: Vector<3>,
    rotation: UnitQuaternion<Float>,
    scale: Vector<4>,

    t: Float,
    seed: Float,

    mesh: usize,
    instance: u64,
}

impl Entity {
    pub fn new(position: Vector<3>, mesh: usize) -> Self {
        let seed = rand::random::<Float>() + 2.0;
        let t = seed * PI * 2.0;
        Self {
            position,
            rotation: UnitQuaternion::identity(),
            scale: Vector::<4>::new(1.0, 1.0, 1.0, 1.0),
            t,
            seed,
            mesh,

            // TODO: Invalid state at creation, find better solution
            instance: 0,
        }
    }

    pub fn tick(&mut self, dt: Float) {
        self.t += dt;
        self.position = Vector::<3>::new(
            self.t.cos() * self.seed,
            self.position.y,
            -self.t.sin() * self.seed,
        );
        self.rotation = UnitQuaternion::from_euler_angles(
            (self.t / 6.0).sin(),
            (self.t / 3.0).sin(),
            (self.t / 2.0).sin(),
        );
    }

    pub fn model(&self) -> Matrix<4, 4> {
        Matrix::<4, 4>::new_translation(&self.position)
            * self.rotation.to_rotation_matrix().to_homogeneous()
            * Matrix::<4, 4>::from_diagonal(&self.scale)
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
