//-----------------------------------------------------
// Setup.

use std::collections::HashMap;

static INPUT: &str = include_str!("data/q02.data");

const WAYPOINTS: [(char, usize); 6] = [('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5), ('r', 6)];

fn walk_path(data: impl IntoIterator<Item = char>, values: HashMap<char, usize>) -> usize {
    let mut rv: usize = 0;
    let mut curr = 0;
    for cell in data {
        let next: usize = *values.get(&cell).unwrap();
        rv += next;
        rv -= curr;
        if next <= curr {
            rv += WAYPOINTS.len();
        }
        curr = next;
    }
    rv
}

fn process_data_a(data: &str) -> usize {
    walk_path(data.chars(), WAYPOINTS.into_iter().collect())
}

fn process_data_b(data: &str) -> usize {
    let values: HashMap<_, _> = WAYPOINTS.into_iter().collect();
    let mut program: Vec<char> = data.chars().collect();
    program.sort_by_cached_key(|cell| 0 - *values.get(cell).unwrap() as i32);

    walk_path(program, values)
}

//-----------------------------------------------------
// Questions.

q_impl!("2");

#[test]
fn a() {
    use pretty_assertions::assert_eq;

    assert_eq!(process_data_a(indoc!("oygbvr")), 6);
    assert_eq!(process_data_a(indoc!("roygbv")), 11);
    assert_eq!(process_data_a(indoc!("vbgyor")), 30);
    assert_eq!(process_data_a(indoc!("vvvvvv")), 35);
}

#[test]
fn b() {
    use pretty_assertions::assert_eq;

    assert_eq!(process_data_b(indoc!("rybryb")), 32);
    assert_eq!(process_data_b(indoc!("vrvbvg")), 33);
    assert_eq!(process_data_b(indoc!("groovyyoyo")), 55);
    assert_eq!(process_data_b(indoc!("roygbvroygbvroygbv")), 103);
}
