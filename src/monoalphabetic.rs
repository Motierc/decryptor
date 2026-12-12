use crate::diagnostics;
use crate::utils;
use rand::{RngExt, rng};
use std::format;
use std::path::Path;
use std::{collections::HashMap, println, vec};

pub fn substitution_cipher(key: Vec<char>, plain: &str) -> String {
    let alphabet: Vec<char> = "abcdefghijklmnopqrstuvwxyz".chars().collect();
    let mut crypt = String::new();
    for letter in plain.chars() {
        if !letter.is_alphabetic() {
            crypt.push(letter);
            continue;
        }
        let ind = alphabet
            .iter()
            .position(|n| *n == letter)
            .expect(&format!("Could not find [{}]", letter));
        crypt.push(key[ind]);
    }
    crypt
}

pub fn stochastic_hill_climbing(
    crypt: &str,
    tetragram_expected: &HashMap<String, f64>,
    limit: i32,
    attempts: i32,
    output_dir: &Path,
) {
    let mut attempts_vec: Vec<(f64, Vec<char>)> = Vec::new();
    let n;
    (_, n) = diagnostics::n_gram_fitness(&crypt, tetragram_expected, 4);
    for i in 0..attempts {
        let mut counter = 0;

        let mut parent: Vec<char> = "abcdefghijklmnopqrstuvwxyz".chars().collect();
        let mut child = parent.clone();

        let mut plaintext = substitution_cipher(parent.clone(), crypt);
        let mut fitness = 1e10;
        let mut new_fitness = 1e10;
        (fitness, _) = diagnostics::n_gram_fitness(&plaintext, tetragram_expected, 4);

        while counter < limit {
            child = parent.clone();
            let rng1 = rand::random_range(0..26);
            let rng2 = (rng1 + rand::random_range(1..26)) % 26;

            (child[rng1], child[rng2]) = (child[rng2], child[rng1]);

            //println!("{} {}", rng1, rng2);

            plaintext = substitution_cipher(child.clone(), crypt);

            (new_fitness, _) = diagnostics::n_gram_fitness(&plaintext, tetragram_expected, 4);
            // println!("{}", new_fitness);

            if new_fitness >= fitness {
                fitness = new_fitness;
                counter = 0;
                parent = child;
                //println!("\nNEW HIGHEST FITNESS FOUND: {}", fitness);
                //println!("KEY: {}", parent.iter().collect::<String>());
            } else {
                counter += 1;
            }
        }
        let key_str: String = parent.iter().collect();
        let plaintext = substitution_cipher(parent.clone(), crypt);
        (fitness, _) = diagnostics::n_gram_fitness(&plaintext, tetragram_expected, 4);
        fitness /= n as f64;
        let mut out: String = String::new();
        out.push_str(&format!(
            "SUBSTITUTION CIPHER WITH KEY {} \nNORMALISED FITNESS {}\n\n",
            { &key_str },
            { fitness }
        ));
        attempts_vec.push((fitness, parent));
        out.push_str(&plaintext);
        println!("\n\n\nFinished attempt {} (of {})", i + 1, attempts);
        println!("{out}");
        utils::write_to_file(output_dir.join(format!("SUB - {}.txt", key_str)), &out);
    }
}
