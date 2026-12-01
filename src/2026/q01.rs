//-----------------------------------------------------
// Setup.

use std::collections::HashMap;

use itertools::Itertools;

static INPUT: &str = include_str!("data/q01.data");

fn parse(data: &str) -> HashMap<u32, u32> {
    let mut counts: HashMap<u32, u32> = HashMap::new();
    for line in data.lines() {
        let value: u32 = line.parse().unwrap();
        let entry = counts.entry(value).or_default();
        *entry += 1;
    }
    counts
}

fn process_data_a(data: &str) -> u32 {
    let mut rv = 1;
    let counts = parse(data);

    for (&value, _) in counts
        .iter()
        .sorted_by_cached_key(|&(_, &v)| 0 - v as i32)
        .take(3)
    {
        rv *= value;
    }
    rv
}

fn process_data_b(data: &str) -> u32 {
    let mut rv = 1;
    let counts = parse(data);

    for (&value, _) in counts.iter().sorted_by_cached_key(|&(_, &v)| v).take(3) {
        rv *= value;
    }
    rv
}

//-----------------------------------------------------
// Questions.

q_impl!("1");

#[test]
fn a() {
    use pretty_assertions::assert_eq;

    assert_eq!(
        process_data_a(indoc!(
            "57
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
             76
             "
        )),
        186276
    );
}

#[test]
fn b() {
    use pretty_assertions::assert_eq;

    assert_eq!(
        process_data_b(indoc!(
            "57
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
             76
             "
        )),
        193050
    );
}
