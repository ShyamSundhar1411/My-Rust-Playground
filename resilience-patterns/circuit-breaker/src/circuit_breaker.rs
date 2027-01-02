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
        fn new(&mut self) -> Self {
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
        AdvanceTime(Duration),
        CheckState(CircuitBreakerState),
        AttemptRequest(bool),
    }
    struct TestCase {
        name: &'static str,
        config: CircuitBreakerConfig,
        steps: Vec<Action>,
    }
    #[test]
    fn test_circuit_breaker() {
        let circuit_breaker_config = CircuitBreakerConfig {
            failure_threshold: 10,
            recovery_timeout: Duration::from_millis(200),
        };
    }
}
