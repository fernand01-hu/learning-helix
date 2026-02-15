pub enum Mode { Normal, Insert }

pub struct GameState {
    pub target_code: String,
    pub user_input: String,
    pub cursor_pos: usize,
    pub mode: Mode,
}

impl GameState {
    pub fn new(raw_code: String, inject_bugs: bool) -> Self {
        let mut target = raw_code;
        if inject_bugs {
            // Introduce a visible bug for the user to "Fix" by typing correctly
            target = target.replace("fn", "func").replace("let", "var");
        }
        
        Self {
            target_code: target,
            user_input: String::new(),
            cursor_pos: 0,
            mode: Mode::Normal,
        }
    }

    pub fn handle_helix_nav(&mut self, c: char) {
        match c {
            'l' => if self.cursor_pos < self.target_code.len() { self.cursor_pos += 1 },
            'h' => if self.cursor_pos > 0 { self.cursor_pos -= 1 },
            'w' => { /* logic for next word */ },
            'i' => self.mode = Mode::Insert,
            _ => {}
        }
    }
}
