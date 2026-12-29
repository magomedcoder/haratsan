use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use crate::error::{Error, Result};

pub(crate) fn load_dictionary(path: &Path) -> Result<HashMap<String, String>> {
    let file = File::open(path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            Error::MissingFile(path.to_path_buf())
        } else {
            Error::Io(e)
        }
    })?;
    let reader = BufReader::new(file);

    let mut dic = HashMap::new();
    let mut probs: HashMap<String, f64> = HashMap::new();

    for line in reader.lines() {
        let line = line?;
        let mut parts = line.split_whitespace();
        let Some(word) = parts.next() else {
            continue;
        };
        let Some(prob_s) = parts.next() else {
            continue;
        };
        let pron: Vec<&str> = parts.collect();
        if pron.is_empty() {
            continue;
        }
        let pron = pron.join(" ");
        let prob: f64 = prob_s.parse().unwrap_or(0.0);
        let keep = !matches!(probs.get(word), Some(&prev) if prev >= prob);
        if keep {
            probs.insert(word.to_string(), prob);
            dic.insert(word.to_string(), pron);
        }
    }

    Ok(dic)
}
