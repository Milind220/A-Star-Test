# A* in Rust — Flight Guide

Offline-friendly. Work through each stage, only peek at hints if stuck.

---

## Stage 1: Grid & Obstacles (render a map)

**Goal:** Window shows a grid of cells. Some cells are walls.

**Data structures:**
- `Vec<Vec<u8>>` for the grid (0 = empty, 1 = wall) — simple and fine
- Constants for `ROWS`, `COLS`, `CELL_SIZE`

**Tasks:**
1. `cargo new astar && cd astar`
2. Add `macroquad = "0.4"` to Cargo.toml
3. Create the grid, stamp some rectangular obstacles in
4. In the game loop, draw each cell as a colored rectangle

**You already have the code for this from earlier. Get it compiling and running first.**

---

## Stage 2: Start & Goal

**Goal:** Place a start and goal cell on the grid. Render them in distinct colors (e.g. green and red).

**Tasks:**
1. Pick two `(row, col)` tuples — hardcode them for now
2. In your draw loop, check if the current cell is start or goal and color accordingly
3. Make sure they're not placed on walls

**Hint if stuck:**

```
Just add two variables before the loop:

    let start = (1, 1);
    let goal = (ROWS - 2, COLS - 2);

Then in your draw loop add checks before the default color:

    let color = if (row, col) == start {
        GREEN
    } else if (row, col) == goal {
        RED
    } else if grid[row][col] == 1 {
        DARKGRAY
    } else {
        Color::new(0.15, 0.15, 0.15, 1.0)
    };
```

---

## Stage 3: Data structures for A*

**Goal:** Set up the containers you need before writing the algorithm.

You need to track:
- **Open set** — nodes to explore, ordered by lowest f score
- **Closed set** — nodes already fully explored
- **g score** — cheapest known cost from start to each node
- **parent map** — how you got to each node (for path reconstruction)

**What to use (simple, not optimized):**

| Thing | Data structure | Why |
|-------|---------------|-----|
| Open set | `BinaryHeap` | Gives you the min-f node fast |
| Closed set | `HashSet<(usize, usize)>` | O(1) "have I visited this?" |
| g scores | `HashMap<(usize, usize), f32>` | Sparse, only stores visited |
| parents | `HashMap<(usize, usize), (usize, usize)>` | node → parent |

**The BinaryHeap catch:**

Rust's `BinaryHeap` is a **max-heap**. You need a min-heap. Two options:

1. Wrap in `std::cmp::Reverse` 
2. Store negative f scores (hacky but works)

You'll want a struct for nodes in the heap:

```
Think about what fields this struct needs:
- position (row, col)
- f score

That's it. g score lives in your HashMap, not in the heap node.
```

**Hint if very stuck on the Reverse/Ord thing:**

```
use std::cmp::Ordering;

#[derive(Clone, PartialEq)]
struct Node {
    pos: (usize, usize),
    f: f32,
}

// We need Eq even though f32 isn't Eq — for a simple grid this is fine
impl Eq for Node {}

impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering {
        // FLIP the ordering so BinaryHeap behaves as min-heap
        other.f.partial_cmp(&self.f).unwrap_or(Ordering::Equal)
    }
}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
```

**Imports you'll need:**

```
use std::collections::{BinaryHeap, HashMap, HashSet};
```

---

## Stage 4: Neighbors function

**Goal:** Given a cell `(row, col)`, return its valid neighbors.

**Rules:**
- 4-directional (up/down/left/right) to start. Diagonals later if you want.
- Must be within grid bounds
- Must not be a wall

**Tasks:**
1. Write a function: `fn neighbors(pos, grid) -> Vec<(usize, usize)>`
2. Think about bounds checking — `usize` can't go negative, so check before subtracting

**Hint:**

```
Think of it as: try all 4 directions, keep the valid ones.

The directions are: (-1,0), (1,0), (0,-1), (0,1)

But since you're using usize, you can't just add -1.
Convert to isize, do the math, check >= 0 and < bounds, convert back.
```

**Bigger hint if stuck:**

```
fn neighbors(pos: (usize, usize), grid: &Vec<Vec<u8>>) -> Vec<(usize, usize)> {
    let (r, c) = (pos.0 as isize, pos.1 as isize);
    let dirs = [(-1, 0), (1, 0), (0, -1), (0, 1)];
    let rows = grid.len() as isize;
    let cols = grid[0].len() as isize;

    dirs.iter()
        .map(|(dr, dc)| (r + dr, c + dc))
        .filter(|(nr, nc)| {
            *nr >= 0 && *nc >= 0 && *nr < rows && *nc < cols
                && grid[*nr as usize][*nc as usize] != 1
        })
        .map(|(nr, nc)| (nr as usize, nc as usize))
        .collect()
}
```

