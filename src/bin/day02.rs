fn main() -> Result<(), Box<dyn std::error::Error>> {
    let program = std::fs::read_to_string("./resources/day02.txt")?;

    println!("  Original program distance: {}", calculate_distance(program.trim()));
    println!("Rearranged program distance: {}", calculate_distance(rearrange(&program).trim()));
    Ok(())
}

fn calculate_distance(program: &str) -> usize {
    let mut total_distance = 0usize;
    const PATTERN: &str = "roygbv";
    let mut waypoints = format!("{PATTERN}{PATTERN}").split_at(1).1.to_string();

    for c in program.chars() {
        let wps = waypoints.clone();
        let Some((xs, wps)) = wps.split_once(c) else {
            break;
        };
        waypoints = format!("{wps}{PATTERN}");
        total_distance += xs.len() + 1;
    }
    total_distance
}

fn rearrange(program: &str) -> String {
    "rvbgyo"
        .chars()
        .map(|c| program.chars().filter(|v| *v == c).collect::<String>())
        .collect::<Vec<_>>()
        .join("")
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("obbvb", 16)]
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
