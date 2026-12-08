#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let mut waypoints = "oygbv".chars();
    let program = input.trim();
    let loss = waypoints
        .position(|w| program.contains(w))
        .map_or(0, |p| 5 - p);

    let distance = program.len() * 6 - loss;

    Ok(distance.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("rybryb", "32")]
    #[case("vrvbvg", "33")]
    #[case("groovyyoyo", "55")]
    #[case("roygbvroygbvroygbv", "103")]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
