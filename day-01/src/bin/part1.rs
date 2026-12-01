use std::collections::HashMap;

lib::day!(01, part1, example => 186276, answer => 687028804);

fn part1(input: &str) -> usize {
    let mut set = HashMap::new();

    for line in input.lines() {
        *set.entry(line.parse::<usize>().expect("invalid Id in input file"))
            .or_insert(0usize) += 1;
    }

    let mut counts: Vec<_> = set.iter().collect();
    counts.sort_unstable_by_key(|(_, count)| *count);

    counts
        .into_iter()
        .rev()
        .take(3)
        .fold(1, |acc, (id, _)| acc * id)
}
