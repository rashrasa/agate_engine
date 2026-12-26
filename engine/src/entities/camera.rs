use std::f32::consts::PI;

use crate::{Float, Matrix, Vector};

pub struct Camera {
    pub position: Vector<3>,
    pub pitch: Float, // about x
    pub yaw: Float,   // about y
    pub roll: Float,  // about z

    pub projection: Matrix<4, 4>,
}

impl Camera {
    pub fn new(position: Vector<3>, near: Float, far: Float, aspect: Float, fovy: Float) -> Self {
        let projection = nalgebra_glm::perspective(aspect, fovy, near, far);
        Self {
            position,
            pitch: 0.0,
            yaw: 0.0,
            roll: 0.0,
            projection,
        }
    }

    pub fn generate_view_proj(&self) -> [[Float; 4]; 4] {
        (self.projection
            * nalgebra_glm::look_at_rh(
                &self.position,
                &(self.get_current_direction() + self.position),
                &Vector::<3>::new(0.0, 1.0, 0.0),
            ))
        .into()
    }

    pub fn get_current_direction(&self) -> Vector<3> {
        let (ysin, ycos) = self.yaw.sin_cos();
        Vector::<3>::new(ycos, self.pitch.sin(), -ysin)
    }

    pub fn forward(&mut self, dx: Float) {
        let (sin, cos) = self.yaw.sin_cos();
        self.position += Vector::<3>::new(dx * cos, 0.0, -dx * sin);
        println!("position: {:?}", self.position);
    }

    pub fn right(&mut self, dx: Float) {
        let (sin, cos) = (self.yaw - PI / 2.0).sin_cos();
        self.position += Vector::<3>::new(dx * cos, 0.0, -dx * sin);
        println!("position: {:?}", self.position);
    }

    pub fn up(&mut self, dx: Float) {
        self.position += Vector::<3>::new(0.0, dx, 0.0);
        println!("position: {:?}", self.position);
    }

    pub fn look_left(&mut self, dtheta: Float) {
        self.yaw += dtheta;

        println!("direction: {:?}", self.get_current_direction());
    }
}
