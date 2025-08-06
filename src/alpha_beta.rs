// use rand::seq::SliceRandom;
use rayon::prelude::*;
use crate::game_state::*;

fn alpha_beta(
    state: &mut GameState,
    depth: i32,
    mut alpha: i32,
    mut beta: i32,
    maximizing: bool
) -> i32 {
    if depth == 0 {
        return state.evaluate();
    }

    if let Some(winner) = state.is_game_over() {
        match winner {
            Player::Attackers => return -15000,
            Player::Defenders => return 15000,
        };
    }

    let moves = state.get_possible_moves();
    if moves.is_empty() {
        return state.evaluate();
    }

    if maximizing {
        let mut max_eval = i32::MIN;
        for (from, to) in moves {
            let mut new_state = state.clone();
            if new_state.move_piece(from, to).is_ok() {
                new_state.capture_pieces(to);
                //new_state.king_capture(to);
                new_state.change_current_player();
                
                let eval = alpha_beta(&mut new_state, depth - 1, alpha, beta, false);
                max_eval = max_eval.max(eval);
                alpha = alpha.max(eval);
                
                if beta <= alpha {
                    break;
                }
            }
        }
        max_eval
    } else {
        let mut min_eval = i32::MAX;
        for (from, to) in moves {
            let mut new_state = state.clone();
            if new_state.move_piece(from, to).is_ok() {
                new_state.capture_pieces(to);
                new_state.king_capture(to);
                new_state.change_current_player();
                
                let eval = alpha_beta(&mut new_state, depth - 1, alpha, beta, true);
                min_eval = min_eval.min(eval);
                beta = beta.min(eval);
                
                if beta <= alpha {
                    break;
                }
            }
        }
        min_eval
    }
}


// 并行 map + reduce
pub fn find_best_move(state: GameState, depth: i32) -> Option<(usize, usize)> {
    let moves = state.get_possible_moves();
    if moves.is_empty() {
        return None;
    }

    let maximizing = state.is_current_player_defenders();

    // 增加线程池以控制并行粒度
    let thread_pool = rayon::ThreadPoolBuilder::new().build().unwrap();

    // 使用线程池并行化
    let best_result = thread_pool.install(|| {
        moves
            .par_iter()
            .map(|(from, to)| {
                let mut new_state = state.clone();
                if new_state.move_piece(*from, *to).is_ok() {
                    new_state.capture_pieces(*to);
                    new_state.king_capture(*to);
                    new_state.change_current_player();

                    let value = alpha_beta(
                        &mut new_state,
                        depth - 1,
                        i32::MIN,
                        i32::MAX,
                        !maximizing,
                    );
                    (*from, *to, value)
                } else {
                    // 如果 move_piece 执行失败，返回最低分值
                    (*from, *to, if maximizing { i32::MIN } else { i32::MAX })
                }
            })
            .reduce_with(|a, b| {
                if maximizing {
                    if a.2 > b.2 { a } else { b }
                } else {
                    if a.2 < b.2 { a } else { b }
                }
            })
    });

    best_result.map(|(best_from, best_to, best_value)| {
        println!("The best move's score: {}", best_value);
        (best_from, best_to)
    })
}
    
