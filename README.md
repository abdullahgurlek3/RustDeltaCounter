# RustDeltaCounter

High-performance, low-network distributed **G-Counter** using **Delta-State CRDTs**, lock-free local atomics, binary `postcard` UDP gossip, and a zero-allocation binary TCP socket for Java/Python clients.

## Quick Start

```bash
# Run unit + 3-node convergence tests
cargo test

# Run 300k-op benchmark
cargo run --bin load_driver

# Run 3-node Docker cluster with debug logs
docker compose up --build
```

## Binary TCP Protocol (`127.0.0.1:7001`)

| Opcode | Request | Response |
| :--- | :--- | :--- |
| `0x01` | 1 byte (`+1`) | — |
| `0x02` | `0x02` + `u64` LE (9 bytes, `+n`) | — |
| `0x00` | 1 byte (`VAL`) | `u64` LE (8 bytes) |

```bash
java examples/Client.java 127.0.0.1 7001
python3 examples/client.py 127.0.0.1 7002
```
