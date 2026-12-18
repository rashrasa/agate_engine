fn main() {
    env_logger::builder()
        .filter_level(log::LevelFilter::Trace)
        .target(env_logger::Target::Stdout)
        .init();

    let mut app = agate_engine::App::new();

    app.run().unwrap();
}
