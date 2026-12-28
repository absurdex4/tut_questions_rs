mod backend;
mod frontend;

fn main() -> eframe::Result<()> {
    let path = "questions.json".to_string();
    let app = frontend::App::new(path);

    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Warmup: Questions",
        options,
        Box::new(|_cc| Ok(Box::new(app))),
    )
}