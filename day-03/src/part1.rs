use itertools::Itertools;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let input = input.trim();
    let width = input.lines().next().unwrap().len();
    let full_map = input.lines().flat_map(str::chars);
    let mut trees = full_map.positions(|c| c == '#');
    let mut squares = 0_usize;

    while let Some(top_left) = trees.next() {
        let line = top_left / width;

        squares += trees
            .clone()
            .take_while(|x| x / width == line)
            .filter_map(|top_right| {
                let distance = top_right - top_left;
                let bottom_line = line + distance;
                let bottom_left = bottom_line * width + top_left % width;
                let bottom_right = bottom_left + distance;

                if [bottom_left, bottom_right]
                    .iter()
                    .all(|x| trees.clone().contains(x))
                {
                    Some((top_left, top_right, bottom_left, bottom_right))
                } else {
                    None
                }
            })
            .count();
    }

    Ok(squares.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(
        "#...#
.....
.....
.....
#...#",
        "1"
    )]
    #[case(
        ".#..#
.....
.....
.#..#
.....",
        "1"
    )]
    #[case(
        ".....
.....
.##..
.##..
.....",
        "1"
    )]
    #[case(
        ".....
.....
.##..
.##..
.....",
        "1"
    )]
    #[case(
        "#.###
.##.#
##.##
.#.#.
.##.#",
        "1"
    )]
    #[case(
        "#..#
.##.
.##.
#..#",
        "2"
    )]
    #[case(
        "#...#
.....
..#.#
.....
#.#.#",
        "2"
    )]
    #[case(
        "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
        "2"
    )]
    #[case(
        ".##..
.##.#
.....
#.##.
..##.",
        "2"
    )]
    #[case(
        "#.#.#
.....
#.#.#
.....
#.#.#",
        "5"
    )]
    #[case(
        "#####
#####
#####
#####
#####",
        "30"
    )]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
