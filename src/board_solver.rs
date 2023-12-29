use crate::board::Board;
use crate::play::Play;
use crate::tile::Color;
use crate::tile::Tile;
use crate::tile::MAX_TILE_NUM;
use once_cell::sync::Lazy;
use std::collections::HashSet;
use std::collections::VecDeque;

struct SolverNode {
    board: Board,
    unplaced_tiles: Vec<Tile>,
    invalid_depth: u8,
}

static mut INVALID_TILES_CACHE: Lazy<HashSet<Vec<Tile>>> = Lazy::new(|| HashSet::new());

pub fn add_to_board(board: &Board, tiles: &Vec<Tile>) -> Result<Board, String> {
    let mut tiles_to_solve: Vec<Tile> = Vec::new();
    board
        .plays
        .iter()
        .for_each(|play| tiles_to_solve.append(&mut play.tiles.clone()));
    tiles_to_solve.append(&mut tiles.clone());
    solve(&tiles_to_solve)
}

fn are_tiles_feasible(tiles: &Vec<Tile>) -> bool {
    static COLORS: [Color; 4] = [Color::Black, Color::Blue, Color::Red, Color::Yellow];

    let mut occupancy_grid: [[bool; 13]; 4] = [[false; 13]; 4];

    for tile in tiles {
        let color_index = COLORS.iter().position(|c| *c == tile.color).unwrap();
        occupancy_grid[color_index][tile.number as usize - 1] = true;
    }

    let mut straight_feasible: Vec<bool> = vec![false; tiles.len()];
    let mut combination_fesable: Vec<bool> = vec![false; tiles.len()];

    // check for straights
    for (i, tile) in tiles.iter().enumerate() {
        let color_index = COLORS.iter().position(|c| *c == tile.color).unwrap();
        if (tile.number == 1)
            && occupancy_grid[color_index][tile.number as usize + 1 - 1]
            && occupancy_grid[color_index][tile.number as usize + 2 - 1]
        {
            straight_feasible[i] = true;
        } else if (tile.number == MAX_TILE_NUM)
            && occupancy_grid[color_index][tile.number as usize - 1 - 1]
            && occupancy_grid[color_index][tile.number as usize - 2 - 1]
        {
            straight_feasible[i] = true;
        } else if (1 < tile.number && tile.number < MAX_TILE_NUM)
            && occupancy_grid[color_index][tile.number as usize + 1 - 1]
            && occupancy_grid[color_index][tile.number as usize - 1 - 1]
        {
            straight_feasible[i] = true;
        } else if (tile.number >= 3)
            && occupancy_grid[color_index][tile.number as usize - 2 - 1]
            && occupancy_grid[color_index][tile.number as usize - 1 - 1]
        {
            straight_feasible[i] = true;
        } else if (tile.number <= MAX_TILE_NUM - 2)
            && occupancy_grid[color_index][tile.number as usize + 2 - 1]
            && occupancy_grid[color_index][tile.number as usize + 1 - 1]
        {
            straight_feasible[i] = true;
        }
    }

    // check for combinations
    for (i, tile) in tiles.iter().enumerate() {
        // Don't need to double check the same tile
        if straight_feasible[i] {
            continue;
        }

        if occupancy_grid
            .iter()
            .filter(|row| row[tile.number as usize - 1] == true)
            .count()
            >= 3
        {
            combination_fesable[i] = true;
        }
    }

    let valid = straight_feasible
        .iter()
        .zip(combination_fesable.iter())
        .all(|(s, c)| *s || *c);
    valid
}

fn is_subset(board: Board, leaves: Vec<Board>) -> (bool, Vec<Board>) {
    for leaf in leaves.clone() {
        if board.is_subset(&leaf) {
            return (true, leaves);
        }
    }
    let filtered: Vec<Board> = leaves
        .iter()
        .filter(|l| !l.is_subset(&board))
        .cloned()
        .collect();
    let mut leaves = filtered;
    leaves.push(board);
    return (false, leaves);
}

