function a_star(grid, start, goal):
    // Each node tracks: g (cost from start), h (heuristic to goal), f = g + h

    open_set = priority_queue ordered by lowest f
    came_from = empty map          // node → parent node
    g_score = map defaulting to INFINITY
    
    g_score[start] = 0
    f_score_start = heuristic(start, goal)
    open_set.push(start, f_score_start)
    
    closed_set = empty set         // already fully evaluated

    while open_set is not empty:
        current = open_set.pop()   // node with lowest f

        if current == goal:
            return reconstruct_path(came_from, current)

        closed_set.add(current)

        for each neighbor of current:
            if neighbor in closed_set:
                continue
            if neighbor is obstacle:
                continue

            tentative_g = g_score[current] + cost(current, neighbor)
            // cost = 1 for cardinal, 1.414 for diagonal (if you allow diagonals)

            if tentative_g < g_score[neighbor]:
                // this path to neighbor is better than any previous one
                came_from[neighbor] = current
                g_score[neighbor] = tentative_g
                f_score = tentative_g + heuristic(neighbor, goal)

                if neighbor not in open_set:
                    open_set.push(neighbor, f_score)
                else:
                    open_set.decrease_priority(neighbor, f_score)

    return failure  // no path exists


function heuristic(node, goal):
    // Manhattan distance for 4-directional movement
    return abs(node.x - goal.x) + abs(node.y - goal.y)
    
    // OR Euclidean for 8-directional
    // return sqrt((node.x - goal.x)^2 + (node.y - goal.y)^2)


function reconstruct_path(came_from, current):
    path = [current]
    while current in came_from:
        current = came_from[current]
        path.prepend(current)
    return path
