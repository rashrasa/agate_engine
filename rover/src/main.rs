use agate_engine::{Entity, Vector3, Vertex};

fn main() {
    env_logger::builder()
        .filter_level(log::LevelFilter::Info)
        .target(env_logger::Target::Stdout)
        .init();

    let mut app = agate_engine::App::new();
    let _1isqrt3 = 1.1547005 / 2.0;
    let mesh = app
        .add_mesh(
            &[
                Vertex {
                    position: [_1isqrt3, -1.0, 0.0],
                    color: [1.0, 0.0, 0.0],
                    _padding: [0., 0.],
                },
                Vertex {
                    position: [1.0, 0.0, 0.0],
                    color: [1.0, 1.0, 0.0],
                    _padding: [0., 0.],
                },
                Vertex {
                    position: [_1isqrt3, 1.0, 0.0],
                    color: [0.0, 1.0, 0.0],
                    _padding: [0., 0.],
                },
                Vertex {
                    position: [-_1isqrt3, 1.0, 0.0],
                    color: [0.0, 1.0, 1.0],
                    _padding: [0., 0.],
                },
                Vertex {
                    position: [-1.0, 0.0, 0.0],
                    color: [0.0, 0.0, 1.0],
                    _padding: [0., 0.],
                },
                Vertex {
                    position: [-_1isqrt3, -1.0, 0.0],
                    color: [1.0, 0.0, 1.0],
                    _padding: [0., 0.],
                },
                // center
                Vertex {
                    position: [0.0, 0.0, 0.0],
                    color: [0.5, 0.5, 0.5],
                    _padding: [0., 0.],
                },
            ],
            &[0, 1, 6, 1, 2, 6, 2, 3, 6, 3, 4, 6, 4, 5, 6, 5, 0, 6],
        )
        .unwrap();

    app.add_entity(Entity::new(Vector3::new(0., 0., 0.), mesh))
        .unwrap();

    app.run().unwrap();
}
