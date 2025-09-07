use std::{
    fmt::Display,
    time::{Duration, Instant},
};

use hashbrown::HashMap;
use itertools::Itertools;
use rand::seq::IndexedRandom;
use rand::{Rng, rngs::ThreadRng};
use crate::board;
use crate::engine::Engine;
use crate::board::Color::{Black, White};

use super::board::*;

/// Function that evaluates a final board (draw, or no remaning actions for the current player).
pub fn white_score(board: &Board) -> f32 {
    debug_assert!(
        board.is_draw() || board.actions().is_empty(),
        "The board is not final"
    );
    if board.is_draw() {
        0.5
    } else {
        match board.turn {
            White => 0.0,
            Black => 1.0
        }
    }
}

pub fn black_score(score : f32) -> f32 {
    match score {
        1.0 => 0.0,
        0.0 => 1.0,
        _ => 0.5
    }
}

/// Performs a single rollout and returns the evaluation of the final state.
pub fn rollout(board: &Board) -> f32 {
    let mut b = board.clone();

    let mut rng = rand::rng();

    while !b.is_draw() {
        let actions = b.actions();
        let len = actions.len();
        if len == 0 {
            break;
        }
        let index = rng.random_range(0..len);
        let action = &actions[index];
        b = b.apply(action);
    }

    white_score(&b)
}

/// Alias type to repesent a count of selections.
pub type Count = u64;

/// Node of the MCTS graph
struct Node {
    /// s: Board of the node
    board: Board,
    /// N(s): Number of times this node has been selected
    count: Count,
    /// *All* valid actions available on the board, together with the number of times they have been selected (potentially 0)
    /// and the last known evaluation of the result board.
    /// The actions define the outgoing edges (the target nodes can be computed by applying the action on the board)
    out_edges: Vec<OutEdge>,
    /// U(s): Evaluation given by the initial rollout on expansion
    initial_eval: f32,
    /// Q(s): complete evaluation of the node (to be updated after each playout)
    eval: f32,
}

impl Node {
    /// Creates the node with a single evaluation from a rollout
    pub fn init(board: Board, initial_eval: f32) -> Node {
        // create one outgoing edge per valid action
        let out_edges = board
            .actions()
            .into_iter()
            .map(|a| OutEdge::new(a))
            .collect_vec();
        Node {
            board,
            count: 1,
            out_edges,
            initial_eval,
            eval: initial_eval,
        }
    }
}

/// Edge of the MCTS graph.
///
/// An `OutEdge` is attached to a node (source) and target can be computed by applying the action to the source.
struct OutEdge {
    // a: action of the edge
    action: Action,
    // N(s,a): number of times this edge was selected
    visits: Count,
    // Q(s,a): Last known evaluation of the board resulting from the action
    eval: f32,
}
impl OutEdge {
    /// Initializes a new edge for this actions (with a count and eval at 0)
    pub fn new(action: Action) -> OutEdge {
        OutEdge {
            action,
            visits: 0,
            eval: 0.,
        }
    }
}

impl Display for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // write!(f, "\n{}", self.board)?;
        write!(f, "Q: {}    (N: {})\n", self.eval, self.count)?;
        // display edges by decreasing number of samples
        for OutEdge {
            action,
            visits,
            eval,
        } in self.out_edges.iter().sorted_by_key(|e| u64::MAX - e.visits)
        {
            write!(f, "{visits:>8} {action}   [{eval}]\n")?;
        }
        Ok(())
    }
}

pub struct MctsEngine {
    nodes: HashMap<Board, Node>,
    pub exploration_weight: f32, /// weight given to the exploration term in UCB1
    pub color: Color,
    //pub beta: f32, /// weight given to the UCB1-Tuned -> select_pucb
}
impl MctsEngine {
    pub fn new(exploration_weight: f32/*, beta: f32*/) -> MctsEngine {
        MctsEngine {
            color: White, // ça se change si jamais
            nodes: HashMap::new(),
            exploration_weight,
            //beta,
        }
    }
}

