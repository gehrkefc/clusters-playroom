use crate::types::{Vec2, CANVAS_H, CANVAS_W};

pub struct Camera {
    pub pos: Vec2,
    pub shake_timer: f64,
    pub shake_intensity: f64,
    pub time: f64,
}

impl Camera {
    pub fn new() -> Self {
        Self {
            pos: Vec2::new(0.0, 0.0),
            shake_timer: 0.0,
            shake_intensity: 0.0,
            time: 0.0,
        }
    }

    pub fn snap(&mut self, target: Vec2, level_w: f64, level_h: f64, top_down: bool) {
        let max_x = (level_w - CANVAS_W).max(0.0);
        let max_y = (level_h - CANVAS_H).max(0.0);
        let cx = if top_down { 0.5 } else { 0.36 };
        let cy = if top_down { 0.5 } else { 0.55 };
        self.pos.x = (target.x - CANVAS_W * cx).clamp(0.0, max_x);
        self.pos.y = (target.y - CANVAS_H * cy).clamp(0.0, max_y);
    }

    pub fn update(&mut self, target: Vec2, level_w: f64, level_h: f64, top_down: bool, dt: f64) {
        self.time += dt;
        let max_x = (level_w - CANVAS_W).max(0.0);
        let max_y = (level_h - CANVAS_H).max(0.0);
        let cx = if top_down { 0.5 } else { 0.36 };
        let cy = if top_down { 0.5 } else { 0.55 };
        let desired_x = (target.x - CANVAS_W * cx).clamp(0.0, max_x);
        let desired_y = (target.y - CANVAS_H * cy).clamp(0.0, max_y);

        let smooth = 1.0 - (-8.5 * dt).exp();
        self.pos.x += (desired_x - self.pos.x) * smooth;
        self.pos.y += (desired_y - self.pos.y) * smooth;

        if self.shake_timer > 0.0 {
            self.shake_timer = (self.shake_timer - dt).max(0.0);
        }
    }

    pub fn trigger_shake(&mut self, intensity: f64, duration: f64) {
        self.shake_intensity = self.shake_intensity.max(intensity);
        self.shake_timer = self.shake_timer.max(duration);
    }

    pub fn offset(&self) -> Vec2 {
        if self.shake_timer <= 0.0 {
            return self.pos;
        }
        let mag = self.shake_intensity * (self.shake_timer * 6.0).min(1.0);
        let sx = (self.time * 67.0).sin() * mag;
        let sy = (self.time * 89.0).cos() * mag;
        Vec2::new(self.pos.x + sx, self.pos.y + sy)
    }
}
