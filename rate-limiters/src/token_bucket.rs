use std::time::Instant;
pub trait Time{
    fn now(&self) -> Instant;
}

pub struct Clock;

impl Time for Clock {
    fn now(&self) -> Instant {
        Instant::now()
    }
}

pub struct TokenBucket<T:Time>{
    capacity: u64,
    refill_rate_per_second: u64,
    current_tokens:f64,
    last_refilled_at: Instant,
    clock: T
}

impl<T:Time> TokenBucket<T>{
    pub fn new(capacity:u64, refill_rate_per_second:u64,clock: T) -> Self{
        let current_tokens = capacity as f64;
        let last_refilled_at = clock.now();
        Self {
            capacity,
            current_tokens,
            clock,
            refill_rate_per_second,
            last_refilled_at,
        }
    }
    fn refill(&mut self){
        let current_time = self.clock.now();
        let elapsed_time = current_time - self.last_refilled_at;
        let new_tokens = self.refill_rate_per_second as f64*elapsed_time.as_secs_f64();
        self.current_tokens  = (self.current_tokens as f64+new_tokens).min(self.capacity as f64);
        self.last_refilled_at = current_time;
    }
    // The time and space complexities are O(1), since all operations involve
    // basic conditionals and arithmetic on a single variable, while the
    // bucket maintains only a fixed amount of state regardless of the
    // number of requests.
    pub fn allow(&mut self) -> bool {
        self.refill();
        if self.current_tokens >= 1.0{
            self.current_tokens -= 1.0;
            return true;
        }
        false
    }
}
#[cfg(test)]
mod tests{
    use std::time::Duration;
    use crate::token_bucket::tests::Action::Allow;
    use super::*;
    #[derive(Debug)]
    enum Action{
        Advance(u32),
        Allow(bool),
    }

    #[derive(Clone)]
    struct TestClock{
        current_time: Instant,
    }
    impl TestClock{
        pub fn new() -> Self{
            Self{
                current_time: Instant::now(),
            }
        }
        pub fn advance(&mut self,ms: u64){
            self.current_time=self.current_time+Duration::from_millis(ms);
        }
    }
    impl Time for TestClock{
        fn now(&self) -> Instant{
            self.current_time
        }
    }
    struct TestCase{
        name: &'static str,
        capacity: u64,
        refill_rate: u64,
        steps: Vec<Action>,
    }

    #[test]
    fn test_token_bucket(){
        let test_cases = vec![
            TestCase{
                name: "drain to empty",
                capacity: 2,
                refill_rate: 1,
                steps: vec![
                    Allow(true),
                    Action::Advance(1000),
                    Allow(true),
                    Allow(true),
                    Action::Advance(1000),
                    Allow(true),
                    Allow(false)
                ]
            },
            TestCase{
                name: "refill after empty",
                capacity: 2,
                refill_rate: 1,
                steps: vec![
                    Allow(true),
                    Action::Advance(1000),
                    Allow(true),
                    Allow(true),
                    Allow(false),
                    Action::Advance(2000),
                    Allow(true),
                    Allow(true),
                    Allow(false)

                ]
            },
            TestCase {
                name: "refill rate after bucket exhaustion",
                capacity: 5,
                refill_rate: 2,
                steps: vec![
                    Action::Allow(true),
                    Action::Allow(true),
                    Action::Allow(true),
                    Action::Allow(true),
                    Action::Allow(true),
                    Action::Allow(false),
                    Action::Advance(1000),
                    Action::Allow(true),
                    Action::Allow(true),
                ]
            },
            TestCase{
                name: "partial token refill",
                capacity: 2,
                refill_rate: 1,
                steps: vec![
                    Allow(true),
                    Allow(true),
                    Action::Advance(500),
                    Allow(false),
                    Action:: Advance(500),
                    Action::Allow(true)
                ]
            },
            TestCase{
                name: "the ceiling",
                capacity: 2,
                refill_rate: 1,
                steps: vec![
                    Action::Advance(10000),
                    Allow(true),
                    Allow(true),
                    Allow(false)
                ]
            },
            TestCase{
                name: "exact boundaries",
                capacity: 2,
                refill_rate: 1,
                steps: vec![
                    Allow(true),
                    Allow(true),
                    Action:: Advance(999),
                    Allow(false),
                    Action::Advance(1),
                    Allow(true)
                ]
            }
        ];
        for tc in test_cases{
            println!("Running test case: {}", tc.name);
            let clock = TestClock::new();

            let mut bucket = TokenBucket::new(tc.capacity, tc.refill_rate, clock);

            println!(
                "\n========== TEST: {} ==========",
                tc.name
            );
            println!(
                "Capacity: {}, Refill rate: {}/sec",
                tc.capacity, tc.refill_rate
            );

            for (i, step) in tc.steps.iter().enumerate() {
                println!("\n[{}] Step {}: {:?}", tc.name, i + 1, step);

                match step {
                    Action::Advance(ms) => {
                        bucket.clock.advance(*ms as u64);
                        println!("  -> Advanced simulated time by {} ms", ms);
                    }
                    Action::Allow(expected) => {
                        let actual = bucket.allow();

                        println!(
                            "  -> Expected: {}, Actual: {}",
                            expected, actual
                        );

                        assert_eq!(
                            actual,
                            *expected,
                            "[{}] Failed at step {}",
                            tc.name,
                            i + 1
                        );

                        println!("  -> {}", if actual { "REQUEST ALLOWED" } else { "REQUEST DENIED" });
                    }
                }
            }

            println!("========== PASSED: {} ==========\n", tc.name);
        }
    }

}