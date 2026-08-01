use eframe::egui;

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions::default();

    eframe::run_native(
        "Habit Tracker",
        options,
        Box::new(|_cc| Ok(Box::new(App::default()))),
    )
}

#[derive(Default)]
struct App {
    habits: Vec<(String, bool)>,
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
    egui::CentralPanel::default().show(ctx, |ui| {
        ui.heading("hehhe");

        for habit in &mut self.habits {
            ui.checkbox(&mut habit.1, &habit.0);
        }
    });
}
}

impl Default for App {
    fn default() -> Self {
        Self {
            habits: vec![
                ("Workout".to_string(), false),
                ("Read".to_string(), false),
                ("Drink water".to_string(), false),
            ],
        }
    }
}