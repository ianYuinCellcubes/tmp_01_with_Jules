use crate::app::MyApp;

pub fn ui(app: &mut MyApp, ctx: &egui::Context, frame: &mut eframe::Frame) {
    egui::CentralPanel::default().show(ctx, |ui| {
        ui.heading("My egui Application");
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button("Click me!").clicked() {
                crate::logic::handle_click_me_button(app);
            }
            ui.label("This is a button.");
        });
        ui.separator();
        ui.text_edit_singleline(&mut app.text);
        ui.separator();
        if ui.button("Open new window").clicked() {
            app.show_new_window = true;
        }
        ui.separator();
        if ui.button("Toggle fullscreen").clicked() {
            frame.set_fullscreen(!frame.info().window_info.fullscreen);
        }
    });

    if app.show_new_window {
        egui::Window::new("New Window")
            .open(&mut app.show_new_window)
            .show(ctx, |ui| {
                ui.label("This is a new window.");
            });
    }
}
