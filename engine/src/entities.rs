pub mod camera;

use nalgebra::UnitQuaternion;

use crate::{Float, Matrix, Vector};

pub struct Entity {
    position: Vector<3>,
    rotation: UnitQuaternion<Float>,
    scale: Vector<3>,

    t: Float,

    mesh: usize,
    instance: u64,
}

impl Entity {
    pub fn new(position: Vector<3>, mesh: usize) -> Self {
        Self {
            position,
            rotation: UnitQuaternion::identity(),
            scale: Vector::<3>::new(1.0, 1.0, 1.0),
            t: 0.0,

            mesh,

            // TODO: Invalid state at creation, find better solution
            instance: 0,
        }
    }

    pub fn tick(&mut self, dt: Float) {
        self.t += dt;
        self.rotation = UnitQuaternion::from_euler_angles(
            (self.t / 5.0).sin(),
            (self.t / 3.0).sin(),
            (self.t / 2.0).sin(),
        );
    }

    pub fn model(&self) -> Matrix<4, 4> {
        self.fast_model_fn()
    }

    fn _original_model_fn(&self) -> Matrix<4, 4> {
        Matrix::<4, 4>::new_translation(&self.position)
            * self.rotation.to_rotation_matrix().to_homogeneous()
            * Matrix::<4, 4>::from_diagonal(&self.scale.to_homogeneous())
    }

    fn fast_model_fn(&self) -> Matrix<4, 4> {
        let model = self.rotation.to_rotation_matrix() * Matrix::<3, 3>::from_diagonal(&self.scale);
        let mut model = model.to_homogeneous();
        model.m14 = self.position.x;
        model.m24 = self.position.y;
        model.m34 = self.position.z;

        model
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

#[cfg(test)]
mod tests {
    use test::Bencher;

    use crate::{Entity, Vector3};

    static ENTITY: fn() -> Entity = || Entity::new(Vector3::zeros(), 0);

    #[bench]
    fn model(b: &mut Bencher) {
        let e = ENTITY();

        b.iter(|| {
            let _m = e._original_model_fn();
        });
    }

    #[bench]
    fn fast_model(b: &mut Bencher) {
        let e = ENTITY();

        b.iter(|| {
            let _m = e.fast_model_fn();
        });
    }
}
