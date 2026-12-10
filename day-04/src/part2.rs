use itertools::Itertools;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let barcode = input.lines().join("");
    let instructions = min_instructions(&barcode);

    Ok(instructions.to_string())
}

fn min_instructions(barcode: &str) -> usize {
    (1..barcode.len())
        .find(|&len| fits_pattern(barcode, len))
        .unwrap_or(barcode.len())
}

fn fits_pattern(barcode: &str, pattern_length: usize) -> bool {
    for index in 0..pattern_length {
        let mut expected = None;

        for c in barcode[index..].chars().step_by(pattern_length) {
            if c == '?' {
                continue;
            }

            match expected {
                None => expected = Some(c),
                Some(color) if color != c => return false,
                _ => {}
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(
        "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r",
        "16"
    )]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