pub fn solve(tiles: &Vec<Tile>) -> Result<Board, String> {
    let mut tiles = tiles.clone();
    tiles.sort_unstable();

    if tiles.len() < 3 {
        return Err("Not enough tiles to make a board".to_string());
    }

    unsafe {
        if INVALID_TILES_CACHE.contains(&tiles) {
            return Err("Could not find valid board configuration".to_string());
        }
    }

    if !are_tiles_feasible(&tiles) {
        unsafe {
            INVALID_TILES_CACHE.insert(tiles.clone());
        }
        return Err("Could not find valid board configuration".to_string());
    }

    let mut leaves: Vec<Board> = Vec::new();
    let mut explored_nodes: HashSet<Board> = HashSet::new();
    let mut queue: VecDeque<SolverNode> = VecDeque::new();
    queue.push_back(SolverNode {
        board: Board::new(),
        unplaced_tiles: tiles.clone(),
        invalid_depth: 0,
    });

    let mut num_nodes_explored = 0;
    while !queue.is_empty() {
        let node = queue.pop_back().unwrap();
        if node.unplaced_tiles.len() == 0 && node.board.is_valid() {
            return Ok(node.board);
        }

        if num_nodes_explored > (((tiles.len() as f32) / 1.9).powi(2) + 20.0) as u32 {
            unsafe {
                INVALID_TILES_CACHE.insert(tiles.clone());
            }
            return Err("Could not find valid board configuration".to_string());
        }

        // Don't explore boards that are subsets of
        // boards that have already been explored
        let (is_subset, new_leaves) = is_subset(node.board.clone(), leaves);
        leaves = new_leaves;
        if is_subset {
            continue;
        }

        for (i, tile) in node.unplaced_tiles.iter().enumerate() {
            let mut other_pieces = node.unplaced_tiles.clone();
            other_pieces.remove(i);

            let mut search_space = node.board.get_neighbors(tile);

            // If there is no valid moves in the search space,
            // try to add the piece in a new play
            if search_space.len() == 0 {
                // Don't add a new play if there are already
                // just skip the node
                if node.board.get_num_partial_plays() > 0 {
                    continue;
                }
                let mut new_neighbor = node.board.clone();
                new_neighbor.add_play(Play::new(Some(vec![tile.clone()])));
                search_space.push(new_neighbor);
            }

            for neighbor in search_space {
                // Skip already explored boards
                if explored_nodes.contains(&neighbor) {
                    continue;
                }
                explored_nodes.insert(neighbor.clone());

                let invalid_depth: u8 = if neighbor.is_valid() {
                    0
                } else {
                    node.invalid_depth + 1
                };

                // Don't explore boards that don't finish the
                // plays that they start
                if invalid_depth >= 3 {
                    continue;
                }
                num_nodes_explored += 1;
                queue.push_back(SolverNode {
                    board: neighbor,
                    unplaced_tiles: other_pieces.clone(),
                    invalid_depth: invalid_depth,
                })
            }
        }
    }

    unsafe {
        INVALID_TILES_CACHE.insert(tiles.clone());
    }
    return Err("Could not find valid board configuration".to_string());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile;

    #[test]
    fn solve() {
        let tiles = vec![
            Tile::new(tile::Color::Black, 1).unwrap(),
            Tile::new(tile::Color::Black, 2).unwrap(),
            Tile::new(tile::Color::Black, 3).unwrap(),
        ];
        let b = super::solve(&tiles).unwrap();
        assert_eq!(b.plays.len(), 1);
    }

    #[test]
    fn add_to_board() {
        let tiles = vec![
            Tile::new(tile::Color::Black, 1).unwrap(),
            Tile::new(tile::Color::Black, 2).unwrap(),
            Tile::new(tile::Color::Black, 3).unwrap(),
        ];
        let mut b = Board::new();
        b = super::add_to_board(&b, &tiles).unwrap();
        assert_eq!(b.plays.len(), 1);
    }

    #[test]
    fn are_tiles_feasible() {
        let mut tiles = vec![
            Tile::new(tile::Color::Black, 1).unwrap(),
            Tile::new(tile::Color::Black, 2).unwrap(),
            Tile::new(tile::Color::Black, 3).unwrap(),
        ];
        assert_eq!(super::are_tiles_feasible(&tiles), true);

        tiles = vec![
            Tile::new(tile::Color::Black, 1).unwrap(),
            Tile::new(tile::Color::Black, 2).unwrap(),
            Tile::new(tile::Color::Black, 13).unwrap(),
        ];
        assert_eq!(super::are_tiles_feasible(&tiles), false);

        tiles = vec![
            Tile::new(tile::Color::Black, 1).unwrap(),
            Tile::new(tile::Color::Black, 2).unwrap(),
            Tile::new(tile::Color::Blue, 2).unwrap(),
        ];
        assert_eq!(super::are_tiles_feasible(&tiles), false);

        tiles = vec![
            Tile::new(tile::Color::Black, 1).unwrap(),
            Tile::new(tile::Color::Black, 2).unwrap(),
            Tile::new(tile::Color::Blue, 2).unwrap(),
            Tile::new(tile::Color::Red, 2).unwrap(),
        ];
        assert_eq!(super::are_tiles_feasible(&tiles), false);

        tiles = vec![
            Tile::new(tile::Color::Black, 1).unwrap(),
            Tile::new(tile::Color::Black, 2).unwrap(),
            Tile::new(tile::Color::Blue, 2).unwrap(),
            Tile::new(tile::Color::Red, 2).unwrap(),
            Tile::new(tile::Color::Yellow, 2).unwrap(),
        ];
        assert_eq!(super::are_tiles_feasible(&tiles), false);

        tiles = vec![
            Tile::new(tile::Color::Black, 1).unwrap(),
            Tile::new(tile::Color::Black, 2).unwrap(),
            Tile::new(tile::Color::Black, 3).unwrap(),
            Tile::new(tile::Color::Blue, 2).unwrap(),
            Tile::new(tile::Color::Red, 2).unwrap(),
        ];
        assert_eq!(super::are_tiles_feasible(&tiles), true);
    }
}
