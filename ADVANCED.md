# A* Advanced — If You Blasted Through the Basics

---

## 1: Random Obstacle Generation

Manually placing rectangles gets old. Here are a few approaches, increasing in quality.

### 1a: Random rectangles

Scatter N random rectangles of random size across the grid. Simple, gives you something different every run.

**Hint:**

```
use macroquad::rand::gen_range;

fn generate_obstacles(grid: &mut Vec<Vec<u8>>, count: usize) {
    for _ in 0..count {
        let r = gen_range(0, ROWS);
        let c = gen_range(0, COLS);
        let h = gen_range(2, 6);
        let w = gen_range(2, 8);
        for dr in 0..h {
            for dc in 0..w {
                if r + dr < ROWS && c + dc < COLS {
                    grid[r + dr][c + dc] = 1;
                }
            }
        }
    }
    // clear start and goal cells
}
```

### 1b: Maze-like generation (stretch goal)

Use recursive backtracking or randomized Prim's to generate a proper maze. This gives you long corridors and forces interesting pathfinding. Google "recursive backtracker maze generation" — it's surprisingly simple and the A* animation through a maze looks incredible.

### 1c: Perlin noise density

If you `cargo add noise`, you can generate organic-looking obstacle clusters based on a noise threshold. Feels more like terrain than random boxes.

---

## 2: Path Smoothing (Trace Cleanup)

This is directly relevant to PCB routing. Raw A* on a grid gives you staircase paths — all 90° steps. Real traces want to be smoother.

### 2a: Line-of-sight smoothing

The simplest approach. Walk the path and try to skip intermediate nodes:

```
Algorithm:
    smoothed = [path[0]]
    current = 0

    while current < len(path) - 1:
        // look ahead as far as possible
        farthest = current + 1
        for i in (current+2)..len(path):
            if line_of_sight(path[current], path[i], grid):
                farthest = i
        smoothed.push(path[farthest])
        current = farthest

    return smoothed
```

**The key function you need:** `line_of_sight(a, b, grid) -> bool`

This is basically Bresenham's line algorithm — walk pixels from a to b, return false if any cell is a wall.

**Hint for Bresenham:**

```
fn line_of_sight(a: (usize, usize), b: (usize, usize), grid: &Vec<Vec<u8>>) -> bool {
    let (mut x0, mut y0) = (a.0 as isize, a.1 as isize);
    let (x1, y1) = (b.0 as isize, b.1 as isize);
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;

    loop {
        if grid[x0 as usize][y0 as usize] == 1 {
            return false;
        }
        if x0 == x1 && y0 == y1 { break; }
        let e2 = 2 * err;
        if e2 >= dy { err += dy; x0 += sx; }
        if e2 <= dx { err += dx; y0 += sy; }
    }
    true
}
```

**Rendering the smoothed path:** Instead of coloring grid cells, draw actual lines between the smoothed waypoints using `draw_line()`. Now it looks like a real trace.

### 2b: 45° cleanup (PCB style)

PCB traces typically use 0°, 45°, 90° segments only. After smoothing, you could quantize your path segments to the nearest 45° angle. This is basically:

1. Take your smoothed waypoints
2. For each segment, compute the angle
3. Snap to nearest multiple of 45°
4. Adjust the endpoint to match

This is a real PCB post-processing step — routers call it "angle snapping" or "octagonal routing."

### 2c: Theta* (if you want to go deep)

Theta* is a variant of A* that does line-of-sight checks DURING the search, not after. The parent of a node doesn't have to be its grid neighbor — it can be any ancestor with line of sight. This produces near-optimal any-angle paths directly.

The modification to A* is tiny:

```
// In the neighbor loop, after computing tentative_g:
// Instead of always setting parent[neighbor] = current,
// check if there's line of sight from parent[current] to neighbor.
// If yes, compute cost from parent[current] directly.
// This "shortcuts" through intermediate nodes.

if line_of_sight(parent[current], neighbor, grid):
    new_g = g[parent[current]] + euclidean_dist(parent[current], neighbor)
    if new_g < g[neighbor]:
        parent[neighbor] = parent[current]   // skip current entirely
        g[neighbor] = new_g
else:
    // normal A* update
    parent[neighbor] = current
```

This is worth implementing — it's closer to how a real router would work.

---

## 3: Performance Optimizations

### 3a: Don't use HashMap for g_scores

For a fixed grid, a flat `Vec<Vec<f32>>` initialized to `f32::INFINITY` is way faster than HashMap. No hashing overhead, cache-friendly memory layout.

```
let mut g_score = vec![vec![f32::INFINITY; COLS]; ROWS];
g_score[start.0][start.1] = 0.0;
```

Same idea for closed set — a `Vec<Vec<bool>>` beats a HashSet.

