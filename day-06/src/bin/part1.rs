use std::collections::{HashMap, HashSet};

use lib::ToVec;

lib::day!(06, part1,
    example => 6,
    answer => 854
);

fn part1(input: &str) -> usize {
    let mut lights = HashMap::<u32, Vec<u32>>::new();

    for line in input.lines() {
        let split = line.split('-').to_vec();

        let light = split[0].parse().expect("Should parse light ID");
        let mut connected_lights = split[1].split(',').flat_map(str::parse).to_vec();

        for connected_light in &connected_lights {
            lights.entry(*connected_light).or_default().push(light);
        }

        lights
            .entry(light)
            .or_default()
            .append(&mut connected_lights);
    }

    let mut removed: HashSet<u32> = lights
        .extract_if(|_k, v| v.len() < 4)
        .map(|(k, _v)| k)
        .collect();

    while lights.len() > 1 {
        removed = lights
            .extract_if(|_k, v| v.iter().any(|neighbor| removed.contains(neighbor)))
            .map(|(k, _v)| k)
            .collect();
    }

    lights.keys().next().copied().unwrap_or_default() as usize
}
