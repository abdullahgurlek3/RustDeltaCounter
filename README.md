# RustDeltaCounter

High-performance, low-network distributed **G-Counter** (grow-only counter) written in Rust. Combines a **Delta-State CRDT**, lock-free `AtomicU64` local batching, compact binary UDP gossip, dynamic peer discovery, and a zero-allocation binary TCP socket for Java, Python, Go, or any other client.

> [!WARNING]
> **Experimental / Use at Your Own Risk:** This project is not thoroughly tested or battle-hardened for production workloads. Because it relies on eventual-consistency UDP gossip and 1 s periodic disk snapshots (`SNAPSHOT_PATH`), crashes, restarts, or network partitions can cause data loss (including recent un-gossiped or un-flushed increments). Provided **"as is"** with no warranty—the authors take **no responsibility** for any data loss or inaccuracies.

---

## Architecture & How It Works

1. **Hot Write Path (`LocalCounter`)**: Incoming increments hit a lock-free `AtomicU64` (`Ordering::Relaxed`) with zero heap allocations and zero network calls.
2. **Event-Driven Batching (`CounterNode`)**: `increment()` wakes the sync loop via `tokio::sync::Notify`, which sleeps for `TICK_MS` (default `50 ms`) to batch all concurrent writes into a single `Delta`.
3. **Delta-State CRDT (`GCounter`)**: Tracks `{NodeId -> u64}` plus a dirty set. Only modified entries are encoded with `postcard` (varint binary) and sent over UDP (`0x01`) to 2 random peers. Merging uses `max(local, incoming)`, which is associative, commutative, and idempotent—so dropped, duplicated, or out-of-order UDP packets are safe.
4. **Anti-Entropy & Restart Recovery**: Every `1 s`, nodes gossip `full_state()` (with `MissedTickBehavior::Skip`) so restarted or newly joined nodes automatically recover the cluster count.
5. **Dynamic Peer Discovery (`0x02`)**: Nodes accept new peers at runtime via incoming packet source addresses and periodic `0x02` peer-list gossip—no central seed or cluster restart required.
6. **Zero-Allocation Binary TCP Server**: Local/remote apps connect over persistent TCP (`:7001`) using a 9-byte stack buffer (`[u8; 9]`)—no JSON, no text parsing, no per-request allocations.

---

## Comparison with Other Libraries & Systems

| Project / Approach | Consistency | Network Transport | Write Latency | App Socket (Java/Python) | Best For |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **RustDeltaCounter** | Eventual (Delta-CRDT) | Built-in UDP gossip + dynamic peers | **Nanoseconds** (local atomic) | **Built-in 1B/9B binary TCP** | Ready-to-run distributed counter across polyglot apps |
| **[rust-crdt](https://github.com/rust-crdt/rust-crdt)** / **[crdt-kit](https://github.com/crdt-kit/crdt-kit)** / **[crdt-trait](https://github.com/bryanmehall/crdt-trait)** | Eventual (CRDT) | None (in-memory only) | Nanoseconds | None (Rust library only) | Embedding CRDT data structures inside your own Rust network layer |
| **[gwyh](https://github.com/brndnmtthws/gwyh)** / **[gossipod](https://github.com/omid/gossipod)** | Eventual (Gossip/SWIM) | UDP / SWIM membership | N/A (transport only) | None | Custom cluster membership & generic byte dissemination |
| **Raft** (`openraft`, `raft-rs`) | **Strong (Linearizable)** | TCP/gRPC (quorum RTT) | Milliseconds (1+ RTT) | Custom | Strict global ordering, distributed locks, financial balances |
| **Redis `INCR`** | Strong (Single Primary) | TCP (1 RTT per op) | ~0.1–1 ms (network RTT) | Redis clients | Centralized in-memory counters when single-region RTT is acceptable |

### Benchmark Results (1,000,000 ops, `--release`)

Reproduce with `cargo run --release --example bench_rivals`:

| Library | Single-Thread (1M ops) | 4-Thread Concurrent (1M ops) |
| :--- | :--- | :--- |
| **RustDeltaCounter** (`LocalCounter` lock-free) | **1.80 ms (1.80 ns/op)** | **7.64 ms (7.64 ns/op)** |
| **rust-crdt** (`crdts` + `Arc<Mutex>`) | 2.30 ms (2.30 ns/op) | 18.18 ms (18.18 ns/op) |
| **crdt-kit** (`GCounter` + `Arc<Mutex>`) | 2.28 ms (2.28 ns/op) | 19.22 ms (19.22 ns/op) |

---

## Quick Start

```bash
# Run unit + 3-node convergence tests
cargo test

# Run 300k-op benchmark (reports write time, convergence time, and total UDP bytes)
cargo run --bin load_driver

# Run 3-node decentralized Docker cluster (DEBUG=1 enabled)
docker compose up --build -d
```

## Join a New Node Dynamically

Any new node can join the running cluster by pointing `PEERS` at one or more live nodes:

```bash
docker run --rm --network rustdeltacounter_default \
  -e NODE_ID=4 -e PEERS="node2:7000,node3:7000" -e DEBUG=1 \
  -p 7004:7001 rustdeltacounter-node1
```

---

## Binary TCP Protocol (`:7001`)

| Opcode | Byte Mapping (Request) | Size | Response | Action |
| :--- | :--- | :--- | :--- | :--- |
| `0x01` | `[0]=0x01` | 1 B | — | Increment default key `0` by `1` |
| `0x02` | `[0]=0x02`, `[1..9]=amount (u64 LE)` | 9 B | — | Increment default key `0` by `amount` |
| `0x00` | `[0]=0x00` | 1 B | `[0..8]=total (u64 LE)` | Read total for key `0` |
| `0x11` | `[0]=0x11`, `[1..9]=key (u64 LE)` | 9 B | — | Increment `key` by `1` |
| `0x12` | `[0]=0x12`, `[1..9]=key (u64 LE)`, `[9..17]=amount (u64 LE)` | 17 B | — | Increment `key` by `amount` |
| `0x10` | `[0]=0x10`, `[1..9]=key (u64 LE)` | 9 B | `[0..8]=total (u64 LE)` | Read total for `key` |

### UDP Gossip Byte Mapping (`:7000`)

| Tag | Byte Mapping | Payload |
| :--- | :--- | :--- |
| `0x01` | `[0]=0x01`, `[1..]=postcard(KeyDelta)` | Changed `(KeyId, Vec<(NodeId, u64)>)` entries |
| `0x02` | `[0]=0x02`, `[1..]=postcard(Vec<SocketAddr>)` | Known peer addresses for discovery |

```bash
java examples/Client.java 127.0.0.1 7001
python3 examples/client.py 127.0.0.1 7004
go run examples/client.go 127.0.0.1:7001
node examples/client.mjs 127.0.0.1 7002
cargo run --example client -- 127.0.0.1:7003
```

---

## Environment Variables

| Variable | Default | Description |
| :--- | :--- | :--- |
| `NODE_ID` | `1` | Unique `u64` identifier for this node in the `GCounter` |
| `UDP_ADDR` | `0.0.0.0:7000` | UDP bind address for cluster gossip |
| `TCP_ADDR` | `0.0.0.0:7001` | Binary TCP bind address for app clients |
| `PEERS` | `""` | Comma-separated peer `host:port` list (retried at boot for Docker DNS) |
| `TICK_MS` | `50` | Write batching debounce window in milliseconds |
| `SNAPSHOT_PATH` | unset | Optional path for atomic binary snapshots (e.g. `/data/counter.snap`) |
| `DEBUG` | unset | Set to `1` or `true` to enable `[node]` and `[tcp]` logs |
