use itertools::Itertools;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let result = input
        .lines()
        .counts_by(|l| l.parse::<usize>().unwrap())
        .into_iter()
        .k_largest_by(3, |(_, a), (_, b)| a.cmp(b))
        .fold(1, |total, (id, _)| total * id);

    Ok(result.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        // todo!("haven't built test yet");
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        assert_eq!("186276", process(input)?);
        Ok(())
    }
}
