use crate::{gui, logic};

#[derive(Default)]
pub struct MyApp {
    pub text: String,
    pub show_new_window: bool,
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        gui::ui(self, ctx, frame);
        logic::update(self, ctx, frame);
    }
}
