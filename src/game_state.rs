use rand::thread_rng;
use rand::seq::SliceRandom; 





#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Player {
    Defenders,
    Attackers,
}

impl Player {

    fn opposite(&self) -> Self {
        match self {
            Player::Defenders => Player::Attackers,
            Player::Attackers => Player::Defenders,
        }
    }
}


#[derive(Clone)]
pub struct GameState {
    attackers: u64,
    defenders: u64,
    king: u64,
    current_player: Player,
}


impl GameState {
    pub fn new() -> Self {
        // 使用更清晰的位棋盘初始化
        let attackers = 0b000000000000000_0001000_0001000_0000000_1100011_0000000_0001000_0001000;
        let defenders = 0b000000000000000_0000000_0000000_0001000_0010100_0001000_0000000_0000000;
        let king =      0b000000000000000_0000000_0000000_0000000_0001000_0000000_0000000_0000000;

        Self {
            attackers,
            defenders,
            king,
            current_player: Player::Attackers,
        }
    }

    pub fn display_board(&self) {
        println!("\n   0 1 2 3 4 5 6");
        println!("  ─────────────");
        for row in (0..7).rev() {
            print!("{} │", row);
            for col in 0..7 {
                let pos = row * 7 + col;
                let piece = self.get_piece_at(pos);
                print!("{} ", piece);
            }
            println!("│");
        }
        println!("  ─────────────");
        println!("\n|==>");
        println!("Current player: {}\n", 
            match self.current_player {
                Player::Attackers => "Attackers(A)",
                Player::Defenders => "Defenders(D)",
            }
        );
    }

    fn get_piece_at(&self, pos: usize) -> char {
        let mask = 1 << pos;
        if self.king & mask != 0 { '♔' }
        else if self.defenders & mask != 0 { '♙' }
        else if self.attackers & mask != 0 { '♟' }
        else { '·' }
    }

    pub fn move_piece(&mut self, from: usize, to: usize) -> Result<(), String> {
        // 验证移动的合法性
        self.validate_move(from, to)?;
        
        let mask_from = 1 << from;
        let mask_to = 1 << to;

        // 执行移动
        if self.attackers & mask_from != 0 {
            self.attackers = (self.attackers & !mask_from) | mask_to;
        } else if self.defenders & mask_from != 0 {
            self.defenders = (self.defenders & !mask_from) | mask_to;
        } else if self.king & mask_from != 0 {
            self.king = (self.king & !mask_from) | mask_to;
        }

        Ok(())
    }

    fn validate_move(&self, from: usize, to: usize) -> Result<(), String> {
        let mask_from = 1 << from;
        let mask_to = 1 << to;

        // 检查是否是当前玩家的棋子
        let is_current_player_piece = match self.current_player {
            Player::Attackers => self.attackers & mask_from != 0,
            Player::Defenders => (self.defenders | self.king) & mask_from != 0,
        };

        if !is_current_player_piece {
            return Err("不能移动对方的棋子".to_string());
        }

        // 检查目标位置是否被占据
        if (self.attackers | self.defenders | self.king) & mask_to != 0 {
            return Err("目标位置已被占据".to_string());
        }

        // 检查是否是直线移动
        if !self.is_straight_move(from, to) {
            return Err("只能直线移动".to_string());
        }

        // 检查路径是否通畅
        if !self.is_path_clear(from, to) {
            return Err("移动路径被阻挡".to_string());
        }

        Ok(())
    }

    fn is_straight_move(&self, from: usize, to: usize) -> bool {
        let from_row = from / 7;
        let from_col = from % 7;
        let to_row = to / 7;
        let to_col = to % 7;

        from_row == to_row || from_col == to_col
    }

    pub fn capture_pieces(&mut self, position: usize) -> bool {
        let mut captured = false;
        let directions = [-7, 7, -1, 1];  // 上下左右

        for &dir in &directions {
            if self.check_capture_in_direction(position, dir) {
                captured = true;
            }
        }
        captured
    }

