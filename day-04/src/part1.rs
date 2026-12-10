#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let barcodes = input.lines();

    let total = barcodes.map(min_instructions).sum::<usize>();
    Ok(total.to_string())
}

#[tracing::instrument]
pub fn process_barcode(barcode: &str) -> miette::Result<usize> {
    let instructions = min_instructions(barcode);
    Ok(instructions)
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
        "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???",
        "16"
    )]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??", 4)]
    #[case("??b?????", 1)]
    #[case("???", 1)]
    #[trace]
    fn test_process_barcode(
        #[case] input: &str,
        #[case] expected: usize,
    ) -> miette::Result<()> {
        assert_eq!(expected, process_barcode(input)?);
        Ok(())
    }
}
