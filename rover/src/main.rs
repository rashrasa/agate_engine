use agate_engine::{DefaultEntity, Vector3};

fn main() {
    env_logger::builder()
        .filter_level(log::LevelFilter::Info)
        .target(env_logger::Target::Stdout)
        .init();

    let mut app = agate_engine::App::new();

    for x in 0..=21 {
        for y in -21..=21 {
            for z in -21..=21 {
                app.add_entity(DefaultEntity::new(
                    Vector3::new(
                        x as f32 * 1.5 / 17.0,
                        y as f32 * 1.5 / 17.0,
                        z as f32 * 1.5 / 17.0,
                    ),
                    0,
                ))
                .unwrap();
                app.add_entity(DefaultEntity::new(
                    Vector3::new(
                        -x as f32 * 1.5 / 17.0,
                        y as f32 * 1.5 / 17.0,
                        z as f32 * 1.5 / 17.0,
                    ),
                    0,
                ))
                .unwrap();
            }
        }
    }

    app.run().unwrap();
}
