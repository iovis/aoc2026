use std::collections::HashMap;

fn main() {
    let input = include_str!("../input.txt");

    println!("p1 = {:?}", p1(input));
    println!("p2 = {:?}", p2(input));
}

trait TimesExt: Sized {
    fn times(&self, f: impl FnMut(Self));
}

impl TimesExt for usize {
    fn times(&self, mut f: impl FnMut(Self)) {
        for i in 0..*self {
            f(i);
        }
    }
}

fn p1(input: &str) -> u64 {
    let mut tally: HashMap<&str, u64> = HashMap::new();
    for line in input.lines() {
        *tally.entry(line).or_default() += 1;
    }

    let mut total = 1;
    3.times(|_| {
        let (&key, _) = tally.iter().max_by_key(|(_, count)| **count).unwrap();
        total *= key.parse::<u64>().unwrap();
        tally.remove(key);
    });

    total
}

fn p2(input: &str) -> u64 {
    let mut tally: HashMap<&str, u64> = HashMap::new();
    for line in input.lines() {
        *tally.entry(line).or_default() += 1;
    }

    let mut total = 1;
    3.times(|_| {
        let (&key, _) = tally.iter().min_by_key(|(_, count)| **count).unwrap();
        total *= key.parse::<u64>().unwrap();
        tally.remove(key);
    });

    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_test() {
        #[rustfmt::skip]
        let input = concat!(
            "57\n",
            "57\n",
            "55\n",
            "57\n",
            "76\n",
            "78\n",
            "57\n",
            "45\n",
            "43\n",
            "78\n",
            "43\n",
            "76\n",
            "43\n",
            "78\n",
            "57\n",
            "45\n",
            "57\n",
            "76\n",
            "43\n",
            "43\n",
            "76\n"
        );

        assert_eq!(p1(input), 186_276);
    }

    #[test]
    fn p2_test() {
        #[rustfmt::skip]
        let input = concat!(
            "57\n",
            "57\n",
            "55\n",
            "57\n",
            "76\n",
            "78\n",
            "57\n",
            "45\n",
            "43\n",
            "78\n",
            "43\n",
            "76\n",
            "43\n",
            "78\n",
            "57\n",
            "45\n",
            "57\n",
            "76\n",
            "43\n",
            "43\n",
            "76\n"
        );

        assert_eq!(p2(input), 193_050);
    }
}
