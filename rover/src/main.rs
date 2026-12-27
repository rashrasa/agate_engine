use agate_engine::{Entity, Vector3, Vertex};

fn main() {
    env_logger::builder()
        .filter_level(log::LevelFilter::Info)
        .target(env_logger::Target::Stdout)
        .init();

    let mut app = agate_engine::App::new();

    #[rustfmt::skip]
    let mesh_cube = app
        .add_mesh(
            &[
                Vertex {
                    position: [-0.5, 0.0, 0.5],
                    color: [1.0, 0.0, 0.0],
                    _padding: [0., 0.],
                },
                Vertex {
                    position: [0.5, 0.0, 0.5],
                    color: [1.0, 0.0, 1.0],
                    _padding: [0., 0.],
                },
                Vertex {
                    position: [0.5, 0.0, -0.5],
                    color: [1.0, 1.0, 0.0],
                    _padding: [0., 0.],
                },
                Vertex {
                    position: [-0.5, 0.0, -0.5],
                    color: [1.0, 0.0, 0.0],
                    _padding: [0., 0.],
                },
                Vertex {
                    position: [-0.5, 1.0, 0.5],
                    color: [0.0, 1.0, 0.0],
                    _padding: [0., 0.],
                },
                Vertex {
                    position: [0.5, 1.0, 0.5],
                    color: [0.0, 1.0, 1.0],
                    _padding: [0., 0.],
                },
                Vertex {
                    position: [0.5, 1.0, -0.5],
                    color: [0.0, 0.0, 1.0],
                    _padding: [0., 0.],
                },
                Vertex {
                    position: [-0.5, 1.0, -0.5],
                    color: [0.0, 0.0, 0.0],
                    _padding: [0., 0.],
                },
            ],
            &[
                2, 1, 0, 0, 3, 2, 
                3, 0, 4, 4, 7, 3, 
                3, 7, 6, 6, 2, 3, 
                1, 2, 6, 6, 5, 1, 
                6, 7, 4, 4, 5, 6,
                1, 5, 4, 4, 0, 1
            ],
        )
        .unwrap();

    #[rustfmt::skip]
    let mesh_pyramid = app
        .add_mesh(
            &[
                Vertex {
                    position: [0.5, 0.0, -0.5],
                    color: [1.0, 0.0, 0.0],
                    _padding: [0., 0.],
                },
                Vertex {
                    position: [0.5, 0.0, 0.5],
                    color: [1.0, 1.0, 0.0],
                    _padding: [0., 0.],
                },
                Vertex {
                    position: [-0.5, 0.0, 0.5],
                    color: [0.0, 1.0, 1.0],
                    _padding: [0., 0.],
                },
                Vertex {
                    position: [-0.5, 0.0, -0.5],
                    color: [0.0, 0.0, 1.0],
                    _padding: [0., 0.],
                },

                Vertex {
                    position: [0.0, 3.0f32.sqrt() / 2.0, 0.0],
                    color: [1.0, 0.0, 1.0],
                    _padding: [0., 0.],
                },
            ],
            &[
                0, 3, 2, 2, 1, 0,
                1, 2, 4,
                2, 3, 4,
                3, 0, 4,
                0, 1, 4
            ],
        )
        .unwrap();

    for d in 1..4 {
        app.add_entity(Entity::new(
            Vector3::new(-d as f32, 0., -d as f32),
            mesh_cube,
        ))
        .unwrap();
        app.add_entity(Entity::new(
            Vector3::new(d as f32, 0., d as f32),
            mesh_pyramid,
        ))
        .unwrap();
        app.add_entity(Entity::new(
            Vector3::new(d as f32, 0., -d as f32),
            mesh_cube,
        ))
        .unwrap();
        app.add_entity(Entity::new(
            Vector3::new(-d as f32, 0., d as f32),
            mesh_pyramid,
        ))
        .unwrap();
    }

    app.run().unwrap();
}
