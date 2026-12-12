pub fn caesar_cipher(content: &String, shift: i32) -> String {
    let mut result = String::new();
    for c in content.chars() {
        if c.is_ascii_alphabetic() {
            let base = if c.is_ascii_lowercase() { b'a' } else { b'A' };
            let shifted = ((c as u8 - base + (shift as u8)) % 26) + base;
            result.push(shifted as char);
        } else {
            result.push(c);
        }
    }
    result
}

pub fn substitution_cipher(content: &String, key: &String, alphabet: &str) -> String {
    let mut result = String::new();
    for c in content.chars() {
        if c.is_ascii_alphabetic() {
            let is_uppercase = c.is_ascii_uppercase();
            let index = alphabet.find(c.to_ascii_lowercase()).unwrap();
            let new_char = key.chars().nth(index).unwrap();
            result.push(if is_uppercase {
                new_char.to_ascii_uppercase()
            } else {
                new_char
            });
        } else {
            result.push(c);
        }
    }
    result
}
