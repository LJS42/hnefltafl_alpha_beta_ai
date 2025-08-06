mod game_state;
mod alpha_beta;
mod game_io;

use std::time::Instant;
use crate::game_state::*;
use crate::alpha_beta::*;
use crate::game_io::static_state;



fn main() {
    let mut game_state = GameState::new();
    // println!("欢迎来到维京棋游戏!");
    static_state::init_game_title();
    game_state.display_board();
    static_state::position_input_format();
    let mut input = String::new();

    println!("\n Which side do you want to choose? A or D? ");
    input.clear();
    std::io::stdin().read_line(&mut input).expect("Failed to read input");
    if input=="q\n" || input =="Q\n"{
        println!("byebye");
    }
    else if input == "A\n" || input == "a\n"{
        loop{
            if let Some(winner) = game_state.is_game_over() {
                println!("GAME OVER! {} WINS!!!", match winner {
                    Player::Attackers => "Attackers",
                    Player::Defenders => "Defenders",
                });
                break;
            }
            match game_state.get_current_player() {
                Player::Attackers => {

                    let coords:[usize;4] = static_state::get_position_input();
                    let from = coords[1] * 7 + coords[0];
                    let to = coords[3] * 7 + coords[2];
    
                    if game_state.is_not_validation_moves(from, to) {
                        continue;
                    }
    
                    match game_state.move_piece(from, to) {
                        Ok(_) => {
                            game_state.capture_pieces(to);
                            game_state.king_capture(to);
                            game_state.change_current_player();
                            game_state.display_board();
                        }
                        Err(e) => println!("Move Error: {}", e),
                    }

                }
                Player::Defenders => {
                    println!("AI thinking...");
                    if let Some((from, to)) = find_best_move(game_state.clone(), 5) {
                        if let Err(e) = game_state.move_piece(from, to) {
                            println!("AI Moves Error: {}", e);
                            continue;
                        }
                        println!("AI Moves: ({}, {}) -> ({}, {})", 
                            from % 7, from / 7, 
                            to % 7, to / 7
                        );
                        game_state.capture_pieces(to);
                        game_state.change_current_player();
                        game_state.display_board();
                    } else {
                        println!("AI can not find legal moves. Game terminates.");
                        break;
                    }
                    
                }
            }
        }
    }

    else if input == "D\n" || input == "d\n"{
        loop {
            if let Some(winner) = game_state.is_game_over() {
                println!("GAME OVER! {} WINS!!!", match winner {
                    Player::Attackers => "Attackers",
                    Player::Defenders => "Defenders",
                });
                break;
            }

            match game_state.get_current_player() {
                Player::Attackers => {
                    println!("AI thinking...");
                    if let Some((from, to)) = find_best_move(game_state.clone(), 6) {
                        if let Err(e) = game_state.move_piece(from, to) {
                            println!("AI Moves Error: {}", e);
                            continue;
                        }
                        println!("AI Moves: ({}, {}) -> ({}, {})", 
                            from % 7, from / 7, 
                            to % 7, to / 7
                        );
                        game_state.capture_pieces(to);
                        game_state.king_capture(to);
                        game_state.change_current_player();
                        game_state.display_board();
                    } else {
                        println!("AI can not find legal moves. Game terminates.");
                        break;
                    }
                }
                Player::Defenders => {
                    let coords:[usize;4] = static_state::get_position_input();
                    let from = coords[1] * 7 + coords[0];
                    let to = coords[3] * 7 + coords[2];

                    if game_state.is_not_validation_moves(from, to) {
                        continue;
                    }

                    match game_state.move_piece(from, to) {
                        Ok(_) => {
                            game_state.capture_pieces(to);
                            game_state.change_current_player();
                            game_state.display_board();
                        }
                        Err(e) => println!("Move Error: {}", e),
                    }
                }
            }
        }
    }
    //  This 'B' mode is only a testing mode for data collecting, therefore contains chinese characters.
    else if input == "B\n"{
        let mut steps=0;
        let start_all = Instant::now();
        loop {
            if let Some(winner) = game_state.is_game_over() {
                println!("游戏结束! {} 获胜!", match winner {
                    Player::Attackers => "攻击方",
                    Player::Defenders => "防守方",
                });
                break;
            }

            match game_state.get_current_player(){
                Player::Attackers => {
                    println!("AI思考中...");
                    let start = Instant::now();
                    if let Some((from, to)) = find_best_move(game_state.clone(), 5) {
                        if let Err(e) = game_state.move_piece(from, to) {
                            println!("AI移动错误: {}", e);
                            continue;
                        }
                        let duration = start.elapsed();
                        println!("AI移动: ({}, {}) -> ({}, {})", 
                            from % 7, from / 7, 
                            to % 7, to / 7
                        );
                        println!("Task completed in: {:?}", duration);
                        game_state.capture_pieces(to);
                        game_state.king_capture(to);
                        game_state.change_current_player();
                        game_state.display_board();
                    } else {
                        println!("AI无法找到合法移动，游戏结束!");
                        break;
                    }
                }
                Player::Defenders => {
                    println!("AI思考中...");
                    let start = Instant::now();
                    if let Some((from, to)) = find_best_move(game_state.clone(),3) {
                        if let Err(e) = game_state.move_piece(from, to) {
                            println!("AI移动错误: {}", e);
                            continue;
                        }
                        let duration = start.elapsed();
                        println!("AI移动: ({}, {}) -> ({}, {})", 
                            from % 7, from / 7, 
                            to % 7, to / 7
                        );
                        println!("Task completed in: {:?}", duration);
                        game_state.capture_pieces(to);
                        game_state.change_current_player();
                        game_state.display_board();
                    } else {
                        println!("AI无法找到合法移动，游戏结束!");
                        break;
                    }
                }
            }
            steps=steps+1;
        }
        let duration_all = start_all.elapsed();
        let ave=duration_all/steps;
        println!("GAME completed in: {:?}", duration_all);
        println!("average per turn: {:?}", ave);
    }

    else{
        println!("Wrong input!!");
    }
}
