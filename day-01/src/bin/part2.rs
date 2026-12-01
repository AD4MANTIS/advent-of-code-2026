use std::collections::HashMap;

lib::day!(01, part2, example => 193050, answer => 312967830);

fn part2(input: &str) -> usize {
    let mut set = HashMap::new();

    for line in input.lines() {
        *set.entry(line.parse::<usize>().expect("invalid Id in input file"))
            .or_insert(0usize) += 1;
    }

    let mut counts: Vec<_> = set.iter().collect();
    counts.sort_unstable_by_key(|(_, count)| *count);

    counts.into_iter().take(3).fold(1, |acc, (id, _)| acc * id)
}
