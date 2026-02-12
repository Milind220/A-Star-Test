use macroquad::prelude::*;

const CELL: f32 = 20.0;
const COLS: usize = 40;
const ROWS: usize = 30;

#[macroquad::main("pathfinder_test")]
async fn main() {
    // 0 = empty, 1 = wall
    let mut grid = vec![vec![0u8; COLS]; ROWS];

    // place some rectangular obstacles: (row, col, height, width)
    let obstacles = vec![
        (5, 10, 8, 2),
        (3, 20, 2, 10),
        (15, 5, 3, 15),
    ];
    for (r, c, h, w) in &obstacles {
        for dr in 0..*h {
            for dc in 0..*w {
                if r + dr < ROWS && c + dc < COLS {
                    grid[r + dr][c + dc] = 1;
                }
            }
        }
    }

    loop {
        clear_background(BLACK);

        for row in 0..ROWS {
            for col in 0..COLS {
                let color = if grid[row][col] == 1 { DARKGRAY } else { Color::new(0.15, 0.15, 0.15, 1.0) };
                draw_rectangle(
                    col as f32 * CELL,
                    row as f32 * CELL,
                    CELL - 1.0,
                    CELL - 1.0,
                    color,
                );
            }
        }

        // TODO: draw start, goal, explored nodes, path here

        next_frame().await
    }
}
