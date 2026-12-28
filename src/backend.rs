use serde::{Serialize, Deserialize};

use std::fs;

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