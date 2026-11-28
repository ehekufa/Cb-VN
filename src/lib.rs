pub mod app;
pub mod editor;
pub mod model;
pub mod render;
pub mod save;
pub mod sprites;
pub mod story_cb4;
pub mod theme;

pub use app::Cb4VnApp;

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );

    let save_dir = app
        .internal_data_path()
        .unwrap_or_else(|| std::path::PathBuf::from("/data/local/tmp/cb4_vn"));

    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };

    if let Err(err) = eframe::run_native(
        "Cubic Battle 4 VN",
        options,
        Box::new(move |cc| Ok(Box::new(Cb4VnApp::new(cc, save_dir)))),
    ) {
        log::error!("eframe error: {err}");
    }
}
