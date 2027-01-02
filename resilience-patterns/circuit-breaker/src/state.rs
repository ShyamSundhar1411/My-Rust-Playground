#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum CircuitBreakerState {
    Open,
    Closed,
    HalfOpen,
}
