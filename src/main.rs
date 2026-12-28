use serde::{Serialize, Deserialize};

use std::fs;

#[derive(Serialize, Deserialize, Clone, Debug)]
struct Question {
    category: String,
    topic: String,
    text: String,
}

fn export_questions(path: &str) -> Vec<Question> {
    let Ok(content) = fs::read_to_string(path) else {
        return Vec::new();
    };

    serde_json::from_str(&content).unwrap_or_else(|e| {
        eprintln!("Parsing error {path}: {e}");
        Vec::new()
    })
}

fn save_questions(path: &str, questions: &[Question]) -> Result<(), String> {
    let json = serde_json::to_string_pretty(questions)
        .map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())
}

fn main() {
    let path = "questions.json";

    let mut questions = export_questions(path);

    if questions.is_empty() {
        questions.push(Question {
            category: "tech".to_string(),
            topic: "pro".to_string(),
            text: "Why do you prefer MasOS?".to_string(),
        });
        questions.push(Question {
            category: "tech".to_string(),
            topic: "personal".to_string(),
            text: "When did you get your fist computer?".to_string(),
        });
    }

    println!("Exported {} questions", questions.len());

    if let Err(e) = save_questions(path, &questions) {
        eprintln!("Failed to save: {e}");
    }
}