impl MctsEngine {
    /// Selects the best action according to UCB1, or `None` if no action is available.
    pub fn select_ucb1(&self, board: &Board) -> Option<Action> {
        let node = self.nodes.get(board)?;
        let ln_count = (node.count as f32).ln();
        let is_my_turn = board.turn == self.color;

        let mut best_action = None;
        let mut best_score = f32::NEG_INFINITY;

        for edge in &node.out_edges {
            let score = if edge.visits == 0 {
                f32::INFINITY
            } else {
                let exploitation = if is_my_turn {
                    edge.eval
                } else {
                    -edge.eval
                };
                let exploration = self.exploration_weight * (2.0 * ln_count / edge.visits as f32).sqrt();
                exploitation + exploration
            };

            if score > best_score {
                best_score = score;
                best_action = Some(edge.action.clone()); // à éviter si `Action` est gros
            }
        }

        best_action
    }

    /// Performs a playout for this board (s) and returns the (updated) evaluation of the board (Q(s))
    fn playout(&mut self, board: &Board) -> f32 {
        /*
        U(s) utility of the first rollout
        N(s) number of time s was selected
        N(s,a) number of time the action a was selected in S
        Q(s) estimated utilify of state s
        Q(s,a) estimated utilify of taking a in s
        if N(s) == 0:
            U(s) <- rollout(s')
            N(s) <- 1
            Q(s) <- U(s)
        else
            a<- argmax_a UCB1(s,a)
            s'<- result(s,a)
            Playout(s', a)
            N(s) <-N(s)+1
            N(s,a) <-N(s,a)+1
            Q(s) <-U(s)/N(s) +sum {N(s,x)/N(s)*Q(x,x)}
        */

        let node = self.nodes.get_mut(board);

        if node.is_none() {
            // Expansion
            let mut eval = rollout(board);
            if self.color == Black {
                eval = black_score(eval);
            }
            let node = Node::init(board.clone(), eval);
            self.nodes.insert(board.clone(), node);
            return eval;
        }

        let node = node.unwrap();

        // Selection
        let Some(action) = self.select_ucb1(board) else {
            return if self.color == Black {
                black_score(white_score(board))
            } else {
                white_score(board)
            };
        };

        let next_board = board.apply(&action);
        let action_eval = self.playout(&next_board);

        // Backpropagation
        self.update_eval(board, &action, action_eval)
    }

    /// Updates the evaluation (Q(s)) of the board (s), after selected the action (a) for a new playout
    /// which yieled an evaluation of `action_eval` (Q(s,a))
    fn update_eval(&mut self, board: &Board, action: &Action, action_eval: f32) -> f32 {
        let node = self.nodes.get_mut(board).unwrap();
        node.count += 1;

        let mut sum : f32 = 0.0;
        for edge in node.out_edges.iter_mut() { // on cherche action
            if &edge.action == action {
                edge.eval = action_eval;
                edge.visits += 1;
            }
            sum += edge.visits as f32 * edge.eval;
        }

        node.eval = (node.initial_eval + sum) / node.count as f32;

        node.eval
    }
}

impl Engine for MctsEngine {
    fn select(&mut self, board: &Board, deadline: Instant) -> Option<Action> {
        if board.actions().is_empty() { return None; }

        self.color = board.turn;

        while Instant::now() < deadline { self.playout(board); }

        let mut max = -f32::INFINITY;
        let mut best_action = None;
        if let Some(board_node) = self.nodes.get(board) {
            for edge in board_node.out_edges.iter() {
                if edge.eval > max {
                    max = edge.eval;
                    best_action = Some(edge.action.clone());
                }
            }
        }
        best_action
    }

    fn clear(&mut self) {
        self.nodes.clear();
    }
}

#[cfg(test)]
mod test {
    use crate::Color;

    use super::{Board, MctsEngine};

    #[test]
    fn test_mcts() {
        let board = Board::parse(
            "
              ABCDEFGH   White  (32 plies)
            1  b . b b
            2 . . . b
            3  . . . w
            4 . . . .
            5  . . . .
            6 . b w .
            7  . . w .
            8 w w w .",
            Color::White,
        );
        let mut mcts = MctsEngine::new(0.35);

        println!("{board}");

        for i in 1..=4 {
            mcts.playout(&board);
            println!("After {i} playouts: \n{}", mcts.nodes[&board]);
        }
        println!("{board}");
    }
}
