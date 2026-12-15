use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{self, char, space0},
    combinator::value,
    multi::separated_list1,
    sequence::{delimited, preceded, separated_pair},
};

use crate::button::Button::{self, *};

pub(crate) fn buttons(input: &str) -> IResult<&str, Vec<Button>> {
    separated_list1(space0, button).parse(input)
}

fn append(input: &str) -> IResult<&str, Button> {
    complete::i32.map(Append).parse(input)
}

fn multiply(input: &str) -> IResult<&str, Button> {
    preceded(char('*'), complete::i32)
        .map(Multiply)
        .parse(input)
}

fn divide(input: &str) -> IResult<&str, Button> {
    preceded(char('/'), complete::i32).map(Divide).parse(input)
}

fn replace(input: &str) -> IResult<&str, Button> {
    separated_pair(complete::i32, tag("->"), complete::i32)
        .map(|(from, to)| Replace { from, to })
        .parse(input)
}

fn octal(input: &str) -> IResult<&str, Button> {
    value(Octal, tag("oct")).parse(input)
}

fn backspace(input: &str) -> IResult<&str, Button> {
    value(Backspace, tag("bksp")).parse(input)
}

pub(crate) fn button(input: &str) -> IResult<&str, Button> {
    delimited(
        char('['),
        alt((octal, backspace, replace, multiply, divide, append)),
        char(']'),
    )
    .parse(input)
}

#[cfg(test)]
mod tests {
    use crate::button::PressAll;

    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("[oct]", Octal)]
    #[case("[bksp]", Backspace)]
    #[case("[9]", Append(9))]
    #[case("[*3]", Multiply(3))]
    #[case("[/2]", Divide(2))]
    #[case("[4->6]", Replace { from: 4, to: 6 })]
    #[trace]
    fn test_button(#[case] input: &str, #[case] expected: Button) {
        assert_eq!(button(input).unwrap().1, expected);
    }

    #[rstest]
    #[case(1, "[9][oct][bksp]")]
    #[case(2, "[9][/2][/2]")]
    #[case(4, "[9][/2]")]
    #[case(5, "[9][oct][/2]")]
    #[case(8, "[9][*9][bksp]")]
    #[case(9, "[9]")]
    #[case(11, "[9][oct]")]
    #[case(13, "[9][oct][oct]")]
    #[case(36, "[9][/2][*9]")]
    #[case(40, "[9][*9][/2]")]
    #[case(49, "[9][9][/2]")]
    #[case(81, "[9][*9]")]
    #[case(89, "[9][*9][1->9]")]
    #[case(99, "[9][9]")]
    #[case(119, "[9][oct][9]")]
    #[case(121, "[9][*9][oct]")]
    #[case(143, "[9][9][oct]")]
    #[case(729, "[9][*9][*9]")]
    #[case(819, "[9][*9][9]")]
    #[case(891, "[9][9][*9]")]
    #[case(999, "[9][9][9]")]
    #[test_log::test]
    fn test_buttons(#[case] expected: i32, #[case] input: &str) {
        use tracing::info;

        info!(?input);
        let (_, buttons) = buttons(input).unwrap();
        let actual = buttons.press_all(0);
        assert_eq!(expected, actual);
    }
}
