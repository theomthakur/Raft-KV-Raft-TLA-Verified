# Verified Distributed Consensus (Raft + TLA+): Proposal

## Summary
Build a production-quality Raft implementation with log compaction, snapshots, and dynamic reconfiguration; formally specify safety/liveness in TLA+ and exhaustively model-check crash, partition, and reorder scenarios; expose a linearizable KV service atop Raft with client session semantics and fencing tokens; evaluate latency/throughput, failover time, and recovery correctness under fault injection.

## Objectives
- Correctness: Prove safety (state machine safety, log matching, leader completeness) and argue liveness under fair scheduling and bounded failures via TLA+.
- Robustness: Implement snapshotting, log compaction, and membership changes (joint consensus) with thorough fault injection.
- Performance: Characterize P50/P99 latency, throughput, and failover behavior; profile CPU/memory and tail latencies.
- Practicality: Provide a minimal KV API and client semantics (sessions, fencing) suitable for real services.

## Methods
- Implementation (Rust):
  - Raft core (roles, elections, AppendEntries/RequestVote, commit/apply, log compaction, snapshots).
  - Dynamic reconfiguration via joint consensus.
  - Storage abstraction (pluggable log store, snapshot store) and transport abstraction.
  - KV layer with linearizable reads/writes (read-index or lease-based), client sessions, fencing tokens.
- Formal Spec (TLA+):
  - Model nodes, logs, terms, roles; message channels with reorder/drop/duplication.
  - Safety invariants: StateMachineSafety, LogMatching, LeaderCompleteness.
  - Liveness: eventual leader election and progress under fair delivery.
  - Model checking (TLC): bounded state exploration with crash/partition schedules.
- Testing & Fault Injection:
  - Property tests for log/term/order invariants; deterministic transport.
  - Harness to inject leader loss, partitions, clock skew; verify invariants and recovery.
- Evaluation:
  - Workloads via YCSB-like KV ops; measure P50/P99 latency, throughput, failover time.
  - Churn tests: membership changes and snapshot frequency; tail behavior under load.

## Deliverables
- Rust crate implementing Raft + KV with minimal CLI.
- TLA+ spec and model configs; scripts for TLC.
- Benchmark report with figures and profiling traces.
- Engineering write-up (paper-style) with assumptions, limitations, and ablations.

## Risks & Mitigations
- State explosion in TLA+: constrain model, use symmetry reductions, smaller node counts.
- Performance vs correctness trade-offs: feature flags for read-index vs leader leases.
- Complexity of dynamic reconfiguration: implement joint consensus carefully with invariants.

## Timeline (10–12 weeks)
- Weeks 1–2: Raft core (stable leader election, basic log replication), initial TLA+ safety spec.
- Weeks 3–4: Commit/apply, log compaction + snapshots; expand TLA+ invariants; unit/property tests.
- Weeks 5–6: Dynamic reconfiguration; KV API with client sessions; fault injection harness.
- Weeks 7–8: Performance tuning; read-index/leases for linearizable reads; TLC scenarios.
- Weeks 9–10: Benchmarking, profiling, tail latency analysis; ablations and report drafting.
- Weeks 11–12: Polish, documentation, reproducibility, optional integration demos.
