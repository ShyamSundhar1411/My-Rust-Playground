use std::time::Instant;

pub trait Time {
    fn now(&self) -> Instant;
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::CircuitBreakerConfig;
    use crate::state::CircuitBreakerState;
    use std::time::Duration;

    #[derive(Debug, Clone)]
    struct TestClock {
        current_time: Instant,
    }

    impl TestClock {
        fn new() -> Self {
            Self {
                current_time: Instant::now(),
            }
        }
        fn advance(&mut self, ms: u64) {
            self.current_time += Duration::from_millis(ms);
        }
    }
    impl Time for TestClock {
        fn now(&self) -> Instant {
            self.current_time
        }
    }
    #[derive(Debug)]
    enum Action {
        AdvanceTime(u32),
        CheckState(CircuitBreakerState),
        AttemptRequest(bool),
        RecordFailure(),
        RecordSuccess(),
    }
    struct TestCase {
        name: &'static str,
        config: CircuitBreakerConfig,
        steps: Vec<Action>,
    }
    #[test]
    fn test_circuit_breaker() {
        let circuit_breaker_config = CircuitBreakerConfig {
            failure_threshold: 5,
            recovery_timeout: Duration::from_millis(2000),
        };

        _ = vec![
            TestCase{
                name: "close to open",
                config: circuit_breaker_config.clone(),
                steps: vec![
                    Action::AttemptRequest(true),
                    Action::RecordFailure(),
                    Action::AttemptRequest(true),
                    Action::RecordFailure(),
                    Action::AttemptRequest(true),
                    Action::RecordFailure(),
                    Action::AttemptRequest(true),
                    Action::CheckState(CircuitBreakerState::Closed),
                    Action::RecordFailure(),
                    Action::AttemptRequest(true),
                    Action::RecordFailure(),
                    Action::CheckState(CircuitBreakerState::Open),
                    Action::AttemptRequest(false),
                ]
            },
            TestCase{
                name: "open to half open",
                config: circuit_breaker_config.clone(),
                steps: vec![
                    Action::RecordFailure(),
                    Action::RecordFailure(),
                    Action::RecordFailure(),
                    Action::RecordFailure(),
                    Action::RecordFailure(),
                    Action::CheckState(CircuitBreakerState::Open),
                    Action::AdvanceTime(3000),
                    Action::CheckState(CircuitBreakerState::HalfOpen),
                    Action::AttemptRequest(true),
                ]
            },
            TestCase{
                name: "half open to closed",
                config: circuit_breaker_config.clone(),
                steps: vec![
                    Action::RecordFailure(),
                    Action::RecordFailure(),
                    Action::RecordFailure(),
                    Action::RecordFailure(),
                    Action::RecordFailure(),
                    Action::CheckState(CircuitBreakerState::Open),
                    Action::AdvanceTime(3000),
                    Action::CheckState(CircuitBreakerState::HalfOpen),
                    Action::AttemptRequest(true),
                    Action::RecordSuccess(),
                    Action::CheckState(CircuitBreakerState::Closed),
                ]
            },
            TestCase{
                name: "half open to open",
                config: circuit_breaker_config.clone(),
                steps: vec![
                    Action::RecordFailure(),
                    Action::RecordFailure(),
                    Action::RecordFailure(),
                    Action::RecordFailure(),
                    Action::RecordFailure(),
                    Action::CheckState(CircuitBreakerState::Open),
                    Action::AdvanceTime(3000),
                    Action::CheckState(CircuitBreakerState::HalfOpen),
                    Action::AttemptRequest(true),
                    Action::RecordFailure(),
                    Action::CheckState(CircuitBreakerState::Open),
                ]
            }
        ];

    }
}