    fn check_capture_in_direction(&mut self, position: usize, direction: isize) -> bool {
        let pos = position as isize;
        let adjacent_pos = pos + direction;
        let target_pos = adjacent_pos + direction;

        // 检查是否在同一行/列
        let current_row = pos / 7;
        let current_col = pos % 7;

        if adjacent_pos < 0 || adjacent_pos >= 49 {
            return false;
        }

        if target_pos < 0 || target_pos >= 49 {
            return false;
        }

        let adjacent_row = (adjacent_pos as usize) / 7;
        let adjacent_col = (adjacent_pos as usize) % 7;
        let target_row = (target_pos as usize) / 7;
        let target_col = (target_pos as usize) % 7;
        
        if direction.abs() == 1 && (current_row as usize!= adjacent_row || adjacent_row != target_row){
            return false;
        }
        if direction.abs() == 7 && (current_col as usize!= adjacent_col || adjacent_col != target_col) {
            return false;
        }
        
        let adj_mask = 1 << adjacent_pos;
        let target_mask = 1 << target_pos;

        let special_positions = [
            0,      // (0,0)
            6,      // (6,0)
            42,     // (0,6)
            48,     // (6,6)
            24,     // (3,3)
        ];

        let is_special_position = special_positions.contains(&(target_pos as usize));

        match self.current_player {
            Player::Defenders => {
                if self.attackers & adj_mask != 0 && 
                   (self.defenders & target_mask != 0 || self.king & target_mask != 0 || is_special_position) {
                    self.attackers &= !adj_mask;
                    return true;
                }
            },
            Player::Attackers => {
                if (self.defenders & adj_mask != 0) && 
                   (self.attackers & target_mask != 0 || (is_special_position&&self.king!=0b000000000000000_0000000_0000000_0000000_0001000_0000000_0000000_0000000)) {
                    self.defenders &= !adj_mask;
                    return true;
                }
            }
        }
        false
    }

    fn get_king_position(&self) -> Option<usize> {
        if self.king == 0 {
            return None;
        }
        Some(self.king.trailing_zeros() as usize)
    }

    pub fn is_current_player_defenders(&self)-> bool {
        match self.current_player {
            Player::Defenders =>{true}
            _=>{false}
        }
    }
    
    pub fn get_current_player(&self)-> Player{
        self.current_player
    }

    pub fn change_current_player(&mut self){
        self.current_player = self.current_player.opposite();
    }
    // 检查国王是否被直接包围
    fn is_directly_surrounded(&self, pos: usize) -> bool {
        let row = pos / 7;
        let col = pos % 7;
        let mut surrounded = true;

        // 检查上方

        if row==3 && col==3{

            if row < 6 {
                let up_pos = pos + 7;
                if self.attackers & (1 << up_pos) == 0 {
                    surrounded = false;
                }
            }
    
            // 检查下方
            if row > 0 {
                let down_pos = pos - 7;
                if self.attackers & (1 << down_pos) == 0 {
                    surrounded = false;
                }
            }
    
            // 检查左边
            if col > 0 {
                let left_pos = pos - 1;
                if self.attackers & (1 << left_pos) == 0 {
                    surrounded = false;
                }
            }
    
            // 检查右边
            if col < 6 {
                let right_pos = pos + 1;
                if self.attackers & (1 << right_pos) == 0 {
                    surrounded = false;
                }
            }

        }

        else if row==3 &&col==2{
            if row < 6 {
                let up_pos = pos + 7;
                if self.attackers & (1 << up_pos) == 0 {
                    surrounded = false;
                }
            }
    
            // 检查下方
            if row > 0 {
                let down_pos = pos - 7;
                if self.attackers & (1 << down_pos) == 0 {
                    surrounded = false;
                }
            }
    
            // 检查左边
            if col > 0 {
                let left_pos = pos - 1;
                if self.attackers & (1 << left_pos) == 0 {
                    surrounded = false;
                }
            }
        }

        else if  row==3 &&col==4 {
            if row < 6 {
                let up_pos = pos + 7;
                if self.attackers & (1 << up_pos) == 0 {
                    surrounded = false;
                }
            }
    
            // 检查下方
            if row > 0 {
                let down_pos = pos - 7;
                if self.attackers & (1 << down_pos) == 0 {
                    surrounded = false;
                }
            }

            if col < 6 {
                let right_pos = pos + 1;
                if self.attackers & (1 << right_pos) == 0 {
                    surrounded = false;
                }
            }

        }

        else if col==3 && row==2 {

            if row > 0 {
                let down_pos = pos - 7;
                if self.attackers & (1 << down_pos) == 0 {
                    surrounded = false;
                }
            }
                        // 检查左边
            if col > 0 {
                let left_pos = pos - 1;
                if self.attackers & (1 << left_pos) == 0 {
                    surrounded = false;
                }
            }
    
            // 检查右边
            if col < 6 {
                let right_pos = pos + 1;
                if self.attackers & (1 << right_pos) == 0 {
                    surrounded = false;
                }
            }

        }

        else if col==3 && row==4 {
            if row < 6 {
                let up_pos = pos + 7;
                if self.attackers & (1 << up_pos) == 0 {
                    surrounded = false;
                }
            }

            // 检查左边
            if col > 0 {
                let left_pos = pos - 1;
                if self.attackers & (1 << left_pos) == 0 {
                    surrounded = false;
                }
            }
    
            // 检查右边
            if col < 6 {
                let right_pos = pos + 1;
                if self.attackers & (1 << right_pos) == 0 {
                    surrounded = false;
                }
            }
        }
        else{
            if col>0&&col<6&&(row==6 || row==0){
                let left_pos = pos - 1;
                let right_pos = pos + 1;
                if self.attackers & (1 << right_pos) == 0 || self.attackers & (1 << left_pos) == 0{
                    surrounded = false;
                }
            }
            else if row>0&&row<6&&(col==6 || col ==0){
                let up_pos = pos + 7;
                let down_pos = pos - 7;
                    if self.attackers & (1 << up_pos) == 0 || self.attackers & (1 << down_pos) == 0  {
                    surrounded = false;
                }
            }
            else if (row>0&&row<6)&&(col>0&&col<6){
                let up_pos = pos + 7;
                let down_pos = pos - 7;
                let left_pos = pos - 1;
                let right_pos = pos + 1;
                let mut surrounded_lr = true;
                let mut surrounded_ud=true;
                if self.attackers & (1 << right_pos) == 0 || self.attackers & (1 << left_pos) == 0 {
                    surrounded_lr = false;
                }
                if self.attackers & (1 << up_pos) == 0 || self.attackers & (1 << down_pos) == 0{
                    surrounded_ud=false;
                }
                surrounded=surrounded_lr||surrounded_ud;
            }
            else{
                surrounded = false;
            }
        }


        surrounded
    }

