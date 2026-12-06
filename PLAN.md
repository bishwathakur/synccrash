# SyncCrash v0.1

## Problem
A warehouse scanner retries a scan when its acknowledgement goes missing. If
the server already stored the first request, the retry must not add stock twice.
A real network makes this timing difficult to reproduce reliably.

## Scope
- Two modeled scanners, one server, and a single inventory counter.
- A discrete-event scheduler with virtual time and FIFO tie-breaking.
- Lost acknowledgements, duplicated requests, delayed requests and a simulated
  server restart. A seed controls transport timings and mixed-case faults.
- An intentionally flawed baseline and an idempotent implementation.
- Replayable traces, a bounded seed sweep, and regression tests.

## Acceptance
1. The baseline fails the lost-ack case and the trace explains why.
2. The same seed and scenario pass after applying the idempotency fix.
3. In each passing run, every expected operation has one effect and is
   eventually acknowledged. No count-only checks that could hide lost scans.
4. The CLI runs entirely locally with Rust and synthetic data.

## Out of scope
Production databases, real sockets, Android integration, consensus, and claims
about behavior beyond the modeled faults.
