pub mod config;
pub mod db;
pub mod gui;
pub mod media_controls;
pub mod playback;
pub mod song;
pub mod widgets;

use crate::gui::App;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions::default();
    eframe::run_native("Nulin", options, Box::new(|_cc| Ok(Box::<App>::default())))
}
