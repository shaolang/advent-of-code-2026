fn main() -> Result<(), Box<dyn std::error::Error>> {
    let s = std::fs::read_to_string("./resources/day03.txt")?;
    let forest = Forest::new(&s);

    println!("Number of squares: {}", forest.count_squares());

    Ok(())
}

#[derive(Debug, PartialEq)]
struct Forest {
    m: Vec<Vec<i32>>,
}

impl Forest {
    fn new(s: &str) -> Self {
        let m = s
            .lines()
            .into_iter()
            .map(|line| {
                line.char_indices()
                    .filter_map(|(i, c)| if c == '#' { Some(i as i32) } else { None })
                    .collect::<Vec<i32>>()
            })
            .collect();

        Self { m }
    }

    fn count_squares(&self) -> i32 {
        self.m
            .iter()
            .enumerate()
            .map(|(i, row)| {
                generate_pairs(row)
                    .iter()
                    .map(|(start, end)| {
                        if let Some(target_row) = self.m.get(i + (end - start) as usize) {
                            if target_row.contains(&start) && target_row.contains(&end) {
                                1
                            } else {
                                0
                            }
                        } else {
                            0
                        }
                    })
                    .sum::<i32>()
            })
            .sum()
    }
}

fn generate_pairs(row: &[i32]) -> Vec<(i32, i32)> {
    let n = row.len();
    if n < 2 {
        return vec![];
    }

    (0..(n - 1))
        .flat_map(|i| ((i + 1)..n).map(|j| (row[i], row[j])).collect::<Vec<(i32, i32)>>())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("#..#\n....\n....\n#..#", vec![vec![0, 3], vec![], vec![], vec![0, 3]])]
    #[case("...\n.##\n.##", vec![vec![], vec![1, 2], vec![1, 2]])]
    fn test_new(#[case] given: &str, #[case] m: Vec<Vec<i32>>) {
        let actual = Forest::new(given);
        let expected = Forest { m };

        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::empty(&[], vec![])]
    #[case::one_value(&[6], vec![])]
    #[case::two_values(&[1, 9], vec![(1, 9)])]
    #[case::three_values(&[0, 1, 3], vec![(0, 1), (0, 3), (1, 3)])]
    #[case::four_values(&[2, 5, 9, 17], vec![(2, 5), (2, 9), (2, 17), (5, 9), (5, 17), (9, 17)])]
    fn test_generate_pairs(#[case] given: &[i32], #[case] expected: Vec<(i32, i32)>) {
        let actual = generate_pairs(given);

        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case("#...#\n.....\n.....\n.....\n#...#", 1)]
    #[case("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1)]
    #[case("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5)]
    #[case("#####\n#####\n#####\n#####\n#####", 30)]
    fn test_count_squares(#[case] given: &str, #[case] expected: i32) {
        let forest = Forest::new(given);

        assert_eq!(forest.count_squares(), expected);
    }
}
