mod tracker;

use std::env;
use std::path::PathBuf;
use std::process;

use tracker::{gaps_for, last_nonce, read_jsonl};

fn usage() -> &'static str {
    "usage: nonces <txs.jsonl> --address 0xabc"
}

fn main() {
    let code = match run() {
        Ok(code) => code,
        Err(message) => {
            eprintln!("{message}");
            2
        }
    };
    process::exit(code);
}

fn run() -> Result<i32, String> {
    let mut file = None;
    let mut address = None;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--address" => {
                let value = args.next().ok_or_else(|| {
                    format!("missing value for --address\n{}", usage())
                })?;
                address = Some(value);
            }
            "-h" | "--help" => {
                println!("{}", usage());
                return Ok(0);
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown flag {other}\n{}", usage()));
            }
            other => {
                if file.is_some() {
                    return Err(format!("unexpected extra path {other}\n{}", usage()));
                }
                file = Some(PathBuf::from(other));
            }
        }
    }
    let file = file.ok_or_else(|| format!("missing log path\n{}", usage()))?;
    let address = address.ok_or_else(|| format!("missing --address\n{}", usage()))?;
    let txs = read_jsonl(&file).map_err(|err| format!("read {}: {err}", file.display()))?;
    let gaps = gaps_for(&txs, &address);
    match last_nonce(&txs, &address) {
        None => {
            println!("no nonces for {address}");
            Ok(0)
        }
        Some(last) if gaps.is_empty() => {
            println!("ok {address} last={last}");
            Ok(0)
        }
        Some(last) => {
            println!("gap {address} last={last} missing={}", join_u64(&gaps));
            Ok(1)
        }
    }
}

fn join_u64(values: &[u64]) -> String {
    let mut out = String::new();
    for (idx, value) in values.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push_str(&value.to_string());
    }
    out
}
