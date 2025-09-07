#![allow(unused)]
use std::time::{Duration, Instant};

use board::*;
use engine::Engine;
use mcts::MctsEngine;
use minimax::MinimaxEngine;
use rand::seq::IndexedRandom;
use crate::board::Cell::{BlackPawn, WhitePawn, WhiteQueen};
use crate::board::Color::{Black, White};
use crate::mcts::white_score;

use rayon::prelude::*;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

pub mod board;
pub mod engine;
pub mod mcts;
pub mod minimax;

/// Applies a number of randomly select moves and return the resulting board.
///
/// This function is typically used to generate original starting point for the games.
fn after_random_moves(board: &Board, n: usize) -> Board {
    let mut cur = board.clone();
    for _ in 0..n {
        let actions = &mut cur.actions();
        let action = actions.choose(&mut rand::rng()).unwrap();
        cur.apply_mut(action);
    }
    cur
}

/// Plays a single game, starting form the given board.
/// Time is limited to to the given `time_per_move` at each turn
/// (but we do not enforce it and minimax would typically ignore it).
fn play_game<'a>(
    board: &Board,
    white: &'a mut dyn Engine,
    black: &'a mut dyn Engine,
    time_per_move: Duration,
    verbose: bool,
) -> Board {
    // erase engines history
    white.clear();
    black.clear();

    let mut board = board.clone();

    while !board.is_draw() {
        if verbose {
            println!("{board}");
        }
        // select the engine
        let engine = match board.turn {
            board::Color::White => &mut *white,
            board::Color::Black => &mut *black,
        };
        let deadline = Instant::now() + time_per_move;
        if let Some(action) = engine.select(&board, deadline) {
            if verbose {
                println!("\n action: {action}\n");
            }
            board.apply_mut(&action);
        } else {
            // no possible actions, game is over
            return board;
        }
    }
    board
}

fn main() {
    let start = Instant::now();

    print!("\nbenchmarking MCTS vs MINIMAX...\n");
    benchmark_mcts_vs_minimax(0.35, 10000);

    let duration = start.elapsed();
    println!("\nTemps de traitement : {}:{}:{}.\n\n\n", duration.as_secs() / 3600, (duration.as_secs() % 3600) / 60, duration.as_secs() % 60);
}

#[allow(unused)]
fn example_game() {
    // generate the initial board
    let board = Board::init();

    // play a few random move to make sure we have an fairly original starting point
    let board = after_random_moves(&board, 5);

    let mut white_engine = MinimaxEngine::new(6);
    // let mut white_engine = MctsEngine::new(1.);
    let mut black_engine = MinimaxEngine::new(6);

    let final_board = play_game(
        &board,
        &mut white_engine,
        &mut black_engine,
        Duration::from_millis(500),
        true,
    );

    println!("Final board: \n{final_board}");
}

#[allow(unused)]
fn example_rollouts(nb_games : i32) {
    let mut score : f32 = 0.0;
    for i in 0..nb_games {
        let board = Board::init();
        score += mcts::rollout(&board);
    }
    print!("Score moyen sur {} games : {}\n", nb_games, score/(nb_games as f32));
}
#[allow(unused)]
fn benchmark_mcts_vs_minimax(w : f32, nb_games: i32) {
    let win = AtomicUsize::new(0);

    let score = (1..=nb_games)
        .into_par_iter()
        .map(|i| {
            let board = Board::init();
            let board = after_random_moves(&board, 5);

            let mut engine1 = MctsEngine::new(w);
            let mut engine2 = MinimaxEngine::new(6);
            let final_board = play_game(&board, &mut engine1, &mut engine2, Duration::from_millis(500),false);

            let add_score = white_score(&final_board);

            /*match add_score {
                0.0 => println!("Board {i}/{nb_games} LOOSE : \n{final_board}\n\n"),
                1.0 => println!("Board {i}/{nb_games} WIN : \n{final_board}\n\n"),
                _ => println!("Board {i}/{nb_games} == : \n{final_board}\n\n"),
            };*/

            if add_score == 1.0 { win.fetch_add(1, Ordering::SeqCst); }

            add_score
        })
        .sum::<f32>();

    let win = win.load(Ordering::SeqCst) as i32;
    let draw = ((score- win as f32)*2.0) as i32;
    let loose = nb_games - win - draw;
    println!(
        "Résultat de MCTS : `{}%` de score ({} wins, {} looses, {} draw)\n",
        score / (nb_games as f32) * 100.0,
        win,
        loose,
        draw
    );
}
#[allow(unused)]
fn benchmark_mcts_vs_mcts(white_exploration : f32, black_exploration : f32, nb_games: i32) {
    let win = AtomicUsize::new(0);

    let score = (1..=nb_games)
        .into_par_iter()
        .map(|i| {
            let board = Board::init();
            let board = after_random_moves(&board, 10);


            let mut white_engine = MctsEngine::new(white_exploration);
            let mut black_engine = MctsEngine::new(black_exploration);
            let final_board = play_game(&board, &mut white_engine, &mut black_engine, Duration::from_millis(500),false);

            let add_score = white_score(&final_board);

            /*match add_score {
                0.0 => println!("Board {i}/{nb_games} LOOSE : \n{final_board}\n\n"),
                1.0 => println!("Board {i}/{nb_games} WIN : \n{final_board}\n\n"),
                _ => println!("Board {i}/{nb_games} == : \n{final_board}\n\n"),
            };*/

            if add_score == 1.0 { win.fetch_add(1, Ordering::SeqCst); }

            add_score
        })
        .sum::<f32>();

    let win = win.load(Ordering::SeqCst) as i32;
    let draw = ((score- win as f32)*2.0) as i32;
    let loose = nb_games - win - draw;
    println!(
        "Résultat blanc : `{}%` de score ({} wins, {} looses, {} draw)\n",
        score / (nb_games as f32) * 100.0,
        win,
        loose,
        draw
    );
}