    pub fn king_capture(&mut self,to:usize) -> bool {
        let king_pos = match self.get_king_position() {
            Some(pos) => pos,
            None => return false, // 如果找不到国王，返回false
        };
        let mut pos_vec:Vec<usize>= Vec::new();
        // 如果国王被直接包围，返回true
        for &dir in &[-7, 7, -1, 1] {
            let mut next_pos = king_pos as isize;
            
            next_pos += dir;
            
            // 检查是否越界
            if next_pos < 0 || next_pos >= 49 {
                continue;
            }
            
            // 检查是否在同一行/列
            let current_row = king_pos / 7;
            let current_col = king_pos % 7;
            let next_row = (next_pos as usize) / 7;
            let next_col = (next_pos as usize) % 7;
            
            if dir.abs() == 1 && current_row != next_row {
                continue;
            }
            if dir.abs() == 7 && current_col != next_col {
                continue;
            }
            pos_vec.push(next_pos as usize);

        }
        // if self.current_player == Player::Defenders{
        // println!("pos_vec:{:?}",pos_vec);
        // println!("to pos:{:?}",to);
        // println!("if pos_vec contains to:{}",pos_vec.contains(&to));
        // }
        if pos_vec.contains(&to){
            if self.is_directly_surrounded(king_pos) {
                self.king=0;
                return true;
            }
        }

        // 如果国王可以到达边界，返回false
        // if self.can_reach_border(king_pos) {
        //     return false;
        // }

        // 如果国王既没有被直接包围，也无法到达边界，则被包围
        //self.display_board();
        false
    }

    pub fn is_game_over(&self) -> Option<Player> {


        
        // 只有被攻击方完全包围时，游戏结束
        if self.king==0 {
            return Some(Player::Attackers);
        }

        if self.king & 0b000000000000000_1000001_0000000_0000000_0000000_0000000_0000000_1000001 != 0 || self.attackers==0 {
            return Some(Player::Defenders);
        }
        
        None
        
    }

    fn is_path_clear(&self, from: usize, to: usize) -> bool {
        let from_row = from / 7;
        let from_col = from % 7;
        let to_row = to / 7;
        let to_col = to % 7;

        // 确保是直线移动
        if from_row != to_row && from_col != to_col {
            return false;
        }

        let (start, end, step) = if from_row == to_row {
            // 水平移动
            if from_col < to_col {
                (from + 1, to, 1)
            } else {
                (to + 1, from, 1)
            }
        } else {
            // 垂直移动
            if from_row < to_row {
                (from + 7, to, 7)
            } else {
                (to + 7, from, 7)
            }
        };

        for pos in (start..end).step_by(step) {
            if (self.attackers | self.defenders | self.king) & (1 << pos) != 0 {
                return false;
            }
        }
        true
    }

