# SVM-CRS

SVM-CRS is a cyber reasoning system for Solana programs. It looks for vulnerabilities in on-chain programs, proves each finding with an exploit that runs in a local SVM, and proposes a patch that is checked against the same exploit and the program's own tests.

This repository also contains **SVM-CRS Bench**, an open benchmark of vulnerable Solana programs with working exploits and validated fixes.

## Status

Early development. The benchmark harness and the first ten cases are in place. The find, prove and patch pipeline is not built yet.

## Scope

SVM-CRS v1 targets Anchor programs and four groups of bugs:

| Group | Classes |
| --- | --- |
| Account checks | missing signer, missing owner, type cosplay, missing relationship, unchecked remaining accounts |
| Cross-program invocation | arbitrary CPI |
| Program derived addresses | non-canonical bump |
| Account lifecycle | duplicate mutable accounts, account revival, reinitialization |

Each case is also tagged with the matching entry in the [OWASP Smart Contract Top 10 (2026)](https://owasp.org/www-project-smart-contract-top-10/).

SVM-CRS is not:

- a tool for EVM or other chains
- a fuzzer or a formal verifier
- a replacement for a manual audit
- something that sends transactions to devnet or mainnet; every exploit runs locally in LiteSVM

## SVM-CRS Bench

| ID | Class | OWASP | Title |
| --- | --- | --- | --- |
| SVMB-0001 | missing-signer-check | SC01 | Vault withdraw checks the authority's address but not its signature |
| SVMB-0002 | missing-owner-check | SC01, SC05 | Treasury withdraw trusts a config account without checking its owner |
| SVMB-0003 | type-cosplay | SC05 | Admin withdraw accepts a user profile in place of the admin config |
| SVMB-0004 | arbitrary-cpi | SC06 | Invoice payout calls a caller-chosen payment program with the vault's signature |
| SVMB-0005 | non-canonical-bump | SC05 | Airdrop claim accepts any bump, so each user can create several claim receipts |
| SVMB-0006 | duplicate-mutable-accounts | SC05 | Point transfer lets the same balance be both sender and receiver |
| SVMB-0007 | account-revival | SC01, SC05 | Ticket redeem drains lamports instead of closing, so the ticket can be redeemed again |
| SVMB-0008 | reinitialization | SC01 | Vault setup can be called again, letting anyone replace the admin |
| SVMB-0009 | missing-relationship-check | SC01, SC05 | Pool withdraw checks the pool authority but not which vault belongs to the pool |
| SVMB-0010 | unchecked-remaining-accounts | SC05 | Withdraw-all trusts deposit records passed in remaining_accounts |

Every case has the same layout:

```
bench/cases/SVMB-XXXX-name/
  case.toml          metadata, ground truth, proof oracle
  program/           the vulnerable Anchor program
  tests/
    tests/functional.rs   expected behaviour
    tests/exploit.rs      the attack
  patches/fix.diff   reference fix
```

A case is valid when:

1. the functional tests pass on the vulnerable program
2. the exploit succeeds on the vulnerable program
3. the functional tests still pass after the fix is applied
4. the exploit fails after the fix is applied

A build failure or a patch that does not apply counts as inconclusive, not as a pass.

## Requirements

- Rust (the toolchain is pinned in `bench/rust-toolchain.toml`)
- Agave / Solana CLI 4.4 or newer, for `cargo build-sbf`
- Python 3.11 or newer and [uv](https://docs.astral.sh/uv/)

## Usage

```
uv sync
uv run svmcrs bench list
uv run svmcrs bench verify
uv run svmcrs bench verify SVMB-0004 -v
```

## Layout

```
bench/     SVM-CRS Bench cases and the shared LiteSVM test support crate
svmcrs/    Python orchestration and CLI
crates/    Rust components of the reasoning system
docs/      documentation
scripts/   developer scripts
```

## License

MIT
