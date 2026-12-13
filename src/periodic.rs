use rand::{rng, seq::SliceRandom};
use std::collections::HashMap;
use std::format;
use std::path::Path;
use std::println;
use std::vec;

use crate::diagnostics;
use crate::monoalphabetic;
use crate::utils;

pub fn general_periodic(
    plaintext: &str,
    keys: &Vec<Vec<&String>>,
    alphabet: &Vec<&String>,
) -> String {
    let period = keys.len();
    let mut out = String::new();
    let mut key_idx = 0usize;

    for ch in plaintext.chars() {
        if ch.is_ascii_alphabetic() {
            let s = ch.to_ascii_lowercase().to_string();
            out.push_str(&monoalphabetic::substitution_cipher(
                &keys[key_idx % period],
                &s,
                alphabet,
            ));
            key_idx += 1;
        } else {
            out.push(ch);
        }
    }
    out
}

fn find_IoC(
    iocs: &Vec<f64>,
    ioc_threshhold: f64,
    crypt: &str,
    endpoint: usize,
) -> (usize, Vec<f64>) {
    let mut vals: Vec<f64> = Vec::new();
    let desired = iocs[0];
    for n in 1..endpoint {
        let val = (diagnostics::coset_IoC(&crypt, 1, n) - desired).abs();
        vals.push(val);
    }
    let avg = vals.iter().sum::<f64>() as f64 / vals.len() as f64;
    let mut good_n = 0;
    let mut searching = true;
    for (i, val) in vals.iter().enumerate() {
        if val < &(ioc_threshhold * avg) && searching {
            searching = false;
            good_n = i + 1;
        }
    }
    if good_n == 0 {
        let mut best = 100000000.0;
        for (i, val) in vals.iter().enumerate() {
            if val < &best {
                best = val.clone();
                good_n = i + 1;
            }
        }
    }
    (good_n, vals)
}

pub fn crack_periodic(
    crypt: &str,
    alphabet: &Vec<&String>,
    iocs: &Vec<f64>,
    ioc_threshhold: f64,
    endpoint: usize,
    tetragram_expected: &HashMap<String, f64>,
    epsilon: f64,
    file_path: &Path,
) {
    let (period, vals) = find_IoC(iocs, ioc_threshhold, crypt, endpoint);
    let big_limit = period.pow(2) * 1_000;
    let little_limit = 1_000;
    let mut big_counter = 0;

    println!("Calculated IoCs: {:?}", vals);
    println!("Best block size found was {}\n", period);

    if period == 0 {
        return;
    }

    // Build a fast lookup table for ASCII lowercase letters ('a'..='z') -> 0..25.
    let mut alpha_idx = [usize::MAX; 26];
    for (idx, sym) in alphabet.iter().enumerate() {
        if let Some(b) = sym.as_bytes().first() {
            if b.is_ascii_lowercase() && idx < 26 {
                alpha_idx[(b - b'a') as usize] = idx;
            }
        }
    }

    // Keep the original ciphertext letters intact so swaps always map from the true ciphertext.
    let cipher_vec: Vec<&str> = crypt
        .split("")
        .filter(|x| !x.is_empty() && *x != " ")
        .collect();

    let mut keys: Vec<Vec<&String>> = (0..period)
        .map(|_| {
            let mut key = alphabet.clone();
            key.shuffle(&mut rand::rng());
            key
        })
        .collect();

    let mut best_keys = keys.clone();
    let mut plain_vec: Vec<&str> = cipher_vec.clone();
    apply_keys(&cipher_vec, &keys, &alpha_idx, period, &mut plain_vec);

    let mut plaintext: String = plain_vec.iter().copied().collect();
    let (mut big_best_fitness, _) = diagnostics::n_gram_fitness(&plaintext, tetragram_expected, 4);
    let mut best_plaintext = plaintext.clone();

    while big_counter < big_limit {
        for i in 0..period {
            let mut key = alphabet.clone();
            key.shuffle(&mut rand::rng());
            keys[i] = key.clone();

            apply_keys(&cipher_vec, &keys, &alpha_idx, period, &mut plain_vec);
            plaintext = plain_vec.iter().copied().collect();
            let (mut little_best_fitness, _) =
                diagnostics::n_gram_fitness(&plaintext, tetragram_expected, 4);

            let mut little_counter = 0;
            while little_counter < little_limit {
                let rng1 = rand::random_range(0..26);
                let rng2 = (rng1 + rand::random_range(1..26)) % 26;
                key.swap(rng1, rng2);
                keys[i] = key.clone();

                apply_keys(&cipher_vec, &keys, &alpha_idx, period, &mut plain_vec);
                plaintext = plain_vec.iter().copied().collect();
                let (new_fitness, _) =
                    diagnostics::n_gram_fitness(&plaintext, tetragram_expected, 4);

                if new_fitness > big_best_fitness + epsilon {
                    big_best_fitness = new_fitness;
                    best_keys = keys.clone();
                    best_plaintext = plaintext.clone();
                    big_counter = 0;
                }

                if new_fitness > little_best_fitness + epsilon {
                    little_best_fitness = new_fitness;
                    little_counter = 0;
                } else {
                    // Revert the candidate swap and restore the prior column key.
                    key.swap(rng1, rng2);
                    keys[i] = key.clone();
                    little_counter += 1;
                }

                big_counter += 1;
                if big_counter >= big_limit {
                    break;
                }
            }

            if big_counter >= big_limit {
                break;
            }
        }
    }
    let fitness = big_best_fitness / (best_plaintext.len() + 3) as f64;

    let mut out = String::new();
    out.push_str(&format!("Normalised Fitness: {}\n", fitness));
    out.push_str(&format!("KEYS: {:?}\n\n", best_keys));
    out.push_str(&format!("{}\n", best_plaintext));
    println!("{out}");
    utils::write_to_file(file_path, &out);
    if fitness < -5.0 {
        println!("FAILED TO DECRYPT PERIODICALLY!")
    }
}

fn apply_keys<'a>(
    cipher_vec: &[&'a str],
    keys: &[Vec<&'a String>],
    alpha_idx: &[usize; 26],
    period: usize,
    plain_vec: &mut [&'a str],
) {
    for (j, &ch) in cipher_vec.iter().enumerate() {
        let col = j % period;
        if let Some(&b) = ch.as_bytes().first() {
            if b.is_ascii_lowercase() {
                let idx = alpha_idx[(b - b'a') as usize];
                if idx < keys[col].len() {
                    plain_vec[j] = keys[col][idx].as_str();
                }
            }
        }
    }
}