    pub fn evaluate(&self) -> i32 {
        // 国王位置评估

        if self.king==0{
            return -10000;
        }

        let king_score = if self.king & 0b000000000000000_1000001_0000000_0000000_0000000_0000000_0000000_1000001 != 0 {
            return 10000;
        } else {
            let king_pos = self.king.trailing_zeros() as usize;
            let king_row = king_pos / 7;
            let king_col = king_pos % 7;
            
            // 将 usize 转换为 i32 后再使用 abs
            let dist_to_edge = ((3 - king_row as i32).abs())
                .max((3 - king_col as i32).abs());
            // 50 * (4 - dist_to_edge) // 越靠近边缘分数越高
            // if 3-dist_to_edge == 0{
            //     500
            // }else{
            30 * (3 - dist_to_edge)
            // } // 降低边缘得分权重
        };

        // 棋子数量评估
        let piece_score = {
            let defenders_count = self.defenders.count_ones() as i32;
            let attackers_count = self.attackers.count_ones() as i32;
            
            // 修改
            // (defenders_count * 30) - (attackers_count * 25)
            (defenders_count * 25) - (attackers_count * 35) // 增强攻击者权重

        };

        let mobility_score = {
            let king_pos = self.king.trailing_zeros() as usize;
            let directions = [-7, 7, -1, 1];
            let mut mobility = 0;
            
            for &dir in &directions {
                let next_pos = king_pos as isize + dir;
                
                // 检查目标位置是否越界
                if next_pos >= 0 && next_pos < 49 {
                    // 检查目标位置是否为空
                    let next_mask = 1 << next_pos;
                    if (self.attackers | self.defenders | self.king) & next_mask == 0 {
                        mobility += 1;
                    }
                }
            }
            
            // 修改
            // mobility * 10  // 每个可移动方向加 10 分
            mobility * 5 // 降低移动性权重
        };

        // 攻击者围捕国王的优势
        let surround_score = {
            let king_pos = self.king.trailing_zeros() as usize;
            let directions = [-7, 7, -1, 1];
            let mut attackers_adjacent = 0;

            for &dir in &directions {
                let next_pos = king_pos as isize + dir;
                if next_pos >= 0 && next_pos < 49 {
                    let next_mask = 1 << next_pos;
                    if self.attackers & next_mask != 0 {
                        attackers_adjacent += 1;
                    }
                }
            }

            attackers_adjacent * 25 // 每个攻击者临近国王加 20 分
        };


        // 修改
        // return king_score + piece_score + mobility_score;
        return king_score + piece_score + mobility_score - surround_score;

    }

    // --------------加上 king 的possible move
    fn get_king_possible_moves(&self)->Vec<(usize,usize)> {
        let mut moves_with_prior:Vec<(usize,usize)> = Vec::new();
        let mut king_moves = Vec::new();
        let pos=self.king.trailing_zeros() as usize;

        let special_positions = [
            0,      // (0,0)
            6,      // (6,0)
            42,     // (0,6)
            48,     // (6,6)
            
        ];

        for &dir in &[-7, 7, -1, 1] {
            let mut next_pos = pos as isize;
            loop {
                next_pos += dir;
                
                // 检查是否越界
                if next_pos < 0 || next_pos >= 49 {
                    break;
                }
                
                // 检查是否在同一行/列
                let current_row = pos / 7;
                let current_col = pos % 7;
                let next_row = (next_pos as usize) / 7;
                let next_col = (next_pos as usize) % 7;
                
                if dir.abs() == 1 && current_row != next_row {
                    break;
                }
                if dir.abs() == 7 && current_col != next_col {
                    break;
                }


                // 检查目标位置是否被占据
                let next_mask = 1 << next_pos;
                if (self.attackers | self.defenders) & next_mask != 0 {
                    break;
                }
                

                if special_positions.contains(&(next_pos as usize)){
                    moves_with_prior.push((pos,next_pos as usize));
                }else {
                    king_moves.push((pos, next_pos as usize));
                }

            }


        }
        let mut rng = thread_rng(); // 创建随机数生成器
        king_moves.shuffle(&mut rng); 
        king_moves.extend(moves_with_prior);

        king_moves
    }

