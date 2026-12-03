use std::collections::HashSet;

pub struct InputState {
    pressed: HashSet<String>,
    just_pressed: HashSet<String>,
    just_released: HashSet<String>,
    jump_buffer_timer: f64,
}

impl InputState {
    pub fn new() -> Self {
        Self {
            pressed: HashSet::new(),
            just_pressed: HashSet::new(),
            just_released: HashSet::new(),
            jump_buffer_timer: 0.0,
        }
    }

    pub fn on_key_down(&mut self, code: &str) {
        if !self.pressed.contains(code) {
            self.just_pressed.insert(code.to_string());
            if Self::is_jump_code(code) {
                self.jump_buffer_timer = 0.105; // 105ms jump buffer
            }
        }
        self.pressed.insert(code.to_string());
    }

    pub fn on_key_up(&mut self, code: &str) {
        if self.pressed.remove(code) {
            self.just_released.insert(code.to_string());
        }
    }

    pub fn clear(&mut self) {
        self.pressed.clear();
        self.just_pressed.clear();
        self.just_released.clear();
        self.jump_buffer_timer = 0.0;
    }

    pub fn tick_timers(&mut self, dt: f64) {
        if self.jump_buffer_timer > 0.0 {
            self.jump_buffer_timer = (self.jump_buffer_timer - dt).max(0.0);
        }
    }

    pub fn end_frame(&mut self) {
        self.just_pressed.clear();
        self.just_released.clear();
    }

    fn is_jump_code(code: &str) -> bool {
        matches!(code, "Space" | "ArrowUp" | "KeyW")
    }

    pub fn left(&self) -> bool {
        self.pressed.contains("ArrowLeft") || self.pressed.contains("KeyA")
    }

    pub fn right(&self) -> bool {
        self.pressed.contains("ArrowRight") || self.pressed.contains("KeyD")
    }

    pub fn up(&self) -> bool {
        self.pressed.contains("ArrowUp") || self.pressed.contains("KeyW")
    }

    pub fn down(&self) -> bool {
        self.pressed.contains("ArrowDown") || self.pressed.contains("KeyS")
    }

    pub fn jump_held(&self) -> bool {
        self.pressed.contains("Space")
            || self.pressed.contains("ArrowUp")
            || self.pressed.contains("KeyW")
    }

    pub fn jump_just_released(&self) -> bool {
        self.just_released.contains("Space")
            || self.just_released.contains("ArrowUp")
            || self.just_released.contains("KeyW")
    }

    pub fn jump_buffered(&self) -> bool {
        self.jump_buffer_timer > 0.0
    }

    pub fn consume_jump_buffer(&mut self) {
        self.jump_buffer_timer = 0.0;
    }

    pub fn interact_just_pressed(&self) -> bool {
        self.just_pressed.contains("KeyE") || self.just_pressed.contains("ShiftLeft")
    }

    pub fn restart_just_pressed(&self) -> bool {
        self.just_pressed.contains("KeyR")
    }

    pub fn shoot_just_pressed(&self) -> bool {
        self.just_pressed.contains("KeyF")
            || self.just_pressed.contains("ShiftLeft")
            || self.just_pressed.contains("KeyX")
    }
}
