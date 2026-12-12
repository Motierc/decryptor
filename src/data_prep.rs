use nalgebra::zero;

use crate::diagnostics;
use crate::utils;
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::println;

fn contextualize_io_error(action: &str, path: &Path, error: io::Error) -> io::Error {
    io::Error::new(
        error.kind(),
        format!("unable to {action} {}: {error}", path.display()),
    )
}

fn prepare_frequency(words: &[&str], frequency_path: &Path) -> io::Result<()> {
    let mut frequency_hash: HashMap<String, usize> = HashMap::new();

    for word in words {
        let count = frequency_hash.entry(word.to_string()).or_insert(0);
        *count += 1;
    }

    let mut frequency_vec: Vec<(String, usize)> = frequency_hash.into_iter().collect();
    frequency_vec.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let mut frequency_output = String::new();
    for (word, count) in frequency_vec {
        frequency_output.push_str(&format!("{} {}\n", word, count));
    }

    println!(
        "Processed frequency of {} unique words in brown.txt",
        frequency_output.lines().count()
    );

    fs::write(frequency_path, frequency_output)
        .map_err(|error| contextualize_io_error("write", frequency_path, error))
}

fn prepare_n_gram(processed_bind: &str, n_gram_path: &Path, n: usize) -> io::Result<()> {
    let n_gram_hash = diagnostics::find_n_grams(processed_bind, n);
    let mut n_gram_vec: Vec<(String, f64)> = n_gram_hash.into_iter().collect();

    n_gram_vec.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then_with(|| a.0.cmp(&b.0)));

    println!(
        "Processed {} unique {}-grams in brown.txt",
        n_gram_vec.len(),
        n
    );

    let mut n_gram_output = String::new();
    for (n_gram, count) in n_gram_vec {
        n_gram_output.push_str(&format!("{} {}\n", n_gram, count));
    }

    fs::write(n_gram_path, n_gram_output)
        .map_err(|error| contextualize_io_error("write", n_gram_path, error))
}

pub fn prepare_all_data() -> io::Result<()> {
    let data_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data");
    let brown_path = data_dir.join("brown.txt");
    let processed_path = data_dir.join("processed_brown.txt");
    let frequency_path = data_dir.join("frequency_brown.txt");
    let n_gram_dir = data_dir.join("n_gram_tables");
    let ioc_path = data_dir.join("ioc.txt");

    let n_grams_to_prepare = [];
    let iocs_to_calculate = 1..17;

    let brown_bind = fs::read_to_string(&brown_path)
        .map_err(|error| contextualize_io_error("read", &brown_path, error))?;
    let processed_brown = utils::clean_text(brown_bind.lines().collect());

    fs::write(&processed_path, &processed_brown)
        .map_err(|error| contextualize_io_error("write", &processed_path, error))?;

    let words: Vec<&str> = processed_brown.split_whitespace().collect();
    prepare_frequency(&words, &frequency_path)?;
    fs::create_dir_all(&n_gram_dir)
        .map_err(|error| contextualize_io_error("create directory", &n_gram_dir, error))?;

    for n in n_grams_to_prepare {
        let n_gram_path = n_gram_dir.join(format!("{n}-grams.txt"));
        prepare_n_gram(&processed_brown, &n_gram_path, n)?;
    }

    let mut iocs: Vec<f64> = Vec::new();
    println!("HELLO");
    for ioc in iocs_to_calculate.clone() {
        iocs.push(diagnostics::IoC(&processed_brown, ioc));
        println!("Calulated IoC {}", ioc)
    }

    let mut ioc_output = String::new();
    for n in iocs_to_calculate {
        ioc_output.push_str(&format!("{} {}\n", n, iocs[n - 1]));
    }
    fs::write(ioc_path, ioc_output).expect("IOC WRITE FAILED");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::contextualize_io_error;
    use std::io;
    use std::path::Path;

    #[test]
    fn io_error_preserves_kind_and_adds_operation_and_path() {
        let error = contextualize_io_error(
            "read",
            Path::new("data/brown.txt"),
            io::Error::new(io::ErrorKind::NotFound, "missing file"),
        );

        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert_eq!(
            error.to_string(),
            "unable to read data/brown.txt: missing file"
        );
    }
}
