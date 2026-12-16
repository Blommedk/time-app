use chrono::Local;
use eframe::egui;
use std::time::Duration;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions{
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([200.0, 200.0])     // starting size
            .with_resizable(false),          
        ..Default::default()
    };

    eframe::run_ui_native("O' clock", options, move |ui, _frame| {
        egui::CentralPanel::default().show(ui, |ui| {
            let now = Local::now();

            ui.vertical_centered(|ui| {
                ui.add_space(ui.available_height() / 2.0 - 25.0); // push down to about the middle
                ui.heading(now.format("%H:%M:%S").to_string());
                ui.label(now.format("%d:%m:%y").to_string());
            });

            // Wake up at the start of the next second
            let ms = u64::from(now.timestamp_subsec_millis().min(999));
            ui.ctx().request_repaint_after(Duration::from_millis(1000 - ms));
        });
    })
}