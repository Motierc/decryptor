mod data_prep;
mod diagnostics;
mod monoalphabetic;
mod periodic;
mod utils;

use std::collections::HashMap;
use std::fs::DirEntry;
use std::path::PathBuf;
use std::{fs::read_dir, println};

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let data_dir = root.join("data");
    let crypt_dir = root.join("crypts").join("current");
    let decrypt_dir = root.join("decrypts").join("current");

    let tetragram_threshhhold = -5.0;
    let ioc_threshhold = 0.7;
    let n_grams = [4];
    let depth_limit_hill_climb = 12_500;
    let attempts_hill_climb = 5;
    let epsilon_hill_climb = 0.005;

    let crypt_paths: Vec<DirEntry> = read_dir(&crypt_dir)
        .expect("Could not access crypt path")
        .map(|a| a.expect("Could not read this crypt path"))
        .collect();
    let unprocessed_crypts: Vec<String> = crypt_paths
        .iter()
        .map(|entry| utils::read_from_file(entry.path()))
        .collect();
    let processed_crypts: Vec<String> = unprocessed_crypts
        .iter()
        .map(|crypt| utils::clean_text(crypt.lines().collect()))
        .collect();
    let crypt_names: Vec<String> = crypt_paths
        .iter()
        .map(|entry| {
            entry
                .file_name()
                .into_string()
                .expect("Could not convert OsString to String")
        })
        .collect();

    println!("{:?}", crypt_names);

    let mut expected: Vec<HashMap<String, f64>> = Vec::new();

    for n in n_grams {
        let n_gram_path = data_dir
            .join("n_gram_tables")
            .join(format!("{n}-grams.txt"));
        let lines = utils::read_from_file(n_gram_path);
        let mut map: HashMap<String, f64> = HashMap::new();

        for line in lines.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            let n_gram = parts[0];
            let count: f64 = parts[1].parse().expect("Failed to parse count as f64");
            map.insert(n_gram.to_string(), count);
        }
        expected.push(map);
    }

    let mut iocs: Vec<f64> = Vec::new();
    let lines = utils::read_from_file(data_dir.join("ioc.txt"));
    for line in lines.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        let val: f64 = parts[1].parse().expect("Failed to parse count as f64");
        iocs.push(val);
    }

    let alphabet_string: Vec<String> = "abcdefghijklmnopqrstuvwxyz"
        .chars()
        .map(|ch| ch.to_string())
        .collect();
    let alphabet: Vec<&String> = alphabet_string.iter().collect();

    let crypt = processed_crypts[0].clone();

    println!("{crypt}");

    println!(
        "\n\nPERFORMING MONOALPHABETIC DECIPHERMENT USING STOCHASTIC HILL CLIMBING (THIS MAY TAKE A WHILE).\n"
    );

    monoalphabetic::crack_monoalphabetic(
        &crypt,
        depth_limit_hill_climb,
        attempts_hill_climb,
        epsilon_hill_climb,
        tetragram_threshhhold,
        &expected[0],
        alphabet.clone(),
        &decrypt_dir.join("monoalphabetic"),
    );

    println!(
        "\n\nPERFORMING POLYALPHABETIC PERIOD CIPHER DECIPHERMENT USING IoC FOLLOWED BY STOCHASTIC HILL CLIMBING (THIS MAY TAKE A WHILE).\n"
    );

    periodic::crack_periodic(
        &crypt,
        &alphabet,
        &iocs,
        ioc_threshhold,
        17,
        &expected[0],
        epsilon_hill_climb,
        &decrypt_dir.join("periodic"),
    );

    // ---
    //let raw_keys = [
    //    "qwertyuiopasdfghjklzxcvbnm",
    //    "zxcvbnmasdfghjklqwertyuiop",
    //    "mnbvcxzlkjhgfdsapoiuytrewq",
    //    "phqgiumeaylnofdxjkrcvstzwb",
    //];
    //let owned: Vec<Vec<String>> = raw_keys
    //    .iter()
    //    .map(|key| key.chars().map(|c| c.to_string()).collect())
    //    .collect();
    //let key_refs: Vec<Vec<&String>> = owned.iter().map(|row| row.iter().collect()).collect();

    //let c = periodic::general_periodic(&crypt, &key_refs, &alphabet);

    //println!("{c}");
    //data_prep::prepare_all_data().expect("Don't error :(");
    // ---
    println!("ENDED DECRYPTOR");
    while 1 == 1 {}
}
