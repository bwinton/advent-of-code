//-----------------------------------------------------
// Setup.

use std::collections::HashSet;

use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{digit1, space1},
    multi::separated_list1,
    sequence::{delimited, preceded},
};

static INPUT: &str = include_str!("data/q05.data");

#[derive(Debug)]
enum Operator {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace(String, String),
    Octal,
    Backspace,
}

impl Operator {
    fn run(&self, value: i32) -> i32 {
        let rv = match self {
            Operator::Append(x) => value * 10 + x,
            Operator::Multiply(x) => value * x,
            Operator::Divide(x) => value / x,
            Operator::Replace(a, b) => format!("{}", value).replace(a, b).parse().unwrap(),
            Operator::Octal => format!("{:o}", value).parse().unwrap(),
            Operator::Backspace => value / 10,
        };
        // We can't exceed four digits.
        if rv > 9999 { value } else { rv }
    }
}

fn append(i: &str) -> IResult<&str, Operator> {
    let (input, digit) = digit1.parse_complete(i)?;
    Ok((input, Operator::Append(digit.parse().unwrap())))
}

fn multiply(i: &str) -> IResult<&str, Operator> {
    let (input, digit) = preceded(tag("*"), digit1).parse_complete(i)?;
    Ok((input, Operator::Multiply(digit.parse().unwrap())))
}

fn divide(i: &str) -> IResult<&str, Operator> {
    let (input, digit) = preceded(tag("/"), digit1).parse_complete(i)?;
    Ok((input, Operator::Divide(digit.parse().unwrap())))
}

fn replace(i: &str) -> IResult<&str, Operator> {
    let (input, (first, _, second)) = (digit1, tag("->"), digit1).parse_complete(i)?;
    Ok((
        input,
        Operator::Replace(first.to_string(), second.to_string()),
    ))
}

fn octal(i: &str) -> IResult<&str, Operator> {
    let (input, _) = tag("oct").parse_complete(i)?;
    Ok((input, Operator::Octal))
}
fn backspace(i: &str) -> IResult<&str, Operator> {
    let (input, _) = tag("bksp").parse_complete(i)?;
    Ok((input, Operator::Backspace))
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
    let (_, operators) = parse(data).unwrap();
    let mut numbers = HashSet::new();
    numbers.insert(0);
    for _i in 1..=3 {
        let mut new = HashSet::new();
        for op in &operators {
            for &value in &numbers {
                // Figure out the value displayed for this permutation!
                let value = op.run(value);
                new.insert(value);
            }
        }
        numbers.extend(new);
    }
    numbers.iter().sum()
}

fn process_data_b(data: &str) -> i32 {
    let (_, operators) = parse(data).unwrap();
    let mut numbers = HashSet::new();
    numbers.insert(0);
    let mut prev_len = 0;
    while prev_len != numbers.len() {
        prev_len = numbers.len();
        let mut new = HashSet::new();
        for op in &operators {
            for &value in &numbers {
                // Figure out the value displayed for this permutation!
                let value = op.run(value);
                new.insert(value);
            }
        }
        numbers.extend(new);
    }
    numbers.iter().sum()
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

    assert_eq!(
        process_data_b(indoc!("[9] [*9] [/2] [1->9] [oct] [bksp]")),
        35_332_647
    );
}
