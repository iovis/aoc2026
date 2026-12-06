use day1::{p1, p2};

fn main() {
    let input = include_str!("../input.txt");

    println!("p1 = {:?}", p1(input));
    println!("p2 = {:?}", p2(input));
}
