use crate::diagnostics;
use crate::utils;
use rand::{rng, seq::SliceRandom};

use std::format;
use std::path::Path;
use std::{collections::HashMap, println};

pub fn substitution_cipher(key: &Vec<&String>, plain: &str, alphabet: &Vec<&String>) -> String {
    let mut crypt = String::new();
    for letter in plain.split("") {
        if letter == " " {
            crypt.push(' ');
            continue;
        }
        if letter == "" {
            continue;
        }
        let ind = alphabet.iter().position(|n| *n == letter).expect(&format!(
            "Could not find [{letter:?}], {}",
            letter.chars().into_iter().last().expect("Assumed letter") as u32
        ));
        crypt.push_str(key[ind]);
    }
    crypt
}

pub fn stochastic_hill_climbing(
    crypt: &str,
    limit: i32,
    attempts: i32,
    epsilon: f64,
    tetragram_threshhold: f64,
    tetragram_expected: &HashMap<String, f64>,
    alphabet: Vec<&String>,
) -> Vec<(f64, Vec<String>, String)> {
    let mut attempts_vec: Vec<(f64, Vec<String>, String)> = Vec::new();

    let (start_fitness, n) = diagnostics::n_gram_fitness(&crypt, tetragram_expected, 4);
    let epsilon = start_fitness.abs() * epsilon;

    for i in 0..attempts {
        let mut counter = 0;
        let mut fitness = 1e10;
        let mut new_fitness = 1e10;

        let mut parent: Vec<&String> = alphabet.clone();
        parent.shuffle(&mut rng());

        let mut plaintext = substitution_cipher(&parent, crypt, &alphabet);

        (fitness, _) = diagnostics::n_gram_fitness(&plaintext, tetragram_expected, 4);

        while counter < limit {
            let rng1 = rand::random_range(0..26);
            let rng2 = (rng1 + rand::random_range(1..26)) % 26;

            (parent[rng1], parent[rng2]) = (parent[rng2], parent[rng1]);

            //println!("{} {}", rng1, rng2);

            plaintext = substitution_cipher(&parent, crypt, &alphabet);

            (new_fitness, _) = diagnostics::n_gram_fitness(&plaintext, tetragram_expected, 4);
            // println!("{}", new_fitness);

            if new_fitness > fitness + epsilon {
                fitness = new_fitness;
                counter = 0;
                //println!("\nNEW HIGHEST FITNESS FOUND: {}", fitness);
                //println!("KEY: {}", parent.iter().collect::<String>());
            } else {
                (parent[rng1], parent[rng2]) = (parent[rng2], parent[rng1]);
                counter += 1;
            }
        }

        let plaintext = substitution_cipher(&parent, crypt, &alphabet);
        (fitness, _) = diagnostics::n_gram_fitness(&plaintext, tetragram_expected, 4);
        fitness /= n as f64;
        if fitness > tetragram_threshhold {
            attempts_vec.push((
                fitness,
                parent.iter().map(|ch| ch.to_string()).collect(),
                plaintext,
            ));
        }
    }
    attempts_vec
}

pub fn crack_monoalphabetic(
    crypt: &str,
    limit: i32,
    attempts: i32,
    epsilon: f64,
    tetragram_threshhold: f64,
    tetragram_expected: &HashMap<String, f64>,
    alphabet: Vec<&String>,
    output_dir: &Path,
) {
    let attempts_vec = stochastic_hill_climbing(
        crypt,
        limit,
        attempts,
        epsilon,
        tetragram_threshhold,
        tetragram_expected,
        alphabet,
    );
    println!(
        "{} successful attempts of {}\n\n",
        attempts_vec.len(),
        attempts
    );
    for (i, (fitness, key, plaintext)) in attempts_vec.iter().enumerate() {
        let mut out: String = String::new();
        let key: &Vec<String> = key;
        let key_str: String = key.iter().map(|ch| (*ch).to_string()).collect();
        out.push_str(&format!(
            "SUBSTITUTION CIPHER WITH KEY {} \nNORMALISED FITNESS {}\n\n",
            { &key_str },
            { fitness }
        ));
        out.push_str(&plaintext);
        println!(
            "\n\nSuccessful Attempt {} (of {})",
            i + 1,
            attempts_vec.len()
        );
        println!("{out}");
        utils::write_to_file(output_dir.join(format!("SUB - {}.txt", key_str)), &out);
    }
}
