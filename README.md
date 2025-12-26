# Raft-KV: Raft + TLA+ Verified

Rust Raft with log compaction, snapshots, dynamic reconfiguration, and a linearizable KV service. Safety/liveness is modeled and checked in TLA+.

## Architecture

```
          +------------------+
          |      Clients     |
          +---------+--------+
                    |
          +---------v--------+
          |    KV Server     |  (applies committed commands)
          +---------+--------+
                    |
          +---------v--------+
          |      Raft        |  (leader election, log replication)
          +----+----+----+---+
               |    |    |
     +---------v+  +v----+v---------+
     | Storage  |  | Transport | ...|  (pluggable log store, RPC)
     +----------+  +-----------+-----+
```

## Quick Start (macOS)

### Prerequisites
- Rust toolchain: `brew install rustup` then `rustup-init` (or `curl https://sh.rustup.rs -sSf | sh`)
- TLA+ Toolbox or TLC: `brew install tla-plus-toolbox` (Toolbox) or `brew install tla-plus` (TLC)

### Build & Run
```bash
cd raft-kv
cargo build
cargo run -- --cluster localhost:7001,localhost:7002,localhost:7003 --node-id 1
```

### Run Tests
```bash
cd raft-kv
cargo test
```

### TLA+ Model Checking
- Spec files: see specs/Raft.tla and specs/MC.cfg
- With Toolbox: open `specs/Raft.tla`, set `MC.cfg`, run TLC
- With CLI TLC:
```bash
cd specs
tlc -config MC.cfg Raft.tla
```

## Repository Layout
- raft-kv/ — Rust crate (Raft core, KV layer, CLI)
- specs/ — TLA+ spec and TLC config
- docs/ — Benchmark plan, timeline