### 3b: Better priority queue

`BinaryHeap` with duplicate entries works but you're processing stale nodes. Options:
- **Bucket queue**: If your costs are integers (they are on a grid), use a `Vec<Vec<(usize,usize)>>` indexed by f-score. O(1) push and near-O(1) pop. Massive speedup for grid pathfinding.
- **IndexMap crate**: Gives you a proper decrease-key operation.

### 3c: JPS (Jump Point Search)

If you're on a uniform-cost grid with only cardinal+diagonal movement, JPS can be 10-50x faster than A* by pruning symmetric paths. It "jumps" over empty space instead of expanding every cell. This is a rabbit hole but a very cool one.

### 3d: Bidirectional A*

Run A* from both start and goal simultaneously. When the two searches meet, you have your path. Roughly halves the explored area. The tricky part is the termination condition — it's not just "when they share a node."

---

## 4: Weighted / Complex Cost Functions

This is where it starts feeling like real routing.

### 4a: Terrain costs

Instead of `0/1` (empty/wall), make cells have a continuous cost. Use `u8` where 0 = impassable, 1 = easy, 5 = expensive, etc.

```
tentative_g = g[current] + grid_cost[neighbor.0][neighbor.1] as f32
```

Now you can model things like:
- **Preferred routing layers** — some areas are "cheaper" to route through
- **Via costs** — crossing from one layer to another has a penalty
- **Congestion** — areas with existing traces become more expensive

Visually, render the cost as a heatmap (low cost = dark, high cost = bright warm color).

### 4b: Direction-change penalty

In PCB routing, traces that go straight are preferred over traces that turn a lot. Penalize direction changes:

```
To do this, your nodes need to encode direction:
    Node = (row, col, direction_entering_from)

When computing g for a neighbor:
    if direction changes: add a turn penalty (e.g. +0.5)
    if direction is same: normal cost

This means your state space is bigger (each cell has 4 versions,
one per entry direction), but it produces cleaner paths.
```

This is a big conceptual step — your search space is no longer just (row, col) but (row, col, state). This exact pattern shows up everywhere in real routing: layer, direction, net membership, etc.

### 4c: Clearance / spacing

Real PCB traces need clearance from obstacles and other traces. One approach:

1. Before routing, compute a **distance transform** of the grid — each empty cell stores its distance to the nearest wall
2. Add a cost penalty for cells with low clearance: `cost += clearance_penalty / distance_to_wall`
3. This naturally pushes traces away from walls, centering them in corridors

The distance transform itself is a cool BFS exercise — flood fill from all wall cells simultaneously.

### 4d: Multiple nets (real routing)

The ultimate challenge. Route multiple start→goal pairs on the same grid, where previously routed traces become obstacles (with clearance) for subsequent ones.

```
Simplest approach: sequential routing
    for each net in nets:
        route with A*
        mark path cells as obstacles (or high-cost)
        add clearance zone around path

    // order matters! route critical/long nets first
```

This is literally how many real auto-routers work at a basic level. The hard part is routing order and rip-up-and-retry when a net fails.

---

## 5: Connecting It to Your Routing Vision

If you get through all of the above, you've essentially built the core of a simple grid-based auto-router. The conceptual jumps from here to your KiForge interactive router are:

**Grid resolution vs. continuous space.** Real PCB routing doesn't use a grid — or if it does, it's extremely fine-grained. Your gesture-based corridor idea means the user draws a rough path, you create a high-resolution routing corridor, and A*/Theta* finds the optimal trace within it. The corridor constrains the search space so it's fast.

**Layer transitions.** PCBs are 3D — your routing graph becomes a stack of 2D grids connected by vias. Vias have a cost. This is just A* with an extra dimension in the state space: `(row, col, layer)`.

**DRC as cost.** Design rule checks (clearance, trace width, acid traps, etc.) can be encoded as cost functions. A trace that's technically valid but has tight clearance gets penalized. The router naturally finds DRC-clean paths.

**Net ordering and global routing.** Before detailed routing, do a coarse "global route" that assigns each net to a rough corridor, then detail-route within those corridors. Your gesture input IS the global route — the user provides it, and A* handles the details.

---

## Random Things to Try If You're Bored

- **Visualize the f-score as a heatmap** — shows you the "pressure landscape" of the search
- **Compare A* vs Dijkstra** — remove the heuristic (set h=0) and watch how much more it explores
- **Try a bad heuristic** — multiply manhattan distance by 5, watch it find suboptimal paths fast
- **Weighted A*** — `f = g + w*h` where w > 1 gives faster but suboptimal results. Real routers use this.
- **Add animation speed control** — press up/down to step 1/10/100 nodes per frame
- **Export the path as coordinates** — write to a file, this is basically what a real router outputs

---

Have fun. This is the good stuff.
