# nonce-gap-tracker

Track sequential account nonces from a JSONL log and flag gaps.

## Usage

cargo run --quiet -- samples/txs.jsonl --address 0xabc

Sample output:

```text
gap 0xabc last=4 missing=2
```
