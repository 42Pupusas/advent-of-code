#![warn(clippy::all, clippy::pedantic, clippy::nursery)]
#![allow(clippy::missing_errors_doc)]

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MachineName<'parse>(&'parse [u8]);
impl<'parse> MachineName<'parse> {
    #[must_use]
    pub const fn new(name: &'parse [u8]) -> Self {
        Self(name)
    }
}
impl AsRef<[u8]> for MachineName<'_> {
    fn as_ref(&self) -> &[u8] {
        self.0
    }
}
impl std::ops::Deref for MachineName<'_> {
    type Target = [u8];
    fn deref(&self) -> &Self::Target {
        self.as_ref()
    }
}
impl std::fmt::Display for MachineName<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(std::str::from_utf8(self.as_ref()).unwrap(), f)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MachineNode<'parse> {
    parent: MachineName<'parse>,
    children: Vec<MachineName<'parse>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MachineGraph<'parse>(
    pub  std::collections::HashMap<
        MachineName<'parse>,
        std::collections::HashSet<MachineName<'parse>>,
    >,
);
impl<'parse> std::ops::Deref for MachineGraph<'parse> {
    type Target = std::collections::HashMap<
        MachineName<'parse>,
        std::collections::HashSet<MachineName<'parse>>,
    >;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl<'parse, 'results> MachineGraph<'parse> {
    pub fn dfs(
        &self,
        // these are set once per recursion
        node: MachineName<'parse>,
        goal: MachineName<'parse>,
        // these are local to each branch of the recursion
        visited: &'results mut std::collections::HashSet<MachineName<'parse>>,
        memo: &'results mut std::collections::HashMap<MachineName<'parse>, usize>,
    ) -> usize {
        if let Some(count) = memo.get(&node) {
            return *count;
        }
        if node == goal {
            return 1;
        }

        visited.insert(node);

        let mut total = 0;
        if let Some(children) = self.get(&node) {
            for child in children {
                if !visited.contains(child) {
                    total += self.dfs(*child, goal, visited, memo);
                }
            }
        }

        visited.remove(&node);
        memo.insert(node, total);
        total
    }

    pub fn all_next_unvisited_steps(
        &'parse self,
        current_step: MachineName<'parse>,
        visited: &'results mut std::collections::HashSet<MachineName<'parse>>,
    ) -> impl Iterator<Item = MachineName<'parse>> + 'parse
    where
        'results: 'parse,
    {
        self.get(&current_step).into_iter().flat_map(|set| {
            set.iter()
                .filter(|next_step| !visited.contains(next_step))
                .copied()
        })
    }
    pub fn next_unvisited_step(
        &'parse self,
        current_step: MachineName<'parse>,
        visited: &mut std::collections::HashSet<MachineName<'parse>>,
    ) -> Option<MachineName<'parse>> {
        visited.insert(current_step).then_some({
            *self
                .get(&current_step)
                .and_then(|next_steps| next_steps.difference(visited).next())?
        })
    }
}
impl std::fmt::Display for MachineGraph<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (machine, children) in self.iter() {
            writeln!(f, "{machine}: {children:?}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn second_example() {
        let machines = MachineGraph(
            SECOND_TEST_INPUT
                .trim()
                .lines()
                .filter_map(|line| {
                    let (name, rest) = line.trim().split_once(':')?;
                    let children = rest
                        .split_whitespace()
                        .map(|child| MachineName(child.as_bytes()))
                        .collect::<std::collections::HashSet<_>>();
                    Some((MachineName(name.as_bytes()), children))
                })
                .collect::<std::collections::HashMap<_, _>>(),
        );
        let machine_clone = machines.clone();
        let task_one = std::thread::spawn(move || {
            let mut visited = std::collections::HashSet::<MachineName>::new();
            let mut results = std::collections::HashMap::<MachineName, usize>::new();
            machine_clone.dfs(
                MachineName(b"svr"),
                MachineName(b"fft"),
                &mut visited,
                &mut results,
            )
        });
        let machine_clone = machines.clone();
        let task_two = std::thread::spawn(move || {
            let mut visited = std::collections::HashSet::<MachineName>::new();
            let mut results = std::collections::HashMap::<MachineName, usize>::new();
            machine_clone.dfs(
                MachineName(b"fft"),
                MachineName(b"dac"),
                &mut visited,
                &mut results,
            )
        });

        let machine_clone = machines.clone();
        let task_three = std::thread::spawn(move || {
            let mut visited = std::collections::HashSet::<MachineName>::new();
            let mut results = std::collections::HashMap::<MachineName, usize>::new();
            machine_clone.dfs(
                MachineName(b"dac"),
                MachineName(b"out"),
                &mut visited,
                &mut results,
            )
        });

        let task_one_results = task_one.join().unwrap();
        let task_two_results = task_two.join().unwrap();
        let task_three_results = task_three.join().unwrap();

        println!(
            "Total: {}",
            task_one_results * task_two_results * task_three_results
        );
    }

    #[test]
    fn first_example() {
        let machines = MachineGraph(
            TEST_INPUT
                .trim()
                .lines()
                .filter_map(|line| {
                    let (name, rest) = line.trim().split_once(':')?;
                    let children = rest
                        .split_whitespace()
                        .map(|child| MachineName(child.as_bytes()))
                        .collect::<std::collections::HashSet<_>>();
                    Some((MachineName(name.as_bytes()), children))
                })
                .collect::<std::collections::HashMap<_, _>>(),
        );
        let mut visited = std::collections::HashSet::<MachineName>::new();
        let mut results = std::collections::HashMap::<MachineName, usize>::new();
        let total = machines.dfs(
            MachineName(b"you"),
            MachineName(b"out"),
            &mut visited,
            &mut results,
        );
        assert_eq!(total, 5);
    }

    const TEST_INPUT: &str = r"aaa: you hhh
you: bbb ccc
bbb: ddd eee
ccc: ddd eee fff
ddd: ggg
eee: out
fff: out
ggg: out
hhh: ccc fff iii
iii: out";
    const SECOND_TEST_INPUT: &str = r"svr: aaa bbb
aaa: fft
fft: ccc
bbb: tty
tty: ccc
ccc: ddd eee
ddd: hub
hub: fff
eee: dac
dac: fff
fff: ggg hhh
ggg: out
hhh: out";
    #[test]
    fn parse_input() {
        let machines = TEST_INPUT
            .trim()
            .lines()
            .filter_map(|line| {
                let (name, rest) = line.trim().split_once(':')?;
                let children = rest
                    .split_whitespace()
                    .map(|child| MachineName(child.as_bytes()))
                    .collect::<Vec<_>>();
                Some(MachineNode {
                    parent: MachineName(name.as_bytes()),
                    children,
                })
            })
            .collect::<Vec<_>>();
        assert_eq!(machines.len(), 10);
        assert_eq!(
            machines[0],
            MachineNode {
                parent: MachineName(b"aaa"),
                children: vec![MachineName(b"you"), MachineName(b"hhh"),],
            }
        );
        assert_eq!(
            machines[1],
            MachineNode {
                parent: MachineName(b"you"),
                children: vec![MachineName(b"bbb"), MachineName(b"ccc"),],
            }
        );
    }
}
