use agate_engine::{Entity, Vector3, Vertex};

fn main() {
    env_logger::builder()
        .filter_level(log::LevelFilter::Info)
        .target(env_logger::Target::Stdout)
        .init();

    let mut app = agate_engine::App::new();

    #[rustfmt::skip]
    let mesh = app
        .add_mesh(
            &[
                Vertex {
                    position: [-0.5, -0.5, 0.5],
                    color: [1.0, 0.0, 0.0],
                    _padding: [0., 0.],
                },
                Vertex {
                    position: [0.5, -0.5, 0.5],
                    color: [1.0, 0.0, 1.0],
                    _padding: [0., 0.],
                },
                Vertex {
                    position: [0.5, -0.5, -0.5],
                    color: [1.0, 1.0, 0.0],
                    _padding: [0., 0.],
                },
                Vertex {
                    position: [-0.5, -0.5, -0.5],
                    color: [1.0, 0.0, 0.0],
                    _padding: [0., 0.],
                },
                Vertex {
                    position: [-0.5, 0.5, 0.5],
                    color: [0.0, 1.0, 0.0],
                    _padding: [0., 0.],
                },
                Vertex {
                    position: [0.5, 0.5, 0.5],
                    color: [0.0, 1.0, 1.0],
                    _padding: [0., 0.],
                },
                Vertex {
                    position: [0.5, 0.5, -0.5],
                    color: [0.0, 0.0, 1.0],
                    _padding: [0., 0.],
                },
                Vertex {
                    position: [-0.5, 0.5, -0.5],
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

    app.add_entity(Entity::new(Vector3::new(-2., 0., -2.), mesh))
        .unwrap();
    app.add_entity(Entity::new(Vector3::new(2., 0., 2.), mesh))
        .unwrap();
    app.add_entity(Entity::new(Vector3::new(2., 0., -2.), mesh))
        .unwrap();
    app.add_entity(Entity::new(Vector3::new(-2., 0., 2.), mesh))
        .unwrap();

    app.run().unwrap();
}
