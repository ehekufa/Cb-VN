use cb4_vn::Cb4VnApp;
use eframe::egui;

fn main() -> eframe::Result {
    let save_dir = std::env::current_dir()
        .unwrap_or_else(|_| std::path::PathBuf::from("."))
        .join("cb4_saves");

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([460.0, 840.0])
            .with_min_inner_size([360.0, 640.0])
            .with_title("Cubic Battle 4 — Визуальная новелла"),
        ..Default::default()
    };

    eframe::run_native(
        "Cubic Battle 4 — Визуальная новелла",
        options,
        Box::new(move |cc| Ok(Box::new(Cb4VnApp::new(cc, save_dir)))),
    )
}
