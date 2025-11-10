use crate::{gui, logic};

#[derive(Default)]
pub struct MyApp {
    pub text: String,
    pub open_new_window_requested: bool,
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        gui::ui(self, ctx, frame);
        logic::update(self, ctx, frame);
    }
}
