#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub(crate) enum Button {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace { from: i32, to: i32 },
    Octal,
    Backspace,
}

impl Button {
    pub(crate) fn press(&self, input: i32) -> i32 {
        match self {
            Button::Append(x) => input * 10 + x,
            Button::Multiply(x) => input * x,
            Button::Divide(x) => input / x,
            Button::Replace { from, to } => input
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap(),
            Button::Octal => format!("{:o}", input).parse().unwrap(),
            Button::Backspace => input / 10,
        }
    }
}

pub(crate) trait PressAll {
    fn press_all(self, input: i32) -> i32;
}

impl<'a, I> PressAll for I
where
    I: IntoIterator<Item = &'a Button>,
{
    fn press_all(self, input: i32) -> i32 {
        self.into_iter()
            .fold(input, |acc, button| button.press(acc))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[test]
    fn test_press_all() {
        let buttons =
            vec![Button::Append(2), Button::Multiply(3), Button::Backspace];
        assert_eq!(buttons.iter().press_all(1), 6);
        assert_eq!(buttons.press_all(1), 6);
    }

    #[rstest]
    #[case(1, Button::Append(9), 19)]
    #[case(2, Button::Multiply(3), 6)]
    #[case(3, Button::Divide(2), 1)]
    #[case(1424, Button::Replace { from: 4, to: 6 }, 1626)]
    #[case(123, Button::Octal, 173)]
    #[case(45, Button::Backspace, 4)]
    fn test_apply(
        #[case] input: i32,
        #[case] button: Button,
        #[case] expected: i32,
    ) {
        assert_eq!(button.press(input), expected);
    }
}
