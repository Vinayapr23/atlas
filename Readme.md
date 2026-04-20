# Atlas Observer

A decentralized network oracle for Solana. Observers crawl the cluster, probe validator TPU endpoints over QUIC, and attest their latency measurements on chain.

## What it does

1. **Discovery** — joins Solana gossip to learn every validator's TPU address.
2. **Measurement** — opens a QUIC connection to each TPU and records the handshake latency.
3. **Attestation** — submits the measurement on chain, signed by the observer's keypair - TBD

## Setup

```bash
# Generate observer identity
solana-keygen new --no-bip39-passphrase -o observer-keypair.json

# Build and run
RUST_LOG=info cargo run --release
```

## Requirements

- Rust (stable)
- A machine with unfiltered outbound and inbound UDP on port 8100
- An observer keypair at `./observer-keypair.json`


## Project layout

```
src/
├── main.rs      Entry point, orchestrates discovery → probe → attest
├── gossip.rs    Solana gossip spy, returns validator identities
├── quic.rs      QUIC probe, measures handshake RTT
└── oracle.rs    On-chain attestation submission (stub)
```
