#[tracing::instrument]
pub fn process(_input: &str) -> miette::Result<String> {
    todo!("{{project-name}} - part 2");
}

#[cfg(test)]
mod tests {
    use rstest::rstest;
    use super::*;

    #[rstest]
    #[case("", "")]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
