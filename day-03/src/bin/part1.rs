use lib::maps::{
    offset::Offset,
    prelude::{Map, Pos},
};

lib::day!(03, part1,
    example1 raw(
"#...#
.....
.....
.....
#...#") => 1,
    example2 raw(
".#..#
.....
.....
.#..#
.....") => 1,
    example3 raw(
".....
.....
.##..
.##..
.....") => 1,
    example4 raw(
"#.###
.##.#
##.##
.#.#.
.##.#") => 1,
    example5 raw(
"#..#
.##.
.##.
#..#") => 2,
    example6 raw(
"#...#
.....
..#.#
.....
#.#.#") => 2,
    example7 raw(
"#...#..
.......
..#...#
.......
#...#..
.......
..#...#") => 2,
    example8 raw(
".##..
.##.#
.....
#.##.
..##.") => 2,
    example9 raw(
"#.#.#
.....
#.#.#
.....
#.#.#") => 5,
    example10 raw(
"#####
#####
#####
#####
#####") => 30,
    answer => 300
);

fn part1(input: &str) -> usize {
    let map: Map = input.into();

    let max_size = map.width().max(map.height()) as isize;

    //     (0..map.height())
    //         .flat_map(|row| (0..map.width()).map(move |col| Pos { x: col, y: row }))
    //         // .filter(|pos| map.get(pos) == Some(&'#'))
    //         .map(|pos| {
    //             (1..max_size)
    //                 .filter(|length| {
    //                     let length = *length;
    //
    //                     [
    //                         pos.try_add(&Offset::x(length)),
    //                         pos.try_add(&Offset::y(length)),
    //                         pos.try_add(&Offset {
    //                             x: length,
    //                             y: length,
    //                         }),
    //                     ]
    //                     .into_iter()
    //                     .all(|pos| pos.is_some_and(|pos| map.get(&pos) == Some(&'#')))
    //                 })
    //                 .count()
    //         })
    //         .sum()

    (0..map.height())
        .flat_map(|row| (0..map.width()).map(move |col| Pos { x: col, y: row }))
        // .filter(|pos| map.get(pos) == Some(&'#'))
        .flat_map(|pos| {
            (1..max_size).map(move |length| {
                [
                    Some(pos.clone()),
                    pos.try_add(&Offset::x(length)),
                    pos.try_add(&Offset::y(length)),
                    pos.try_add(&Offset {
                        x: length,
                        y: length,
                    }),
                ]
            })
        })
        .filter(|pos| {
            pos.iter()
                .all(|pos| pos.as_ref().is_some_and(|pos| map.get(pos) == Some(&'#')))
        })
        .count()
}
