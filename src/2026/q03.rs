//-----------------------------------------------------
// Setup.

use itertools::Itertools;
use std::collections::{BTreeSet, HashSet};

static INPUT: &str = include_str!("data/q03.data");

fn process_data_a(data: &str) -> usize {
    let mut rv = 0;
    let mut trees = HashSet::new();
    let max_y = data.lines().count();
    for (y, line) in data.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                trees.insert((x, y));
            }
        }
    }
    for &(x, y) in &trees {
        for size in 1..max_y - y {
            if trees.contains(&(x + size, y))
                && trees.contains(&(x, y + size))
                && trees.contains(&(x + size, y + size))
            {
                rv += 1;
            }
        }
    }
    rv
}

fn process_data_b(data: &str) -> usize {
    let mut rv: usize = 0;
    let mut trees: BTreeSet<(_, _)> = BTreeSet::new();
    for (y, line) in data.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                trees.insert((x as i32, y as i32));
            }
        }
    }

    for (&(ax, ay), &(bx, by)) in trees.iter().tuple_combinations() {
        let h_size = bx - ax;
        let v_size = by - ay;
        if v_size > 0
            && trees.contains(&(ax + v_size, ay - h_size))
            && trees.contains(&(bx + v_size, by - h_size))
        {
            rv += 1;
        }
    }

    rv
}

//-----------------------------------------------------
// Questions.

q_impl!("3");

#[test]
fn a() {
    use pretty_assertions::assert_eq;

    assert_eq!(
        process_data_a(indoc!(
            "#...#
             .....
             .....
             .....
             #...#"
        )),
        1
    );
    assert_eq!(
        process_data_a(indoc!(
            ".#..#
             .....
             .....
             .#..#
             ....."
        )),
        1
    );
    assert_eq!(
        process_data_a(indoc!(
            ".....
             .....
             .##..
             .##..
             ....."
        )),
        1
    );
    assert_eq!(
        process_data_a(indoc!(
            "#.###
             .##.#
             ##.##
             .#.#.
             .##.#"
        )),
        1
    );
    assert_eq!(
        process_data_a(indoc!(
            "#..#
             .##.
             .##.
             #..#"
        )),
        2
    );
    assert_eq!(
        process_data_a(indoc!(
            "#.#.#
             .....
             #.#.#
             .....
             #.#.#"
        )),
        5
    );
    assert_eq!(
        process_data_a(indoc!(
            "#####
             #####
             #####
             #####
             #####"
        )),
        30
    );
}

#[test]
fn b() {
    use pretty_assertions::assert_eq;

    assert_eq!(
        process_data_b(indoc!(
            "#...#
             .....
             .....
             .....
             #...#"
        )),
        1
    );
    assert_eq!(
        process_data_b(indoc!(
            ".#...
             ....#
             .....
             #....
             ...#."
        )),
        1
    );
    assert_eq!(
        process_data_b(indoc!(
            "..#..
             .....
             #...#
             .....
             ..#.."
        )),
        1
    );
    assert_eq!(
        process_data_b(indoc!(
            "....#..
             .......
             #......
             .......
             ......#
             .......
             ..#...."
        )),
        1
    );
    assert_eq!(
        process_data_b(indoc!(
            "..#....
             ....#..
             .#....#
             ...#...
             #....#.
             ..#....
             ....#.."
        )),
        6
    );
    assert_eq!(
        process_data_b(indoc!(
            "#.###
             .##.#
             ##.##
             .#.#.
             .##.#"
        )),
        5
    );
    assert_eq!(
        process_data_b(indoc!(
            "#######
             #######
             #######
             #######
             #######
             #######
             #######"
        )),
        196
    );
}
