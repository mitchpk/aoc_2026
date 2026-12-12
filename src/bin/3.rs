fn main() {
    let input = include_str!("../../inputs/3.txt");
    let tree_grid: Vec<bool> = input.trim()
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| c == '#')
        .collect();

    let width = input.find('\n').unwrap();
    let height = tree_grid.len() / width;
    println!("Width: {}", width);
    println!("Height: {}", tree_grid.len() / width);

    let tree_at = |x: usize, y: usize| { tree_grid[x + y * width] };

    let mut found_squares = 0;
    for pos in 0..tree_grid.len() {
        if !tree_grid[pos] { continue; }

        // Pos is potentially the top-left corner of a square
        let x = pos % width;
        let y = pos / width;

        // The square could be any size fitting the remainder of the forest
        let max_side_length = (width - x).min(height - y) - 1;
        for side_length in 1..=max_side_length {
            if tree_at(x + side_length, y)
                && tree_at(x, y + side_length)
                && tree_at(x + side_length, y + side_length) {
                found_squares += 1;
            }
        }
    }

    println!("Found squares: {}", found_squares);

    let mut found_rotated = 0;
    for pos in 0..tree_grid.len() {
        let x = pos % width;
        let y = pos / width;

        // Now, the square corners could be anywhere around the boundary of side_length
        let max_side_length = (width - x).min(height - y) - 1;
        for side_length in 1..=max_side_length {
            for rotation in 0..side_length {
                if tree_at(x + rotation, y) // top left rotated
                    && tree_at(x + side_length, y + rotation) // top right rotated
                    && tree_at(x, y + side_length - rotation) // bottom left rotated
                    && tree_at(x + side_length - rotation, y + side_length) { // bottom right rotated
                    found_rotated += 1;
                }
            }
        }
    }

    println!("Found rotated squares: {}", found_rotated);
}
