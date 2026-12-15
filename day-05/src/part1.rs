use std::collections::BTreeSet;

use itertools::{Itertools, repeat_n};

use crate::{button::PressAll, parsing::buttons};

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let (_, buttons) = buttons(input).unwrap();

    let mut numbers = BTreeSet::new();

    for ops in buttons
        .iter()
        .permutations(1)
        .chain(repeat_n(buttons.iter(), 2).multi_cartesian_product())
        .chain(repeat_n(buttons.iter(), 3).multi_cartesian_product())
    {
        let result = ops.press_all(0);
        numbers.insert(result);
    }

    let result = numbers.iter().sum::<i32>();

    Ok(result.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("[9] [*9] [/2] [1->9] [oct] [bksp]", "4268")]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
