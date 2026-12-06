# Design notes

## The thing a retry must preserve

A scan represents a logical operation, not a network request. A request may
arrive twice, and retries must carry the original identity. In this model
identity is the scanner slot because there is one scan per scanner. A real
system needs a stable operation ID assigned before the first send and retained
across client restarts. The server should also reject conflicting payloads
that reuse an operation ID.

The server journal models a single durable source of truth: recording an
operation is its inventory effect. Marking an ID seen and changing stock as
separate durable writes would leave a crash window. In a real database, use
one transaction with a uniqueness constraint and a stock update, or derive
stock from an append-only ledger.

## Replaying a failure

The simulation uses virtual ticks, one seeded SplitMix64 stream and stable event
ordering by timestamp and insertion sequence. It never reads a wall clock
during a scenario. The CLI only uses wall time to report sweep duration.
The same build, arguments, and seed reproduce the same replay output.

## Checks and boundaries

- Safety: each expected operation contributes exactly one journal entry.
- Progress in the modeled scenario: each scanner receives an acknowledgement
  within its retry budget. This does not promise progress under endless faults.
- A clean run checks the same invariants as a faulty run.
- The buggy mode is kept so anyone can verify that a test can actually catch
  this failure class.

This model starts with a single SKU, one operation from each of two scanners,
and one server. The journal persists across modeled server restarts only.
There is no modeled concurrent disk corruption, permanent partition or
multi-server replication.
