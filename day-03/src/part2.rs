use glam::IVec2;
use itertools::Itertools;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let trees = input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars().enumerate().filter_map(move |(x, c)| {
                (c == '#').then_some(IVec2::new(x as i32, y as i32))
            })
        })
        .collect_vec();

    // dbg!(&trees);

    let squares = trees
        .iter()
        .array_combinations()
        .filter(|[a, b]| !(a.x < b.x && a.y <= b.y))
        .filter_map(|[&a, &b]| {
            let diff = b - a;
            let c = a + diff.perp();
            let d = c + diff;

            if [c, d].iter().all(|p| trees.contains(p)) {
                Some([a, b, c, d])
            } else {
                None
            }
        })
        .count();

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
        ".#...
....#
.....
#....
...#.",
        "1"
    )]
    #[case(
        "..#..
.....
#...#
.....
..#..",
        "1"
    )]
    #[case(
        "....#..
.......
#......
.......
......#
.......
..#....",
        "1"
    )]
    #[case(
        "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
        "6"
    )]
    #[case(
        "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
        "6"
    )]
    #[case(
        "#.###
.##.#
##.##
.#.#.
.##.#",
        "5"
    )]
    #[case(
        "#######
#######
#######
#######
#######
#######
#######",
        "196"
    )]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        println!("Input: \n{}", input);
        println!("Expected: {}", expected);

        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
