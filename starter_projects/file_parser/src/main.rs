use std::fs;

// 1. Define the structure we want to transform our raw text into
#[derive(Debug)]
struct StudentRecord {
    name: String,
    score: u32,
}

fn main() {
    let file_path = "data.csv";

    // 2. Read the entire file into a single String
    // If the file is missing, .expect() will crash the program with our custom message
    let contents = fs::read_to_string(file_path)
        .expect("Should have been able to read the file");

    println!("--- Raw File Contents ---\n{}", contents);
    println!("--- Parsing Data ---");

    let mut records: Vec<StudentRecord> = Vec::new();

    // 3. Iterate over every line in the file
    for line in contents.lines() {
        // Split the line by the comma
        let parts: Vec<&str> = line.split(',').collect();

        // Make sure we actually have two parts (Name, Score)
        if parts.len() == 2 {
            let name = parts[0].to_string(); // Convert &str to an owned String
            let score_str = parts[1];

            // 4. Try to parse the string into a number. 
            // We use a match statement to handle the error gracefully!
            match score_str.parse::<u32>() {
                Ok(parsed_score) => {
                    let record = StudentRecord {
                        name,
                        score: parsed_score,
                    };
                    records.push(record);
                }
                Err(_) => {
                    println!("⚠️ Warning: Could not parse score for {}", name);
                }
            }
        }
    }

    println!("\n--- Final Structured Data ---");
    for record in records {
        println!("Parsed: {} scored {}", record.name, record.score);
    }
}