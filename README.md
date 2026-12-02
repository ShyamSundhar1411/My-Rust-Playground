# My Rust Playground

A Cargo workspace for practising Rust by building small systems from scratch, test-first.

## Crates

| Crate | What it is |
|---|---|
| [`rate-limiters`](rate-limiters/) | Rate-limiting algorithms with an injectable clock |

## rate-limiters

### Token bucket — `src/token_bucket.rs` ✅

- Bucket starts full, refills continuously at `refill_rate_per_second`, never exceeds `capacity`.
- Fractional tokens are kept (`f64`), so 500 ms at 1 token/s banks half a token.
- `allow()` refills lazily, then spends one token if at least one is available. O(1) time, O(1) space.
- Time comes from a `Time` trait, so the bucket is generic over its clock:
  - `Clock` — the real clock (`Instant::now()` on every call).
  - `TestClock` — a fake clock in the tests, moved with `advance(ms)`. No `sleep` anywhere.

```rust
use rate_limiters::token_bucket::{Clock, TokenBucket};

let mut bucket = TokenBucket::new(10, 5, Clock); // capacity 10, 5 tokens/s
if bucket.allow() {
    // handle request
}
```

Tests are a table of scenarios (drain, refill after empty, refill rate, partial refill, ceiling, exact boundaries), each a list of `Advance(ms)` / `Allow(expected)` steps checked one by one.

```sh
cargo test -p rate-limiters
```

#### Known limitations

- **Float boundary:** time arriving in steps that don't sum exactly in `f64` (e.g. 10 × 100 ms) leaves `0.9999999999999999` tokens, so a request at exactly the 1 s mark is denied.
- Not thread-safe: `allow()` takes `&mut self`; concurrency is out of scope for now.
- Edge settings (capacity 0, rate 0) are untested.

## Roadmap

- [x] Token bucket
- [ ] Fix the float-boundary limitation
- [ ] Leaky bucket
- [ ] Fixed window counter
- [ ] Sliding window log / sliding window counter
- [ ] Shared `RateLimiter` trait across implementations
- [ ] Thread-safe wrapper (concurrent `allow()`)

## History

This repo started as a to-do REST API built with Actix Web. That code was removed in `80de9d4` ("chore: reviving workspace") when the repo became a multi-crate workspace; it is still in the git history.
