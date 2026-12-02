use std::time::Instant;
pub trait Time{
    fn now(&self) -> Instant;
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

    struct Clock{
        current_time: Instant,
    }
    impl Clock{
        pub fn new() -> Self{
            Self{
                current_time: Instant::now(),
            }
        }
        pub fn advance(&mut self,ms: u64){
            self.current_time=self.current_time+Duration::from_millis(ms);
        }
    }
    impl Time for Clock{
        fn now(&self) -> Instant{
            self.current_time
        }
    }
    struct TestCase{
        name: &'static str,
        capacity: u32,
        refill_rate: u32,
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
    }

}