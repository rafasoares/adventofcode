use std::collections::{HashSet, VecDeque};

use crate::parsing::buttons;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let (_, buttons) = buttons(input).unwrap();

    let mut visited = HashSet::from([0]);
    let mut queue = VecDeque::from([0]);

    while let Some(value) = queue.pop_front() {
        queue.extend(
            buttons
                .iter()
                .map(|&btn| btn.press(value))
                .filter(|&v| v <= 9999 && visited.insert(v)),
        );
    }

    let result: i32 = visited.iter().sum();

    Ok(result.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("[9] [*9] [/2] [1->9] [oct] [bksp]", "35332647")]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
