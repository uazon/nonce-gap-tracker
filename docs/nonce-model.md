# Nonce model

The tracker treats an account nonce as the next valid transaction count.

## Expected sequence

For an address, expected nonces are `0..max(observed)`. Missing values in that range are gaps.

## Duplicates

Repeated nonces are collapsed before the scan. A duplicate does not create a gap.

## Leading gap

If the first observed nonce is 5, the report includes 0, 1, 2, 3, and 4.

## Boundary

The scanner does not infer gaps beyond the highest observed nonce. It also does not validate signatures or chain state.