---

## Stage 5: Heuristic

**Goal:** Write the heuristic function.

Manhattan distance. One line.

```
fn heuristic(a: (usize, usize), b: (usize, usize)) -> f32
```

**Hint:**

```
The absolute difference in rows + absolute difference in cols.
Cast to f32.

    (a.0 as f32 - b.0 as f32).abs() + (a.1 as f32 - b.1 as f32).abs()
```

---

## Stage 6: The actual A* loop

**Goal:** Implement the search. Don't worry about visualization yet — just find the path.

**Recap of the algorithm:**

```
1. Init: push start into open, set g[start] = 0
2. Pop lowest-f node from open
3. If it's the goal → reconstruct path → done
4. Add it to closed
5. For each neighbor:
   - skip if in closed
   - compute tentative_g = g[current] + 1
   - if tentative_g < g[neighbor] (default infinity):
     - update g[neighbor]
     - set parent[neighbor] = current
     - push neighbor into open with f = tentative_g + h(neighbor, goal)
6. Repeat from 2
```

**Implementation notes:**
- For "default infinity": `*g_score.get(&neighbor).unwrap_or(&f32::INFINITY)`
- It's fine to push duplicates into the BinaryHeap — just skip nodes that are already in closed when you pop them. This avoids needing decrease-key.
- Cost between adjacent cells is just `1.0`

**Tasks:**
1. Write this as a function that takes `grid`, `start`, `goal`
2. Return `Option<Vec<(usize, usize)>>` — None if no path
3. Test it by printing the path length

**Hint on the pop-and-skip pattern:**

```
while let Some(current) = open.pop() {
    if closed.contains(&current.pos) {
        continue;  // stale entry, skip it
    }
    // ... rest of algorithm
}
```

**Hint on path reconstruction:**

```
fn reconstruct(parents: &HashMap<(usize, usize), (usize, usize)>, goal: (usize, usize)) -> Vec<(usize, usize)> {
    let mut path = vec![goal];
    let mut current = goal;
    while let Some(&parent) = parents.get(&current) {
        path.push(parent);
        current = parent;
    }
    path.reverse();
    path
}
```

---

## Stage 7: Visualize the result

**Goal:** Draw the final path and explored nodes on the grid.

**Tasks:**
1. Run A* before the game loop (for now), get back the path
2. Also collect which nodes were in the closed set (your explored nodes)
3. In the draw loop, layer colors:
   - Walls → dark gray
   - Closed/explored → something dim like dark blue
   - Path → bright yellow or orange
   - Start → green
   - Goal → red

**Hint:** Modify your A* function to return both the path AND the closed set:

```
fn astar(...) -> (Option<Vec<(usize, usize)>>, HashSet<(usize, usize)>)
```

---

## Stage 8 (bonus): Animate the search

**Goal:** Instead of running A* all at once, step through it one iteration per frame so you can watch it explore.

**Approach:** Pull the A* state out of the function and into your main loop. Each frame, do one iteration (pop one node, process its neighbors). Draw the current state of open/closed sets.

**Hint on structure:**

```
// Before the loop, set up A* state:
let mut open = BinaryHeap::new();
let mut closed = HashSet::new();
let mut g_score = HashMap::new();
let mut parents = HashMap::new();
let mut path: Option<Vec<(usize, usize)>> = None;
// ... init start node ...

loop {
    // === A* step ===
    if path.is_none() {
        if let Some(current) = open.pop() {
            // one iteration of A* here
            // if goal found, set path = Some(reconstruct(...))
        }
    }

    // === Draw ===
    clear_background(BLACK);
    // draw grid, walls, closed set, open set, path, start, goal
    // use different colors for open (light blue?) vs closed (dark blue?)

    next_frame().await
}
```

This is the satisfying part — you'll see the search fan out from start and converge on the goal.

---

## Stage 9 (bonus): Interactive placement

If you finish everything above and still have flight time:

- Click to toggle walls on/off
- Right-click to set start/goal
- Press space to run/reset

macroquad gives you `is_mouse_button_pressed()` and `mouse_position()` — divide by `CELL_SIZE` to get grid coordinates.

---

## Quick reference: Cargo.toml

```toml
[package]
name = "astar"
version = "0.1.0"
edition = "2021"

[dependencies]
macroquad = "0.4"
```

## Quick reference: imports

```rust
use macroquad::prelude::*;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::cmp::Ordering;
```

---

Good luck. Don't peek at the hints until you've tried it yourself for at least 10 min.
