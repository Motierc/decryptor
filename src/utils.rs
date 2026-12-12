use std::fs;
use std::io;
use std::path::Path;

pub fn clean_text(lines: Vec<&str>) -> String {
    let mut processed = String::new();

    for line in lines {
        let mut clean_text = String::new();
        let line = line.to_lowercase();
        for c in line.chars() {
            if c.is_ascii_alphabetic() {
                clean_text.push(c);
            } else if c == ' ' || c == '\n' {
                if clean_text.chars().last() != Some(c) {
                    clean_text.push(c);
                }
            } else if matches!(c, '.' | ',' | '!' | '?' | ';' | ':') {
                if !matches!(clean_text.chars().last(), Some(' ') | Some('\n') | None) {
                    clean_text.push(' ');
                }
            }
        }
        processed.push_str(&clean_text);
        processed.push('\n');
    }

    let no_whitespace = processed.split_whitespace().collect::<Vec<_>>().join(" ");

    no_whitespace
}

pub fn read_from_file(file_path: impl AsRef<Path>) -> String {
    let file_path = file_path.as_ref();
    fs::read_to_string(file_path).expect(&format!(
        "Failed to read this file: {}",
        file_path.display()
    ))
}

pub fn write_to_file(file_path: impl AsRef<Path>, content: &str) {
    let file_path = file_path.as_ref();
    fs::write(file_path, content).expect(&format!(
        "Failed to write to this file: {}",
        file_path.display()
    ))
}
