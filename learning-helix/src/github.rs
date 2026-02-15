use rand::Rng;

pub struct Snippet {
    pub code: String,
    pub language: String,
}

pub async fn fetch_random_snippet() -> Snippet {
    // For this demo, we use a curated set of common patterns 
    // to avoid API rate limits during your development.
    let samples = vec![
        "fn main() {\n    let mut x = 5;\n    println!(\"Val: {}\", x);\n}",
        "pub fn add(a: i32, b: i32) -> i32 {\n    a + b\n}",
        "for i in 0..10 {\n    if i % 2 == 0 {\n        continue;\n    }\n}",
    ];
    
    let mut rng = rand::thread_rng();
    let idx = rng.gen_range(0..samples.len());
    
    Snippet {
        code: samples[idx].to_string(),
        language: "Rust".to_string(),
    }
}
