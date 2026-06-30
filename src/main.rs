#![windows_subsystem = "windows"]

mod character;
mod game;
mod gui;
mod journal;
mod shop;

use eframe::egui;

fn main() -> eframe::Result<()> {
    // The save file is still accepted as an optional argument; the start
    // screen lets the user continue from it or begin a new game.
    let filepath = std::env::args().nth(1);

    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([540.0, 660.0])
            .with_min_inner_size([420.0, 480.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Bodování",
        options,
        Box::new(|_cc| Ok(Box::new(gui::App::new(filepath)))),
    )
}
