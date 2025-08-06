



// 输出 游戏标题
pub mod static_state{
    use std::{process, usize};

    
    pub fn init_game_title(){
        println!("============Welcome!!!This is Hnefatafl with board size 7x7, also known as viking chess!==================");
        println!("\n");
        println!("Please enter the player side and the board size.");
        println!("Player side: D(defenders),A(attackers).");
        println!("For example, if you want to choose Defenders please enter:D");
        println!("\n");
        println!("[For quit this game enter:q]");
        println!("============Welcome!!!This is Hnefatafl with board size 7x7, also known as viking chess!==================");
    }

    // 输出简单的 Input format 规则
    pub fn position_input_format(){
        println!("\n");
        println!("================== Position input format example:========================");
        println!("\n");
        println!("The herizontal indexes are implemented as X-axis.");
        println!("The vertical indexes are implemented as Y-axis.");  
        println!("If you want to move the piece at (X=3,Y=5) to place (X=2,Y=5),just enter:\n3 5 2 5");
        println!("=========================  Having Fun !!! ===============================");
    }
    
    pub fn get_position_input()->[usize;4]{
        //  init 所需的 variables
        let mut input =String::new();
        let mut pos_vec:[usize;4] = [99;4];
        let mut getting_input = true;

        while getting_input {
            input.clear();
            getting_input = false;
            eprint!("Please enter your move:");
            // 3.1 从 terminal 读取 position input
            std::io::stdin().read_line(&mut input).expect("Failed to readinput");
            // 3.2 简单预处理去掉'\n' 和按照 空格分隔 字符串 之后 存进 numbers里
            let numbers:Vec<&str> = input.trim().split_whitespace().collect();


            // 3.3 检查 输入 是否符合 要求，如不符合，会重开新一轮 while
                // 3.3.1 检查 quit case
            if numbers.len() == 1{
                match input.trim(){
                    "q" |"Q" => {process::exit(0)}
                    
                    _=>{
                        eprintln!("|=> Invalid input,please enter in right format as introduced above.");
                        eprintln!("|=> Or press 'q' or 'Q' to end the game.");
                        getting_input = true;
                        continue;}
                }
            }
                // 3.3.2 ilegal input
            if numbers.len() != 4{
                eprintln!("|=> Invalid input:You need to enter exactly 4 integers.");
                eprintln!("|=> Or press 'q' or 'Q' to end the game.");
                getting_input=true;
                continue;

            }
                // 3.3.3 如果满足输入为 4 ，check 每个输入是否为 number 且小于 board size
                
            for i in 0..numbers.len(){
                match numbers[i].parse() {
                    Ok(num) if num <7 => {
                        pos_vec[i] = num;

                        getting_input =!getting_input;
                    }
                    _=> {
                        eprintln!("|=> Invalid input:position coordinates can not be larger than board size.");
                        eprintln!("|=> Or press 'q' or 'Q' to end the game.");
                        getting_input = true;
                        break;
                        }
                    
                }
            }

        }
        pos_vec

    }

}

