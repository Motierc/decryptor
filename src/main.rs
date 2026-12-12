mod data_prep;
mod diagnostics;
mod encryption;
mod monoalphabetic;
mod utils;

use std::collections::HashMap;
use std::fs::DirEntry;
use std::path::PathBuf;
use std::vec;
use std::{fs::read_dir, fs::read_to_string, println};

fn solution_handler(decrypt: &String, cost: f32, tool: &str) {
    println!("Possible solution found using: {}!", tool);
    println!("Cost of solution: {}", cost);
    println!("Decrypted text: \n{}\n", decrypt);
}

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let data_dir = root.join("data");
    let crypt_dir = root.join("crypts").join("current");
    let decrypt_dir = root.join("decrypts").join("current");

    let tetragram_threshhold: f64 = -5.0;

    let ioc_threshhold: f64 = 0.7;
    let n_grams = [4];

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

    let crypt = processed_crypts[0].clone();

    //println!("{:?}", crypt);

    //let c = monoalphabetic::substitution_cipher(
    //    "tuvwxyzabcdefghijklmnopqrs"
    //        .to_lowercase()
    //        .chars()
    //        .collect(),
    //    &crypt,
    //);

    //println!("{}", c);

    //println!("{:?}", c);

    //println!("{:?}", expected.len());
    //println!("{:?}", diagnostics::n_gram_fitness(&crypt, &expected[0], 4));

    monoalphabetic::stochastic_hill_climbing(
        &crypt,
        &expected[0],
        3_000,
        5,
        &decrypt_dir.join("monoalphabetic"),
    );

    //data_prep::prepare_all_data().expect("Don't error :(");
    //println!("{:?}", diagnostics::coset_IoC(&processed_crypts[0], 1, 2));
    //for crypt in processed_crypts {
    //    let (raw_fitness, n) = diagnostics::n_gram_fitness(&crypt, &expected[0], 4);
    //    println!("{}", raw_fitness / (n as f64));
    //    println!("{}", diagnostics::IoC(&crypt, 2));
    //}
    //for crypt in processed_crypts {
    //    println!("\nCRYPT STARTED");
    //    let mut vals: Vec<f64> = Vec::new();
    //    let desired = iocs[0];
    //    for n in 1..17 {
    //        let val = (diagnostics::coset_IoC(&crypt, 1, n) - desired).abs();
    //        vals.push(val);
    //        println!("{}: {}", n, val)
    //    }
    //    let avg = vals.iter().sum::<f64>() as f64 / vals.len() as f64;
    //    let mut good_n = 0;
    //    let mut searching = true;
    //    for (i, val) in vals.iter().enumerate() {
    //        if val < &(ioc_threshhold * avg) && searching {
    //            searching = false;
    //            good_n = i + 1;
    //        }
    //    }
    //    if good_n == 0 {
    //        let mut best = 100000000.0;
    //        for (i, val) in vals.iter().enumerate() {
    //            if val < &best {
    //                best = val.clone();
    //                good_n = i + 1;
    //            }
    //        }
    //    }
    //    println!(
    //        "Smallest acceptable IoC has value  with n of {}",
    //        //diagnostics::coset_IoC(&crypt, 1, good_n),
    //        good_n
    //    )
    //}

    println!("ENDED DECRYPTOR");
}
