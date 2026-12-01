//! LLM-written alternative to `one_star` / `two_star`. No hashing, no string keys, no sorting.

use std::time::Instant;

const INPUT: &str = "2026/day-one/input.txt";

/// Keeps the three best `(rank, id)` pairs seen so far, best first.
struct Podium([(usize, usize); 3]);

impl Podium {
    /// Empty slots hold id 1 so they do not change the product.
    const fn new() -> Self {
        Self([(0, 1); 3])
    }

    fn offer(&mut self, rank: usize, id: usize) {
        if rank <= self.0[2].0 {
            return;
        }
        self.0[2] = (rank, id);
        if self.0[2].0 > self.0[1].0 {
            self.0.swap(1, 2);
            if self.0[1].0 > self.0[0].0 {
                self.0.swap(0, 1);
            }
        }
    }

    fn product(&self) -> usize {
        self.0.iter().map(|&(_, id)| id).product()
    }
}

/// Occurrence count per id, indexed by the id itself.
pub struct Tally(Vec<usize>);

impl Tally {
    /// Reads the input, prints the top-three product and the solve time (excluding file I/O).
    ///
    /// # Panics
    ///
    /// Panics if the input file cannot be read.
    pub fn one_star() {
        Self::report(Self::top_three_product);
    }

    /// Reads the input, prints the bottom-three product and the solve time (excluding file I/O).
    ///
    /// # Panics
    ///
    /// Panics if the input file cannot be read.
    pub fn two_star() {
        Self::report(Self::bottom_three_product);
    }

    fn report(answer: fn(&Self) -> usize) {
        let input = std::fs::read(INPUT).expect("could not find in path");
        let now = Instant::now();
        let answer = answer(&Self::parse(&input));
        println!("Answer: {answer} (llm, solved in {:?})", now.elapsed());
    }

    /// Single pass over raw bytes: digits accumulate into an id, any other byte ends it and
    /// bumps that id's slot. No UTF-8 check, no `str::parse`, no per-line slices.
    #[must_use]
    pub fn parse(input: &[u8]) -> Self {
        let mut counts = vec![0usize; 1000];
        let mut current = 0;
        let mut in_number = false;
        for &byte in input.iter().chain(b"\n") {
            if byte.is_ascii_digit() {
                current = current * 10 + usize::from(byte - b'0');
                in_number = true;
            } else if in_number {
                if current >= counts.len() {
                    counts.resize(current + 1, 0);
                }
                counts[current] += 1;
                current = 0;
                in_number = false;
            }
        }
        Self(counts)
    }

    #[must_use]
    pub fn top_three_product(&self) -> usize {
        self.podium(|count| count)
    }

    /// Ranks by fewest occurrences; ids that never appear are skipped.
    #[must_use]
    pub fn bottom_three_product(&self) -> usize {
        self.podium(|count| usize::MAX - count)
    }

    fn podium(&self, rank: impl Fn(usize) -> usize) -> usize {
        let mut podium = Podium::new();
        for (id, &count) in self.0.iter().enumerate().filter(|&(_, &count)| count > 0) {
            podium.offer(rank(count), id);
        }
        podium.product()
    }
}

#[cfg(test)]
mod tests {
    use super::Tally;

    const TEST_INPUT: &str = "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";

    #[test]
    fn top_three_matches_original() {
        assert_eq!(Tally::parse(TEST_INPUT.as_bytes()).top_three_product(), 186_276);
    }

    #[test]
    fn bottom_three_skips_absent_ids() {
        // 55 once, 45 twice, 78 three times; every other id below 79 never appears.
        assert_eq!(Tally::parse(TEST_INPUT.as_bytes()).bottom_three_product(), 55 * 45 * 78);
    }

    #[test]
    fn grows_for_ids_past_three_digits() {
        let input = "900001\n7\n900001\n31\n7\n900001\n7\n31\n12";
        assert_eq!(Tally::parse(input.as_bytes()).top_three_product(), 900_001 * 7 * 31);
    }

    #[test]
    fn tolerates_crlf() {
        let input = TEST_INPUT.replace('\n', "\r\n");
        assert_eq!(Tally::parse(input.as_bytes()).top_three_product(), 186_276);
    }
}
