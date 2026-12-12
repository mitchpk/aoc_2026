fn main() {
    let input = include_str!("../../inputs/2.txt");
    let steps: Vec<_> = input.trim().chars().collect();
    let waypoints = "roygbv";
    let mut pos = 0;
    for s in &steps {
        pos += waypoints.chars()
            .cycle()
            .skip(pos % 6 + 1)
            .take_while(|wp| *wp != *s)
            .count() + 1;
    }

    println!("Final position: {}", pos);

    let furthest_distance = steps.len() * 6 - 5;
    println!("Furthest distance: {}", furthest_distance);
}
