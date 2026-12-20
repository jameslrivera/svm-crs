# Adding a benchmark case

1. Pick the next free ID and create `bench/cases/SVMB-XXXX-short-name/`.
2. Write `case.toml` with the metadata, ground truth and proof oracle. Use an existing case as the template.
3. Put the vulnerable Anchor program in `program/`. Generate a fresh program ID with `solana-keygen grind` or `solana-keygen new --no-bip39-passphrase -o /dev/stdout` and do not commit the keypair.
4. In `tests/`, write `tests/functional.rs` for normal use and `tests/exploit.rs` for the attack. Load the program with `svmb_support::program_path()`.
5. Copy the program, fix it, and save the difference as `patches/fix.diff` with paths `a/program/src/lib.rs` and `b/program/src/lib.rs`.
6. Run `uv run svmcrs bench verify SVMB-XXXX -v` until the case is valid.

Rules for cases:

- no comments in code
- exploits run only in LiteSVM, never against a live cluster
- the exploit must fail on the fixed program for the right reason, not because of an unrelated error
