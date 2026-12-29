use bytemuck::{Pod, Zeroable};
use nalgebra::UnitQuaternion;

use crate::{Float, Matrix, Vector};

pub struct DefaultEntity {
    position: Vector<3>,
    velocity_fn: fn(&Vector<3>) -> Vector<3>,
    rotation: UnitQuaternion<Float>,
    scale: Vector<3>,

    mesh: usize,
    instance: u64,

    // cached
    velocity: Vector<3>,
}

impl DefaultEntity {
    pub fn new(position: Vector<3>, mesh: usize) -> Self {
        const A: Float = 0.95;
        const B: Float = 0.7;
        const C: Float = 0.6;
        const D: Float = 3.5;
        const E: Float = 0.25;
        const F: Float = 0.1;
        let velocity_fn = |p: &Vector<3>| {
            let x = p.x;
            let y = p.y;
            let z = p.z;

            Vector::<3>::new(
                (z - B) * x - D * y,
                D * x + (z - B) * y,
                C + A * z - z * z * z / 3. - (x * x + y * y) * (1. + E * z) + F * z * x * x * x,
            )
        };
        Self {
            position,
            velocity_fn,
            rotation: UnitQuaternion::identity(),
            scale: Vector::<3>::new(0.1, 0.1, 0.1),

            mesh,

            // TODO: Invalid state at creation, find better solution
            instance: 0,
            velocity: velocity_fn(&position),
        }
    }

    pub fn tick(&mut self, dt: Float) {
        crate::GLOBAL_INTEGRATOR.integrate(dt, &mut self.position, self.velocity_fn);
        self.velocity = (self.velocity_fn)(&self.position);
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
        let model = self.model();
        let instance: [[f32; 4]; 5] = [
            model.column(0).into(),
            model.column(1).into(),
            model.column(2).into(),
            model.column(3).into(),
            self.velocity().to_homogeneous().into(),
        ];
        DefaultInstance { data: instance }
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
    pub color: [f32; 3],
    pub _padding: [f32; 2],
}

#[repr(C)]
#[derive(Debug, Pod, Zeroable, Clone, Copy)]
pub struct DefaultInstance {
    pub data: [[f32; 4]; 5],
}
