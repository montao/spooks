use std::collections::HashSet;
use std::error::Error;
use std::io::{self, Write};
use std::{env, process};

use getopts::Options;
use rand::seq::SliceRandom;

const DEFAULT_WORD_COUNT: usize = 5;
const SPOOK_LINES: &str = include_str!("spook.lines");

fn word_list() -> Vec<&'static str> {
    let mut seen = HashSet::new();
    SPOOK_LINES
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        // Keep the first spelling of repeated entries, including case variants.
        .filter(|line| seen.insert(line.to_lowercase()))
        .collect()
}

fn random_words<R: rand::Rng + ?Sized>(
    rng: &mut R,
    word_count: usize,
) -> Result<Vec<&'static str>, &'static str> {
    let words = word_list();
    if words.is_empty() {
        return Err("spook word list is empty");
    }

    if word_count > words.len() {
        return Err("not enough distinct words in spook word list");
    }

    Ok(words.choose_multiple(rng, word_count).copied().collect())
}

fn spook(mut output: impl Write) -> io::Result<()> {
    let mut rng = rand::thread_rng();
    let words = random_words(&mut rng, DEFAULT_WORD_COUNT)
        .map_err(|message| io::Error::new(io::ErrorKind::InvalidData, message))?;

    writeln!(output, "{}", words.join(" "))?;
    Ok(())
}

fn print_usage(program: &str, opts: &Options) {
    let brief = format!("Usage: {}", program);
    print!("{}", opts.usage(&brief));
}

fn print_version() {
    println!("Version: {}", env!("CARGO_PKG_VERSION"));
}

fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    let program = args.first().map(String::as_str).unwrap_or("spooks");

    let mut opts = Options::new();
    opts.optflag("h", "help", "print this help menu");
    opts.optflag("v", "version", "print the version");

    let matches = opts.parse(&args[1..])?;

    if matches.opt_present("h") {
        print_usage(program, &opts);
        return Ok(());
    }

    if matches.opt_present("v") {
        print_version();
        return Ok(());
    }

    spook(io::stdout())?;
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("spooks: {}", error);
        process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{SeedableRng, rngs::StdRng};

    #[test]
    fn word_list_is_not_empty_or_padded() {
        let words = word_list();

        assert!(!words.is_empty());
        assert!(words.iter().all(|word| !word.is_empty()));
        assert!(words.iter().all(|word| *word == word.trim()));
    }

    #[test]
    fn random_words_can_draw_every_distinct_entry_once() {
        let mut rng = StdRng::seed_from_u64(42);
        let expected: HashSet<_> = SPOOK_LINES
            .lines()
            .map(str::trim)
            .filter(|word| !word.is_empty())
            .map(str::to_lowercase)
            .collect();
        assert_eq!(word_list().len(), expected.len());
        let words = random_words(&mut rng, expected.len()).unwrap();
        let actual: HashSet<_> = words.iter().map(|word| word.to_lowercase()).collect();

        assert_eq!(words.len(), expected.len());
        assert_eq!(actual.len(), expected.len());
        assert_eq!(actual, expected);
    }

    #[test]
    fn random_words_rejects_more_than_the_distinct_entries() {
        let mut rng = StdRng::seed_from_u64(42);
        let count = word_list().len();
        assert!(random_words(&mut rng, count + 1).is_err());
        assert!(random_words(&mut rng, 0).unwrap().is_empty());
    }

    #[test]
    fn random_words_uses_requested_count() {
        let mut rng = StdRng::seed_from_u64(42);
        let words = random_words(&mut rng, DEFAULT_WORD_COUNT).unwrap();

        assert_eq!(DEFAULT_WORD_COUNT, words.len());
        let available = word_list();
        assert!(words.iter().all(|word| available.contains(word)));
    }
}
