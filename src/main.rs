use macroquad::prelude::*;

const CELL: f32 = 20.0;
const WIDTH: usize = 800;
const HEIGHT: usize = 600;

#[macroquad::main("pathfinder_test")]
async fn main() {
    // 0 = empty, 1 = wall
    let mut grid = vec![vec![0u8; WIDTH]; HEIGHT];

    // place some rectangular obstacles: (row, col, height, width)
    let obstacles = vec![
        (100, 200, 160, 40),
        (60, 400, 40, 400),
        (300, 100, 60, 300),
    ];
    for (r, c, h, w) in &obstacles {
        for dr in 0..*h {
            for dc in 0..*w {
                if r + dr < HEIGHT && c + dc < WIDTH {
                    grid[r + dr][c + dc] = 1;
                }
            }
        }
    }

    loop {
        clear_background(BLACK);

        for row in 0..HEIGHT {
            for col in 0..WIDTH{
                let color = if grid[row][col] == 1 { DARKGRAY } else { Color::new(0.15, 0.15, 0.15, 1.0) };
                draw_rectangle(
                    col as f32,
                    row as f32,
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
