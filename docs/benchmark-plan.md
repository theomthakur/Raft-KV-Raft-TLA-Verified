# Benchmark Plan

## Metrics
- Latency: P50/P95/P99 for read/write
- Throughput: ops/sec at steady-state
- Failover Time: leader loss to stable leader
- Recovery Correctness: no invariant violations, monotonic commit
- Resource: CPU, memory, GC if applicable

## Workloads
- YCSB-like KV ops: A (update-heavy), B (read-heavy), F (read-modify-write)
- Churn: membership changes and snapshot cadence
- Faults: leader crashes, partitions (majority/minority), clock skew

## Methodology
- 3–5 nodes on localhost (distinct ports)
- Fixed payload sizes (e.g., 1KB values), configurable key skew (Zipf)
- Warm-up, measurement, and cool-down phases
- Record time series and percentile summaries; visualize tails

## Tools
- Client load generator (Rust), optional YCSB wrapper
- Profiling: `perf`-like on macOS via Instruments; sampling profiler
- Plots: Python/Matplotlib or Vega-Lite

## Reporting
- Tables for latency/throughput, figures for tail behavior
- Ablations: snapshots on/off, read-index vs leases, reconfiguration
- Discussion: trade-offs, limitations, future work
