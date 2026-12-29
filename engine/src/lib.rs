#![feature(test)]
#![recursion_limit = "256"]
extern crate test;

mod app;
pub mod core;
pub mod engine;
pub mod entities;
pub mod render;

pub use app::App;
pub use core::vec_buf::VecBuf;
pub use engine::world::World;
pub use entities::default::{DefaultEntity, DefaultInstance, DefaultVertex};

use nalgebra::{ArrayStorage, Const};

pub const GLOBAL_INTEGRATOR: Integrator = Integrator::RK4;

#[derive(Clone, Debug)]
pub enum Integrator {
    Euler,
    RK4,
}

impl Integrator {
    pub fn integrate<const N: usize>(
        &self,
        dt: Float,
        y: &mut Vector<N>,
        f: impl Fn(&Vector<N>) -> Vector<N>,
    ) {
        match self {
            Integrator::Euler => {
                *y += f(y) * dt;
            }
            Integrator::RK4 => {
                let k1 = f(y);
                let k2 = f(&(*y + dt / 2.0 * k1));
                let k3 = f(&(*y + dt / 2.0 * k2));
                let k4 = f(&(*y + dt * k3));
                *y += (k1 + 2.0 * k2 + 2.0 * k3 + k4) / 6.0 * dt
            }
        }
    }
}

/// Most arithmetic operations will use single precision
/// and cast to double precision if needed.
pub type Float = f32;

pub type Matrix<const N: usize, const M: usize> =
    nalgebra::Matrix<Float, Const<N>, Const<M>, ArrayStorage<Float, N, M>>;
pub type Vector<const N: usize> = Matrix<N, 1>;
pub type Vector3 = Vector<3>;
