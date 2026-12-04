//-----------------------------------------------------
// Setup.

use derive_more::Display;
use itertools::Itertools;

static INPUT: &str = include_str!("data/q04.data");

#[derive(Debug, Display, Copy, Clone, Eq, PartialEq)]
enum COLOUR {
    RED,
    ORANGE,
    YELLOW,
    GREEN,
    BLUE,
    VIOLET,
}

impl COLOUR {
    fn parse(c: char) -> Option<COLOUR> {
        match c {
            'r' => Some(COLOUR::RED),
            'o' => Some(COLOUR::ORANGE),
            'y' => Some(COLOUR::YELLOW),
            'g' => Some(COLOUR::GREEN),
            'b' => Some(COLOUR::BLUE),
            'v' => Some(COLOUR::VIOLET),
            _ => None,
        }
    }
}

// impl Display for COLOUR {
//     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//         match self {
//             COLOUR::RED => f.write_char('r'),
//             COLOUR::ORANGE => f.write_char('o'),
//             COLOUR::YELLOW => f.write_char('y'),
//             COLOUR::GREEN => f.write_char('g'),
//             COLOUR::BLUE => f.write_char('b'),
//             COLOUR::VIOLET => f.write_char('v'),
//         }
//     }
// }

fn get_shortest_length(values: &[Option<COLOUR>]) -> usize {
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
        let values: Vec<_> = barcode.chars().map(|c| COLOUR::parse(c)).collect();
        rv += get_shortest_length(&values);
    }
    rv
}

fn process_data_b(data: &str) -> usize {
    let values: Vec<_> = data
        .chars()
        .filter(|&c| c != '\n')
        .map(|c| COLOUR::parse(c))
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
