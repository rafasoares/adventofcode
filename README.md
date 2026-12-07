# Rafa Soares' Advent of Code

For a general description of the repo, see [this file in the
`main` branch](https://github.com/rafasoares/adventofcode/blob/main/README.md)

## Rust

This branch includes my solutions for the 2026 Advent of Code in Rust.

The basic structure and some helper scripts have been copied from
https://github.com/ChristopherBiscardi/advent-of-code, but the solutions are my
own.

Each day's solution is organized in its own package within the project, with
part1 and part2 as separate libraries within each package and a corresponding
binary.

To generate a new day's package, run `just create day-XX` where `XX` is the day
number. This will generate the package using `daily-template` and get the input
[^1].

To work on a day's solution, run `just work day-XX` where `XX` is the day number.
This will start a watcher that will automatically recompile, test, and lint the
code

[^1]: Make sure to have your `SESSION` environment variable set in a `.env` file.
