use std::collections::HashMap;

pub mod llm;

pub fn one_star() {
    let real_input =
        std::fs::read_to_string("2026/day-one/input.txt").expect("could not find in path");
    let top_three_ids = CountedIds::new(&real_input);
    let mul_of_ids = top_three_ids.top_three().iter().fold(1, |mut acc, id_str| {
        println!("{acc} * {id_str}");
        acc *= id_str.parse().unwrap_or(0);
        acc
    });
    println!("Answer: {mul_of_ids}");
}
pub fn two_star() {
    let real_input =
        std::fs::read_to_string("2026/day-one/input.txt").expect("could not find in path");
    let top_three_ids = CountedIds::new(&real_input);
    let mul_of_ids = top_three_ids
        .bottom_three()
        .iter()
        .fold(1, |mut acc, id_str| {
            println!("{acc} * {id_str}");
            acc *= id_str.parse().unwrap_or(0);
            acc
        });
    println!("Answer: {mul_of_ids}");
}

struct CountedIds<'a>(HashMap<&'a str, u32>);

impl<'a> CountedIds<'a> {
    pub fn new(input: &'a str) -> Self {
        let counted_ids = input.lines().fold(HashMap::new(), |mut acc, line| {
            acc.entry(line).and_modify(|count| *count += 1).or_insert(0);
            acc
        });
        Self(counted_ids)
    }

    pub fn top_three(&self) -> Vec<&str> {
        let mut id_vecs = self.0.iter().collect::<Vec<(&&str, &u32)>>();
        id_vecs.sort_by_key(|(_, a_v)| *a_v);
        id_vecs.reverse();
        id_vecs.truncate(3);
        id_vecs.iter().map(|(k, _v)| **k).collect::<Vec<&str>>()
    }

    pub fn bottom_three(&self) -> Vec<&str> {
        let mut id_vecs = self.0.iter().collect::<Vec<(&&str, &u32)>>();
        id_vecs.sort_by_key(|(_, a_v)| *a_v);
        id_vecs.truncate(3);
        id_vecs.iter().map(|(k, _v)| **k).collect::<Vec<&str>>()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const TEST_INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_input_is_correct() {
        let counted_ids = TEST_INPUT.lines().fold(HashMap::new(), |mut acc, line| {
            acc.entry(line).and_modify(|count| *count += 1).or_insert(0);
            acc
        });
        for id in &counted_ids {
            println!("{id:?}")
        }
        let mut id_vecs = counted_ids.iter().collect::<Vec<(&&str, &u32)>>();
        id_vecs.sort_by_key(|(_, a_v)| *a_v);
        id_vecs.reverse();
        id_vecs.truncate(3);
        println!("{id_vecs:?}");
        let mul_of_ids = id_vecs.iter().fold(1, |mut acc, (id_str, _)| {
            println!("{acc} * {id_str}");
            acc *= id_str.parse().unwrap_or(0);
            acc
        });

        assert_eq!(mul_of_ids, 186276)
    }
    #[test]
    fn bottom_three_is_correct() {
        let top_three_ids = CountedIds::new(TEST_INPUT);
        let mul_of_ids = top_three_ids
            .bottom_three()
            .iter()
            .fold(1, |mut acc, id_str| {
                println!("{acc} * {id_str}");
                acc *= id_str.parse().unwrap_or(0);
                acc
            });
        assert_eq!(mul_of_ids, 193050)
    }
}
