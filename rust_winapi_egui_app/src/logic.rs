use crate::app::MyApp;

pub fn update(app: &mut MyApp, ctx: &egui::Context, frame: &mut eframe::Frame) {
    if ctx.input(|i| i.key_pressed(egui::Key::F11)) {
        frame.set_fullscreen(!frame.info().window_info.fullscreen);
    }
}

pub fn handle_click_me_button(app: &mut MyApp) {
    app.text = "Button clicked!".to_string();
}
