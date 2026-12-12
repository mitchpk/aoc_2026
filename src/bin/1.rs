use std::collections::HashMap;

fn main() {
    let input = include_str!("../../inputs/1.txt");
    let ids = input
        .trim()
        .split('\n')
        .map(|id| id.parse().unwrap())
        .collect::<Vec<i32>>();

    let mut occurrence: HashMap<i32, i32> = HashMap::new();
    for id in &ids {
        *occurrence.entry(*id).or_default() += 1;
    }

    let mut occ_vec = occurrence.into_iter().collect::<Vec<_>>();
    occ_vec.sort_by(|a, b| b.1.cmp(&a.1));

    let top_answer = &occ_vec.iter().take(3).map(|v| v.0).product::<i32>();
    let bottom_answer = &occ_vec.iter().rev().take(3).map(|v| v.0).product::<i32>();

    println!("Top three multiply to {}", top_answer);
    println!("Bottom three multiply to {}", bottom_answer);
}
