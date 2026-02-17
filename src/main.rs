use macroquad::prelude::*;

const WIDTH: usize = 800;
const HEIGHT: usize = 600;

struct Obstacle {
    x: usize,
    y: usize,
    h: usize,
    w: usize,
}

struct Node {
    walkable: bool,
    position: [usize; 2],  // Center position of node
}

struct Grid {
    node_size: usize,
    node_size_half: usize,
    grid_size_x: usize,
    grid_size_y: usize,
    nodes: Vec<Vec<Node>>,
}

impl Grid {

    fn new(mut node_size: usize, obstacles: &[Obstacle]) -> Self {
        if node_size % 2 != 0 { node_size += 1 }

        let grid_size_x = WIDTH / node_size;
        let grid_size_y = HEIGHT / node_size;
        let node_size_half = node_size / 2;

        let check_collision = |node_x: usize, node_y: usize| -> bool {
            for ob in obstacles {
                // AABB intersection check
                if node_x < ob.x + ob.w && node_x + node_size > ob.x &&
                   node_y < ob.y + ob.h && node_y + node_size > ob.y {
                    return false;
                }
            }
            true
        };

        let mut nodes: Vec<Vec<Node>> = Vec::with_capacity(grid_size_y);
        for y in 0..grid_size_y {
            let mut row: Vec<Node> = Vec::with_capacity(grid_size_x);
            for x in 0..grid_size_x {
                let node_x = x * node_size;
                let node_y = y * node_size;
                let node_mid_x = node_x + node_size_half;
                let node_mid_y = node_y + node_size_half;
                row.push(
                    Node{
                        walkable: check_collision(node_x, node_y),
                        position: [node_mid_x, node_mid_y],
                    }
                );
            }
            nodes.push(row);
        }
        
        Grid {
            node_size,
            node_size_half,
            grid_size_x,
            grid_size_y,
            nodes,
        }
    }
}

#[macroquad::main("pathfinder_test")]
async fn main() {
    let obstacles = vec![
        Obstacle{x: 100, y: 200, h: 160, w: 40},
        Obstacle{x: 60, y: 400, h: 40, w: 400},
        Obstacle{x: 300, y: 100, h: 60, w: 300},
    ];

    let grid = Grid::new(20, &obstacles);

    loop {
        clear_background(BLACK);
        for ob in &obstacles {
            draw_rectangle(
                ob.x as f32,
                ob.y as f32,
                ob.w as f32,
                ob.h as f32,
                DARKGRAY,
            );
        }
        for row in &grid.nodes {
            for node in row {
                let color = if node.walkable { color_u8!(0, 180, 0, 100) } else { color_u8!(180, 0, 0, 100) };
                draw_rectangle(
                    (node.position[0] - grid.node_size_half + 1) as f32,
                    (node.position[1] - grid.node_size_half + 1) as f32,
                    (grid.node_size - 2) as f32,
                    (grid.node_size - 2) as f32,
                    color
                );
            }
        }

        next_frame().await
    }
}