    // --------------加上 king 的possible move


    pub fn get_possible_moves(&self) -> Vec<(usize, usize)> {
        let mut moves = Vec::new();
        let pieces = match self.current_player {
            Player::Attackers => self.attackers,
            Player::Defenders => self.defenders,
        };

        let special_positions = [
            0,      // (0,0)
            6,      // (6,0)
            42,     // (0,6)
            48,     // (6,6)
            
        ];
        let center=[
            24
        ];

        for pos in 0..49 {
            if (pieces & (1 << pos)) != 0 {
                // 检查四个方向的可能移动
                for &dir in &[-7, 7, -1, 1] {
                    let mut next_pos = pos as isize;
                    loop {
                        next_pos += dir;
                        
                        // 检查是否越界
                        if next_pos < 0 || next_pos >= 49 {
                            break;
                        }
                        
                        // 检查是否在同一行/列
                        let current_row = pos / 7;
                        let current_col = pos % 7;
                        let next_row = (next_pos as usize) / 7;
                        let next_col = (next_pos as usize) % 7;
                        
                        if dir.abs() == 1 && current_row != next_row {
                            break;
                        }
                        if dir.abs() == 7 && current_col != next_col {
                            break;
                        }

                        if special_positions.contains(&(next_pos as usize)) && (self.attackers & (1 << pos) != 0 || self.defenders & (1 << pos) != 0){
                            break;
                        }


                        // 检查目标位置是否被占据
                        let next_mask = 1 << next_pos;
                        if (self.attackers | self.defenders | self.king) & next_mask != 0 {
                            break;
                        }

                        if center.contains(&(next_pos as usize)) && (self.attackers & (1 << pos) != 0 || self.defenders & (1 << pos) != 0){
                            continue;
                        }

                        moves.push((pos, next_pos as usize));


                    }
                }
            }
        }
        let mut rng = thread_rng(); // 创建随机数生成器
        moves.shuffle(&mut rng); 
        if pieces==self.defenders{
            let king_moves = self.get_king_possible_moves();
            moves.extend(king_moves);
            return moves;
        }else {
            moves
        }
    }

       // ----------- ilegal move 1.--------------
    pub fn is_not_validation_moves(&self, from: usize, to: usize) -> bool {
        let checks = vec![
            // 1. 检查起始点和目标点是否相同
            (from == to, "Error: The 'from' and 'to' positions are the same!"),
            
            // 2. 检查起始点是否为空
            ((self.attackers | self.defenders | self.king) & (1 << from) == 0,
             "Error: The 'from' position is empty!"),
            
            // 3. 检查棋子是否属于当前玩家
            (!self.is_current_player_piece(from),
             "Error: The piece at 'from' does not belong to the current player!"),
            
            // 4. 检查是否是特殊位置移动
            (self.is_special_position_violation(from, to),
             "Error: A pawn cannot access the special position!"),
            
            // 5. 检查是否是直线移动
            (!self.is_straight_move(from, to),
             "Error: The move is not horizontal or vertical!"),
            
            // 6. 检查路径上是否有阻碍
            (!self.is_path_clear(from, to),
             "Error: There is at least one piece blocking the path between 'from' and 'to'!"),
            
            // 7. 检查目标位置是否被占据
            ((self.attackers | self.defenders | self.king) & (1 << to) != 0,
             "Error: The 'to' position is already occupied!")
        ];
        
        let mut is_not_valid = false;
        let mut err_counter = 0;
        for (condition, message) in checks {
            if condition {
                err_counter += 1;
                println!("|={}.{}", err_counter, message);
                is_not_valid = true;
            }
        }

        if is_not_valid {
            eprintln!("|==Your move is 'illegal', please check the error above and make a 'legal' move.");
        }
        is_not_valid
    }

    fn is_current_player_piece(&self, pos: usize) -> bool {
        let mask = 1 << pos;
        match self.current_player {
            Player::Attackers => self.attackers & mask != 0,
            Player::Defenders => (self.defenders | self.king) & mask != 0,
        }
    }

    fn is_special_position_violation(&self, from: usize, to: usize) -> bool {
        let special_positions = [
            0,      // (0,0)
            6,      // (6,0)
            42,     // (0,6)
            48,     // (6,6)
            24,     // (3,3)
        ];
        
        // 如果移动的是普通棋子（不是国王）且目标是特殊位置
        let is_king = self.king & (1 << from) != 0;
        !is_king && special_positions.contains(&to)
    }
}
