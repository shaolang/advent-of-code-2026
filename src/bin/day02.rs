fn main() -> Result<(), Box<dyn std::error::Error>> {
    let program = std::fs::read_to_string("./resources/day02.txt")?;

    println!("  Original program distance: {}", calculate_distance(program.trim()));
    println!("Rearranged program distance: {}", calculate_distance(rearrange(&program).trim()));
    Ok(())
}

fn calculate_distance(program: &str) -> usize {
    let mut waypoints = Waypoints::default();

    program
        .chars()
        .fold(0usize, |acc, c| acc + waypoints.by_ref().take_while(|v| *v != c).count() + 1)
}

fn rearrange(program: &str) -> String {
    "rvbgyo"
        .chars()
        .map(|c| program.chars().filter(|v| *v == c).collect::<String>())
        .collect::<Vec<_>>()
        .join("")
}

#[derive(Default)]
struct Waypoints {
    curr: usize,
}

impl Iterator for Waypoints {
    type Item = char;

    fn next(&mut self) -> Option<Self::Item> {
        const PATTERN: &str = "roygbv";
        self.curr = if self.curr == 5 { 0 } else { self.curr + 1 };

        PATTERN.chars().nth(self.curr)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("obbvb", 16)]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn test_calculate_distance(#[case] program: &str, #[case] expected: usize) {
        assert_eq!(calculate_distance(program), expected);
    }

    #[rstest]
    #[case("rybryb", 32)]
    #[case("vrvbvg", 33)]
    #[case("grooyvyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn test_rearrange(#[case] program: &str, #[case] expected_distance: usize) {
        let program = dbg!(rearrange(program));
        assert_eq!(calculate_distance(&program), expected_distance);
    }
}
