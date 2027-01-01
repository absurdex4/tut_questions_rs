use std::fs;
use serde::{Serialize, Deserialize};
use rand::seq::SliceRandom;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Question {
    pub category: String,
    pub topic: String,
    pub text: String,
}

pub fn export_questions(path: &str) -> Vec<Question> {
    let Ok(content) = fs::read_to_string(path) else {
        return Vec::new();
    };

    serde_json::from_str(&content).unwrap_or_else(|e| {
        eprintln!("Parsing error {path}: {e}");
        Vec::new()
    })
}

pub fn save_questions(path: &str, questions: &[Question]) -> Result<(), String> {
    let json = serde_json::to_string_pretty(questions)
        .map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())
}

pub fn filtered_questions(
    questions: &[Question],
    category: &str,
    topic: &str,
) -> Vec<Question> {
    questions 
        .iter()
        .filter(|q| {
            (category.is_empty() || q.category == category)
                && (topic.is_empty || q.topic == topic)
        })
        .cloned()
        .collect()
}

pub fn shuffled(mut questions: Vec<Question>) -> Vec<Question> {
    let mut rng = rand::thread_rng();
    questions.shuffle(&mut rng);
    questions
}