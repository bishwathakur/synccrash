# SyncCrash

**Reproduce an offline-sync bug with one command.**

A warehouse scanner sends a scan. The server commits it, but the confirmation
never reaches the scanner. The scanner retries. The buggy backend counts
three scans from two scanners; the corrected backend counts two.

SyncCrash runs that failure against a Rust model of two scanners and one
server, with virtual time and repeatable network faults. It needs no actual
network, credentials, database, or third-party crates.

![SyncCrash terminal replay. The lost-ack scenario counts 3 scans in buggy mode and 2 after the fix.](docs/demo.gif)

## Run the demo

Rust 1.85+ with Cargo, then run these commands from the repository root.
The first command intentionally exits with code 1.

```sh
cargo run --offline --locked -- replay 42 lost-ack --buggy
cargo run --offline --locked -- replay 42 lost-ack
```

```text
seed=42 scenario=lost-ack mode=buggy FAIL
expected=2 actual=3 effects=[2, 1] acknowledged=[true, true]

seed=42 scenario=lost-ack mode=fixed PASS
expected=2 actual=2 effects=[1, 1] acknowledged=[true, true]
```

The full trace shows every send, retry, dropped acknowledgement, and server
decision. Each run checks the effect per scanner as well as final acknowledgement:
a duplicate scan from one scanner cannot hide a lost scan from the other.

### Run the self-check

From the repo root, run the command for your shell:

- macOS, Linux, or Git Bash: `sh scripts/demo.sh`
- PowerShell: `./scripts/demo.ps1`

Both scripts check the exit codes and scan totals. An intentional baseline
failure is followed by a passing fixed replay and a **Demo verified** message.

To regenerate the README animation, run `python scripts/render_demo.py` with
Pillow installed. Use `--font <path>` if needed. The renderer captures both
runs from the Rust CLI; the GIF is not hand-entered.

## Try other failures

| Scenario | Fault |
| --- | --- |
| `clean` | No injected faults |
| `lost-ack` | The first write commits but its acknowledgement is lost |
| `duplicate` | The first request is delivered twice |
| `delay` | A retry reaches the server before the first request |
| `restart` | The server crashes after committing but before acknowledging |
| `mixed` | The seed chooses a fault independently for each scanner |

```sh
cargo run --offline --locked -- replay 42 restart
cargo run --release --offline --locked -- sweep 0 10000 mixed
cargo test --offline --locked
cargo clippy --offline --locked --all-targets -- -D warnings
```

A sweep stops at the first failure and prints a replay command. Exit codes:
`0` pass, `1` invariant failure, `2` invalid arguments. Sweep elapsed time is
a local measurement, not part of deterministic replay.

## How it works

1. A priority queue advances virtual time to the next event. A monotonically
   increasing sequence number breaks time ties. A local seeded generator
   selects network timings.
2. Each scanner retries its same operation ID until acknowledged or its retry
   budget runs out. In v0.1 each scanner generates exactly one scan.
3. The fixed server stores each operation once in a modeled durable journal and
   treats its entries as the inventory effects. On restart it rebuilds its
   duplicate-detection index from the journal. The buggy mode intentionally
   applies all deliveries.

See [design and limits](docs/design.md) for the assumptions behind the replay
and [plan](PLAN.md) for the original scope.

## What this does not verify

This is a simulator, not a warehouse backend. Its restart is modeled inside
one process; it does not exercise a real disk, database transaction, socket,
mobile OS, or indefinite offline period. A passing seed sweep verifies the
modeled scenarios, not all possible networks or schedules.

Inspiration: [TigerBeetle simulation testing](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/internals/HACKING.md#simulation)
and [Tokio Turmoil](https://docs.rs/turmoil/). The simulator itself uses the
Rust standard library.
