fn main() -> Result<(), Box<dyn std::error::Error>> {
    let program = std::fs::read_to_string("./resources/day02.txt")?;

    println!("Total distance: {}", calculate_distance(program.trim()));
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

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("obbvb", 16)]
    fn basic_calculate_distance(#[case] program: &str, #[case] expected: usize) {
        assert_eq!(calculate_distance(program), expected);
    }
}
