//-----------------------------------------------------
// Setup.

use derive_more::Display;
use itertools::Itertools;

static INPUT: &str = include_str!("data/q04.data");

#[derive(Debug, Display, Copy, Clone, Eq, PartialEq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    fn parse(c: char) -> Option<Color> {
        match c {
            'r' => Some(Color::Red),
            'o' => Some(Color::Orange),
            'y' => Some(Color::Yellow),
            'g' => Some(Color::Green),
            'b' => Some(Color::Blue),
            'v' => Some(Color::Violet),
            _ => None,
        }
    }
}

fn get_shortest_length(values: &[Option<Color>]) -> usize {
    let mut rv: usize = 0;

    for test_size in 1..=values.len() {
        let mut valid = true;
        for index in 0..=test_size {
            if !values
                .iter()
                .skip(index)
                .step_by(test_size)
                .filter(|colour| colour.is_some())
                .all_equal()
            {
                valid = false;
                break;
            }
        }
        if valid {
            rv += test_size;
            break;
        }
    }
    rv
}

fn process_data_a(data: &str) -> usize {
    let mut rv: usize = 0;
    for barcode in data.lines() {
        let values: Vec<_> = barcode.chars().map(Color::parse).collect();
        rv += get_shortest_length(&values);
    }
    rv
}

fn process_data_b(data: &str) -> usize {
    let values: Vec<_> = data
        .chars()
        .filter(|&c| c != '\n')
        .map(Color::parse)
        .collect();
    get_shortest_length(&values)
}

//-----------------------------------------------------
// Questions.

q_impl!("4");

#[test]
fn a() {
    use pretty_assertions::assert_eq;

    assert_eq!(process_data_a(indoc!("rgbrgbrgbr")), 3);
    assert_eq!(process_data_a(indoc!("?rv")), 2);
    assert_eq!(process_data_a(indoc!("o??v???y")), 5);
    assert_eq!(process_data_a(indoc!("??bg?v??")), 4);
    assert_eq!(process_data_a(indoc!("??b?????")), 1);
    assert_eq!(process_data_a(indoc!("???")), 1);
    assert_eq!(
        process_data_a(indoc!(
            "rgbrgbrgbr
             ?rv
             o??v???y
             ??bg?v??
             ??b?????
             ???"
        )),
        16
    );
}

#[test]
fn b() {
    use pretty_assertions::assert_eq;

    assert_eq!(
        process_data_b(indoc!(
            "rro??
             ?g
             ?g???
             ??r?????
             ??g?
             ??
             yy?v?o
             ???v
             b?g??
             ?y??v?or
             ????r?o
             ??
             ?????
             ?r??v?r"
        )),
        16
    );
}
