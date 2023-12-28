use crate::board::Board;
use crate::play::Play;
use crate::tile::Tile;
use std::collections::HashSet;
use std::collections::VecDeque;

struct SolverNode {
    board: Board,
    unplaced_tiles: Vec<Tile>,
    invalid_depth: u8,
}

pub fn add_to_board(board: &Board, tiles: &Vec<Tile>) -> Result<Board, String> {
    let mut tiles_to_solve: Vec<Tile> = Vec::new();
    board
        .plays
        .iter()
        .for_each(|play| tiles_to_solve.append(&mut play.tiles.clone()));
    tiles_to_solve.append(&mut tiles.clone());
    solve(&tiles_to_solve)
}

pub fn solve(tiles: &Vec<Tile>) -> Result<Board, String> {
    if tiles.len() < 3 {
        return Err("Not enough tiles to make a board".to_string());
    }

    let mut explored_nodes: HashSet<Board> = HashSet::new();
    let mut queue: VecDeque<SolverNode> = VecDeque::new();
    queue.push_back(SolverNode {
        board: Board::new(),
        unplaced_tiles: tiles.clone(),
        invalid_depth: 0,
    });

    while !queue.is_empty() {
        let node = queue.pop_back().unwrap();

        if node.unplaced_tiles.len() == 0 && node.board.is_valid() {
            return Ok(node.board);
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

                queue.push_back(SolverNode {
                    board: neighbor,
                    unplaced_tiles: other_pieces.clone(),
                    invalid_depth: invalid_depth,
                })
            }
        }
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
}
