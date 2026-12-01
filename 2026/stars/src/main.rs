use std::time::Instant;

struct Star {
    day: u8,
}

impl Star {
    fn from_args() -> Self {
        let day = std::env::args()
            .nth(1)
            .and_then(|arg| arg.parse().ok())
            .filter(|day| (1..=12).contains(day))
            .expect("usage: aoc2026-stars <day 1-12>");
        Self { day }
    }

    fn run(&self) {
        match self.day {
            1 => {
                Self::timed("mine one", day_one::one_star);
                Self::timed("llm one", day_one::llm::Tally::one_star);
                Self::timed("mine two", day_one::two_star);
                Self::timed("llm two", day_one::llm::Tally::two_star);
            }
            day => todo!("day {day} is not solved yet"),
        }
    }

    fn timed(label: &str, solve: fn()) {
        let now = Instant::now();
        solve();
        println!("{label} took {:?}", now.elapsed());
    }
}

fn main() {
    Star::from_args().run();
}
