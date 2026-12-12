use nalgebra::DVector;
use std::collections::HashMap;

pub fn find_n_grams(input: &str, n: usize) -> HashMap<String, f64> {
    let mut n_gram_hash: HashMap<String, f64> = HashMap::new();
    let mut start_window = 0;
    let letter_split: String = input.split_whitespace().collect();
    let letter_split: Vec<&str> = letter_split.split("").collect();

    while start_window + n <= letter_split.len() {
        let n_gram = letter_split[start_window..start_window + n].join("");
        let count = n_gram_hash.entry(n_gram).or_insert(0.0);
        *count += 1.0;
        start_window += 1;
    }

    // for some reason getting n-grams with one less n than expected so filter them out
    n_gram_hash.retain(|n_gram, _| n_gram.len() == n);

    let total_grams = n_gram_hash.values().sum::<f64>();

    n_gram_hash
        .iter_mut()
        .for_each(|(_, count)| *count = ((*count / total_grams) + 0.000001).log10());

    n_gram_hash
}

// NOTE THAT THIS VARIES DEPENDING ON THE SIZE OF THE INPUT
// TO FIND HOW GOOD THE INPUT IS PER UNIT OF TEXT, DIVIDE BY N, WHERE N = TOTAL N-GRAMS IN TEXT
// THIS FUNCTION PROVIDE N AS THE SECOND RETURN VALUE
pub fn n_gram_fitness(given: &str, expected: &HashMap<String, f64>, n: usize) -> (f64, usize) {
    let mut start_window = 0;
    let given = given.split_whitespace().collect::<String>();
    let mut fitness = 0.0;

    while start_window + n <= given.len() {
        let n_gram = &given[start_window..start_window + n];
        fitness += expected.get(n_gram).unwrap_or(&-10.0);
        start_window += 1;
    }
    (fitness, given.len() + 1 - n)
}

pub fn IoC(crypt: &str, block_size: usize) -> f64 {
    let crypt: String = crypt.split_whitespace().collect();
    let N = crypt.len() / block_size;
    if N <= 1 {
        return 0.0;
    }
    let mut normalising_k: f64 = 26 as f64 / ((N * (N - 1)) as f64);
    // Cannot do 26^block_size as overflows so have to do it mannually.
    for _ in 1..block_size {
        normalising_k *= 26.0;
    }
    let mut ioc = 0.0;
    let mut unique_blocks: HashMap<&str, usize> = HashMap::new();
    let mut start_value = 0;

    while start_value + block_size <= crypt.len() {
        let block = &crypt[start_value..start_value + block_size];
        let count = unique_blocks.entry(block).or_insert(0);
        *count += 1;
        start_value += block_size;
    }

    for block in unique_blocks.values() {
        let n_i = block;
        ioc += (n_i * (n_i - 1)) as f64;
    }

    ioc * normalising_k
}

pub fn coset_IoC(crypt: &str, block_size: usize, period: usize) -> f64 {
    let crypt: Vec<char> = crypt
        .split_whitespace()
        .collect::<String>()
        .chars()
        .collect();

    // make period 'mini crypts' which all then run IoC
    let mut mini_crypts: Vec<String> = vec![String::new(); period];
    for (i, &ch) in crypt.iter().enumerate() {
        mini_crypts[(i / block_size) % period].push(ch);
    }

    let total: f64 = mini_crypts
        .iter()
        .map(|element| IoC(element, block_size))
        .sum();

    total / (period as f64)
}

pub fn chi_squared(observed: &Vec<f64>, expected: &Vec<f64>) -> f64 {
    let mut chi_squared = 0.0;
    for (o, e) in observed.iter().zip(expected.iter()) {
        chi_squared += ((*o as f64 - *e).powi(2)) / *e;
    }
    chi_squared
}
