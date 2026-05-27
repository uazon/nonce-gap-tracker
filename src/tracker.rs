use std::error::Error;
use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

#[derive(Debug)]
pub enum TrackError {
    Io(io::Error),
    BadJson { line: usize, detail: String },
    MissingField { line: usize, field: &'static str },
    BadNonce { line: usize, raw: String },
}

impl fmt::Display for TrackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TrackError::Io(err) => write!(f, "io error: {err}"),
            TrackError::BadJson { line, detail } => write!(f, "line {line}: {detail}"),
            TrackError::MissingField { line, field } => write!(f, "line {line}: missing field {field}"),
            TrackError::BadNonce { line, raw } => write!(f, "line {line}: bad nonce {raw:?}"),
        }
    }
}

impl Error for TrackError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            TrackError::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for TrackError {
    fn from(err: io::Error) -> Self {
        TrackError::Io(err)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tx {
    pub address: String,
    pub nonce: u64,
}

pub fn parse_line(raw: &str, line: usize) -> Result<Tx, TrackError> {
    if !raw.trim_start().starts_with('{') {
        return Err(TrackError::BadJson {
            line,
            detail: "expected object".to_string(),
        });
    }
    let address = json_string_field(raw, "address")
        .ok_or(TrackError::MissingField { line, field: "address" })?;
    let nonce_raw = json_u64_field(raw, "nonce")
        .ok_or(TrackError::MissingField { line, field: "nonce" })?;
    let nonce = nonce_raw
        .parse::<u64>()
        .map_err(|_| TrackError::BadNonce { line, raw: nonce_raw })?;
    Ok(Tx { address, nonce })
}

fn after_key<'a>(input: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("{}{}{}", '"', key, '"');
    let start = input.find(&needle)? + needle.len();
    let tail = &input[start..];
    let colon = tail.find(':')?;
    Some(&tail[colon + 1..])
}

fn json_string_field(input: &str, key: &str) -> Option<String> {
    let tail = after_key(input, key)?.trim_start();
    if !tail.starts_with('"') {
        return None;
    }
    let mut out = String::new();
    let mut escaped = false;
    for ch in tail[1..].chars() {
        if escaped {
            out.push(match ch {
                'n' => '\n',
                't' => '\t',
                'r' => '\r',
                '"' => '"',
                '\\' => '\\',
                other => other,
            });
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            return Some(out);
        } else {
            out.push(ch);
        }
    }
    None
}

fn json_u64_field(input: &str, key: &str) -> Option<String> {
    let tail = after_key(input, key)?.trim_start();
    let digits: String = tail
        .chars()
        .take_while(|ch| ch.is_ascii_digit())
        .collect();
    if digits.is_empty() {
        None
    } else {
        Some(digits)
    }
}

pub fn read_jsonl(path: &Path) -> Result<Vec<Tx>, TrackError> {
    let text = fs::read_to_string(path)?;
    let mut txs = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        txs.push(parse_line(trimmed, idx + 1)?);
    }
    Ok(txs)
}

pub fn gaps_for(txs: &[Tx], address: &str) -> Vec<u64> {
    let mut seen: Vec<u64> = txs
        .iter()
        .filter(|tx| tx.address.eq_ignore_ascii_case(address))
        .map(|tx| tx.nonce)
        .collect();
    seen.sort_unstable();
    seen.dedup();
    if seen.is_empty() {
        return Vec::new();
    }
    let mut missing = Vec::new();
    let mut cursor = 0u64;
    for nonce in seen {
        while cursor < nonce {
            missing.push(cursor);
            cursor += 1;
        }
        cursor = nonce.saturating_add(1);
    }
    missing
}

pub fn last_nonce(txs: &[Tx], address: &str) -> Option<u64> {
    txs.iter()
        .filter(|tx| tx.address.eq_ignore_ascii_case(address))
        .map(|tx| tx.nonce)
        .max()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_flat_object() {
        let tx = parse_line(r#"{"address":"0xabc","nonce":7}"#, 1).unwrap();
        assert_eq!(tx.address, "0xabc");
        assert_eq!(tx.nonce, 7);
    }

    #[test]
    fn rejects_missing_nonce() {
        let err = parse_line(r#"{"address":"0xabc"}"#, 2).unwrap_err();
        assert!(matches!(
            err,
            TrackError::MissingField { line: 2, field: "nonce" }
        ));
    }

    #[test]
    fn flags_leading_and_middle_gaps() {
        let txs = vec![
            Tx { address: "0xabc".into(), nonce: 2 },
            Tx { address: "0xabc".into(), nonce: 4 },
            Tx { address: "0xdef".into(), nonce: 0 },
        ];
        assert_eq!(gaps_for(&txs, "0xabc"), vec![0, 1, 3]);
    }

    #[test]
    fn ignores_duplicates_and_other_accounts() {
        let txs = vec![
            Tx { address: "0xabc".into(), nonce: 0 },
            Tx { address: "0xabc".into(), nonce: 0 },
            Tx { address: "0xabc".into(), nonce: 2 },
            Tx { address: "0xdef".into(), nonce: 9 },
        ];
        assert_eq!(gaps_for(&txs, "0xABC"), vec![1]);
        assert_eq!(last_nonce(&txs, "0xabc"), Some(2));
    }
}
