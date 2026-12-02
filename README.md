# Summarize build timing spans

Compute elapsed, active and idle wall-clock time from unordered timing spans. Overlapping spans count once toward active wall time. Each stage also reports the sum of its declared span durations.

## Input

Each non-comment line contains `STAGE START_MS END_MS`. Bounds are unsigned millisecond timestamps in a common clock. Reversed intervals are errors.

## Run

```sh
cargo run --locked < examples/timings.txt
```

Expected stdout:

```text
elapsed_ms=50 active_ms=44 idle_ms=6
codegen: work_ms=34
parse: work_ms=10
resolve: work_ms=16
```

A valid report exits 0. Malformed timing evidence exits 2.

Run the Rust tests with `cargo test --locked`.

## Future work

Compiler trace import, critical-path analysis and incremental invalidation explanations are future work.

## Input limits

Standard input is limited to 1 MiB.
