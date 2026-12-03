use lib::maps::{
    offset::Offset,
    prelude::{Map, Pos},
};

lib::day!(0, part2,
    example2_1 raw(
".#...
....#
.....
#....
...#.") => 1,
    example2_2 raw(
"..#..
.....
#...#
.....
..#..") => 1,
    example2_3 raw(
"....#..
.......
#......
.......
......#
.......
..#....") => 1,
    example2_4 raw(
"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#") => 6,
    example2_5 raw(
"..#....
....#..
.#....#
...#...
#....#.
..#....
....#..") => 6,
    example2_6 raw(
"#.###
.##.#
##.##
.#.#.
.##.#") => 5,
    exapple2_7 raw(
"#######
#######
#######
#######
#######
#######
#######") => 196,

    answer => 1219
);

fn part2(input: &str) -> usize {
    let map: Map = input.into();

    let max_size = map.width().max(map.height()) as isize;

    (0..map.height())
        .flat_map(|row| (0..map.width()).map(move |col| Pos { x: col, y: row }))
        .flat_map(|pos| {
            (1..max_size).flat_map(move |length| {
                let pos = pos.clone();
                (0..length).map(move |offset| {
                    [
                        pos.try_add(&Offset::x(offset)).unwrap(),
                        pos.try_add(&Offset {
                            x: length,
                            y: offset,
                        })
                        .unwrap(),
                        pos.try_add(&Offset::y(length - offset)).unwrap(),
                        pos.try_add(&Offset {
                            x: length - offset,
                            y: length,
                        })
                        .unwrap(),
                    ]
                })
            })
        })
        .filter(|pos| pos.iter().all(|pos| map.get(&pos) == Some(&'#')))
        .count()
}
