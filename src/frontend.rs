use crate::backend::{Question, export_questions, save_questions};

use eframe::egui;

pub struct App {
    all_questions: Vec<Question>,
    current: Vec<Question>,
    path: String,
    index: usize,
    filter_category: String,
    filter_topic: String,
}

impl App {
    pub fn new(path: String) -> Self {
        let all_questions = export_questions(&path);
        let current = all_questions.clone();
        Self {
            all_questions,
            current,
            path,
            index: 0,
            filter_category: String::new(),
            filter_topic: String::new(),
        }
    }

    fn apply_filter(&mut self) {
        let filtered = filtered_questions(
            &self.all_questions,
            &self.filter_category,
            &self.filter_topic,
        );
        let mut rng = rand::thread_rng();
        let mut shuffled = filtered;
        shuffled.shuffle(&mut rng);
        self.current = shuffled;
        self.index = 0;
    }

    fn next_card(&mut self) {
        if self.index + 1 < self.current.len() {
            self.index += 1;
        }
    }

    fn prev_card(&mut self) {
        if self.index > 0 {
            self.index -= 1;
        }
    }
}



impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let mut visuals = egui::Visuals::dark();
        visuals.selection.bg_fill = egui::Color32::from_rgb(57, 255, 20);
        ui.ctx().set_visuals(visuals);

egui::Panel::left("qustions_panel")
    .resizable(true)
    .default_size(260.0)
    .show(ui, |ui| {
        ui.heading("Questions");

        ui.horizontal(|ui| {
            ui.label("Category:"); 
            ui.text_edit_singleline(&mut self.new_category);
        });

        ui.horizontal(|ui| {
            ui.label("Topic:");
            ui.text_edit_singleline(&mut self.new_topic);
        });

        ui.horizontal(|ui| {
            ui.label("Text:");
            ui.text_edit_singleline(&mut self.new_text);
        });

        if ui.button("+ Add question").clicked() && ! self.new_text.trim().is_empty() {
            self.questions.push(Question {
                category: self.new_category.clone(),
                topic: self.new_topic.clone(),
                text: self.new_text.clone(),
            });
            self.new_category.clear();
            self.new_topic.clear();
            self.new_text.clear();
            let _ = save_questions(&self.path, &self.questions);
        }

        egui::ScrollArea::vertical().show(ui, |ui| {
            for (i, q) in self.questions.iter().enumerate() {
                let label = format!("[{} / {}] {}", q.category, q.topic, q.text);
                if ui.selectable_label(self.selected == Some(i), label).clicked() {
                    self.selected = Some(i);
                }
            }
        });
    });

    egui::Panel::top("top_panel").show(ui, |ui| {
        if let Some(i) = self.selected {
            if let Some(q) = self.questions.get(i) {
                ui.heading("Question");
                ui.label(format!("Category: {}", q.category));
                ui.label(format!("Topic: {}", q.topic));
                ui.separator();
                ui.label(&q.text);

                ui.add_space(20.0);
                if ui.button("Delete").clicked() {
                    self.questions.remove(i);
                    self.selected = None;
                    let _ = save_questions(&self.path, &self.questions);
                }
            }
        } else {
            ui.label("Select a question on the left");
        }
    });
    }
}