# nonce-gap-tracker

Track sequential account nonces from a JSONL transaction log and flag missing values.

## Quick start

```sh
git clone https://github.com/uazon/nonce-gap-tracker
cd nonce-gap-tracker
cargo run --quiet -- samples/txs.jsonl --address 0xabc
```

Sample output:

```text
gap 0xabc last=4 missing=2
```

For a release build:

```sh
cargo build --release
./target/release/nonces samples/txs.jsonl --address 0xabc
```

## Input format

One JSON object per line. The parser reads the flat string field `address` and the integer field `nonce`.

```json
{"address":"0xabc","nonce":0}
{"address":"0xabc","nonce":1}
{"address":"0xabc","nonce":3}
{"address":"0xdef","nonce":0}
```

Blank lines are ignored. Addresses are matched case-insensitively. Nonces must fit in a u64.

## How it works

1. Read the log line by line and build a `Tx { address, nonce }` for each object.
2. Filter to the requested address and sort the observed nonces.
3. Remove duplicates.
4. Walk from 0 to the highest observed nonce and collect every missing value.

A missing leading range is reported, so an account whose first seen nonce is 5 shows gaps 0 through 4.

## Output and exit codes

- `ok <address> last=<n>`: no gaps found. Exit code 0.
- `gap <address> last=<n> missing=<list>`: gaps found. Exit code 1.
- Parse or IO failure: message on stderr. Exit code 2.

The missing list is comma separated and capped only by the nonce range in the input.

## Development

```sh
cargo check --all-targets
cargo test
cargo fmt --check
```

Unit tests live beside the tracker module and cover parsing, duplicates, leading gaps, and address filtering.

## Limits

The parser is intentionally small. It expects flat JSON objects and does not decode escaped keys or nested fields.
For production ingestion, validate the source log before piping it through this tool.

## License

MIT. See LICENSE.
