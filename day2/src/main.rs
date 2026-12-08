fn main() {
    let input = include_str!("../input.txt");

    println!("p1 = {:?}", p1(input));
    println!("p2 = {:?}", p2(input));
}

fn p1(input: &str) -> u64 {
    let mut total = 0;
    let mut pattern = "roygbv".chars().cycle().skip(1);

    for color in input.trim().chars() {
        while let Some(next_color) = pattern.next() {
            total += 1;

            if color == next_color {
                break;
            }
        }
    }

    total
}

fn p2(input: &str) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_test() {
        assert_eq!(p1("obbvb"), 16);
        assert_eq!(p1("roygbv"), 11);
        assert_eq!(p1("vbgyor"), 30);
        assert_eq!(p1("vvvvvv"), 35);
    }

    #[test]
    #[ignore = "pending"]
    fn p2_test() {
        assert_eq!(p1("obbvb"), 16);
        assert_eq!(p1("roygbv"), 11);
        assert_eq!(p1("vbgyor"), 30);
        assert_eq!(p1("vvvvvv"), 35);
    }
}
