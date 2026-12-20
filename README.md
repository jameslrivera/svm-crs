# SVM-CRS

SVM-CRS is a cyber reasoning system for Solana programs. The goal is to find
bugs in Anchor programs, prove them with an exploit that runs locally, and
generate a patch that stops the exploit.

## SVM-CRS Bench

SVM-CRS Bench is a set of small vulnerable Solana programs for measuring how
well a tool finds and fixes bugs. Each case comes with ground truth: the bug,
an exploit, normal tests, and a reference fix. A case is valid when the
exploit works on the vulnerable program and fails after the fix.

The first 10 cases cover account checks, CPI, PDAs, and account lifecycle
bugs. Cases are tagged with the OWASP Smart Contract Top 10.

## Usage

Requires Rust, the Solana CLI (4.4+), and uv.

```
uv sync
uv run svmcrs bench list
uv run svmcrs bench verify
```

Everything runs locally in LiteSVM.

## License

MIT
