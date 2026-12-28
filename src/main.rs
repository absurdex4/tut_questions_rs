use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
struct Question {
    category: String,
    topic: String,
    text: String,
}

fn main() {
    let q = Question {
        category: "tech".to_string(),
        topic: "pro".to_string(),
        text: "Why do you prefer MasOS?".to_string(),
    };
    println!("{:?}", q)
}