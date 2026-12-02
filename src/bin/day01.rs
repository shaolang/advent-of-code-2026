use std::collections::HashMap;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data = std::fs::read_to_string("./resources/day01.txt")?;
    let counts = count_occurrences(data.lines());

    let top_three = take_first_three(&counts, |(_, v1), (_, v2)| v2.cmp(v1));
    let bottom_three = take_first_three(&counts, |(_, v1), (_, v2)| v1.cmp(v2));

    println!("   product of top three: {:>10}", top_three.iter().product::<u32>());
    println!("product of bottom three: {:>10}", bottom_three.iter().product::<u32>());
    Ok(())
}

fn count_occurrences(lines: std::str::Lines<'_>) -> HashMap<u32, u16> {
    lines.map(|s| s.parse::<u32>().unwrap()).fold(
        HashMap::new(),
        |mut acc: HashMap<u32, u16>, v| {
            if let Some(x) = acc.get_mut(&v) {
                *x += 1;
            } else {
                acc.insert(v, 1);
            }
            acc
        },
    )
}

fn take_first_three<F>(m: &HashMap<u32, u16>, sort_fn: F) -> Vec<u32>
where
    F: FnMut(&(u32, u16), &(u32, u16)) -> std::cmp::Ordering,
{
    let mut entries: Vec<(u32, u16)> = m.iter().map(|(k, v)| (*k, *v)).collect();
    entries.sort_by(sort_fn);
    entries.into_iter().take(3).map(|(k, _)| k).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_occurrences() {
        let nums = &[
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];
        let str_nums = nums.iter().map(u32::to_string).collect::<Vec<String>>().join("\n");
        let actual = count_occurrences(str_nums.lines());

        assert_eq!(actual.get(&57).unwrap(), &6);
        assert_eq!(actual.get(&76).unwrap(), &4);
        assert_eq!(actual.get(&43).unwrap(), &5);
    }

    #[test]
    fn test_take_first_three_top_three() {
        let m = HashMap::from_iter([(57, 6), (76, 4), (43, 5), (45, 2), (78, 3), (55, 1)]);
        let actual = take_first_three(&m, |(_, v1), (_, v2)| v2.cmp(v1));
        assert_eq!(actual, &[57, 43, 76]);
    }

    #[test]
    fn test_take_first_three_bottom_three() {
        let m = HashMap::from_iter([(57, 6), (76, 4), (43, 5), (45, 2), (78, 3), (55, 1)]);
        let actual = take_first_three(&m, |(_, v1), (_, v2)| v1.cmp(v2));
        assert_eq!(actual, &[55, 45, 78]);
    }
}
