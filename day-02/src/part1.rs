#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let mut waypoints = "roygbv".chars().cycle().skip(1);
    let program = input.trim().chars();

    let distance = program
        .map(|i| waypoints.position(|w| w == i).unwrap() + 1)
        .sum::<usize>();

    Ok(distance.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("obbvb", "16")]
    #[case("roygbv", "11")]
    #[case("vbgyor", "30")]
    #[case("vvvvvv", "35")]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
