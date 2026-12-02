---
topic: token bucket rate limiter in Rust, test-first, injected clock
updated: 2026-12-03
sessions: 1
tests: written
---
## Context
Cargo workspace rust-playground, crate rate-limiters, file src/token_bucket.rs. One implementation only; no shared RateLimiter trait yet.

## Done when
All scenarios pass with cargo test, no sleep anywhere, both complexity lines for allow() written, and /whet-review finds no 🔴.

## Done so far
- pub trait Time with now(&self) returning Instant (outside the tests module).
- Fake clock struct `Clock` inside mod tests: stores an Instant, advance(ms: u64), implements Time.
- Action enum in tests: Advance(u32), Allow(bool).
- TestCase table (name, capacity, refill_rate, steps) with 5 scenarios: drain to empty, refill after empty, partial token refill (catches the old Go truncation bug), the ceiling, exact boundaries (999 ms → false, +1 ms → true).

## Decisions
- Tests assert only allow() results, never the token count: true/false is the bucket's promise to callers.
- Check every step, not just the final result, so failures can name the step.
- Clock is injected via a trait + generics, not passed into allow() and not tokio.
- Instant, not SystemTime (can't go backwards).
- Concurrency is out of scope for now.
- Small-settings boundary (capacity 0/1, rate 0) deliberately skipped.

## Next
1. pub real clock: a struct with no fields whose now() returns the system Instant.
2. The bucket struct, generic over a type implementing Time: starts full, refills continuously, never above capacity, allow() -> bool.
3. The test loop: per scenario, per step, match on Action; the failure message names the scenario and the step number.
4. Write both complexity lines for allow() before the first cargo test.
5. cargo test, then /whet-review.

## Open questions
- Ownership: the bucket holds the clock, but the test needs to call advance() on it. How?
- How to store tokens so 0.5 and 0.999 survive between calls.
- Advance(u32) vs advance(ms: u64): cast or unify?

## Watch for
- Capacity (fixed max) vs tokens (current count) confusion.
- Unit slips: ms vs seconds (wrote 10 ms for 10 s).
- Partial tokens rounded away mentally (0.5 → 0, 0.999 → 0.0/0.9): the Go bug in the learner's head.
- Scenarios with no step that can fail (every expected value true).
- Predicted "nothing will trip me" last time; push for a concrete prediction.
