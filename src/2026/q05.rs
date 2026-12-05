//-----------------------------------------------------
// Setup.

use std::collections::HashSet;

use enumset::{EnumSet, EnumSetType};
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{digit1, space1},
    multi::separated_list1,
    sequence::{delimited, preceded},
};

static INPUT: &str = include_str!("data/q05.data");

#[derive(Debug, EnumSetType)]
enum Operator {
    APPEND(i32),
    MULTIPLY(i32),
    DIVIDE(i32),
    REPLACE(String, String),
    OCTAL,
    BACKSPACE,
}

impl Operator {
    fn run(&self, value: &mut i32) {
        match self {
            Operator::APPEND(x) => *value = *value * 10 + x,
            Operator::MULTIPLY(x) => *value *= x,
            Operator::DIVIDE(x) => *value /= x,
            Operator::REPLACE(a, b) => {
                *value = format!("{:o}", value).replace(a, b).parse().unwrap()
            }
            Operator::OCTAL => *value = format!("{:o}", value).parse().unwrap(),
            Operator::BACKSPACE => *value /= 10,
        }
    }
}

fn append(i: &str) -> IResult<&str, Operator> {
    let (input, digit) = digit1.parse_complete(i)?;
    Ok((input, Operator::APPEND(digit.parse().unwrap())))
}

fn multiply(i: &str) -> IResult<&str, Operator> {
    let (input, digit) = preceded(tag("*"), digit1).parse_complete(i)?;
    Ok((input, Operator::MULTIPLY(digit.parse().unwrap())))
}

fn divide(i: &str) -> IResult<&str, Operator> {
    let (input, digit) = preceded(tag("/"), digit1).parse_complete(i)?;
    Ok((input, Operator::DIVIDE(digit.parse().unwrap())))
}

fn replace(i: &str) -> IResult<&str, Operator> {
    let (input, (first, _, second)) = (digit1, tag("->"), digit1).parse_complete(i)?;
    Ok((
        input,
        Operator::REPLACE(first.to_string(), second.to_string()),
    ))
}

fn octal(i: &str) -> IResult<&str, Operator> {
    let (input, _) = tag("oct").parse_complete(i)?;
    Ok((input, Operator::OCTAL))
}
fn backspace(i: &str) -> IResult<&str, Operator> {
    let (input, _) = tag("bksp").parse_complete(i)?;
    Ok((input, Operator::BACKSPACE))
}

fn operator(i: &str) -> IResult<&str, Operator> {
    let (input, operator) = alt((
        delimited(tag("["), append, tag("]")),
        delimited(tag("["), multiply, tag("]")),
        delimited(tag("["), divide, tag("]")),
        delimited(tag("["), replace, tag("]")),
        delimited(tag("["), octal, tag("]")),
        delimited(tag("["), backspace, tag("]")),
    ))
    .parse_complete(i)?;
    Ok((input, operator))
}

fn parse(i: &str) -> IResult<&str, Vec<Operator>> {
    let (input, operators) = (separated_list1(space1, operator)).parse_complete(i)?;
    Ok((input, operators))
}

fn process_data_a(data: &str) -> i32 {
    let (remaining, operators) = parse(data).unwrap();
    println!("Remaining: {}", remaining);
    println!("{:?}", operators);
    let mut numbers = HashSet::new();
    numbers.insert(0);
    for i in 1..=3 {
        let mut new = HashSet::new();
        for permutation in operators {
            for value in numbers {
                println!("{:?}", permutation);
                // Figure out the value displayed for this permutation!
                for op in permutation {
                    op.run(&mut value);
                }
                new.insert(value);
            }
        }
        numbers.extend(new);
    }
    println!("{:?}", numbers);
    numbers.iter().sum()
}

fn process_data_b(data: &str) -> usize {
    let rv = 0;
    for _line in data.lines() {
        // Do something
    }
    rv
}

//-----------------------------------------------------
// Questions.

q_impl!("5");

#[test]
fn a() {
    use pretty_assertions::assert_eq;

    assert_eq!(
        process_data_a(indoc!("[9] [*9] [/2] [1->9] [oct] [bksp]")),
        4268
    );
}

#[test]
fn b() {
    use pretty_assertions::assert_eq;

    assert_eq!(process_data_b(indoc!("")), 0);
}
