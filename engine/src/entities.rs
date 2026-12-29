pub mod camera;

use nalgebra::UnitQuaternion;

use crate::{Float, Matrix, Vector, engine::resources::InstanceData};

pub struct Entity {
    position: Vector<3>,
    velocity_fn: fn(&Vector<3>) -> Vector<3>,
    rotation: UnitQuaternion<Float>,
    scale: Vector<3>,

    mesh: usize,
    instance: u64,

    // cached
    velocity: Vector<3>,
}

impl Entity {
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
        self.fast_model_fn()
    }

    pub fn instance(&self) -> InstanceData {
        let model = self.fast_model_fn();
        let instance: [[f32; 4]; 5] = [
            model.column(0).into(),
            model.column(1).into(),
            model.column(2).into(),
            model.column(3).into(),
            self.velocity().to_homogeneous().into(),
        ];
        instance
    }

    pub fn velocity(&self) -> &Vector<3> {
        &self.velocity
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
