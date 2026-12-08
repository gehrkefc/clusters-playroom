use web_sys::{AudioContext, OscillatorType};

#[derive(Clone, Copy, Debug)]
pub enum Sfx {
    Jump,
    Spring,
    PodEnter,
    PodBreak,
    Collect,
    Hurt,
    Switch,
    LaserBeam,
    Win,
}

pub struct AudioSynth {
    ctx: Option<AudioContext>,
    pub muted: bool,
}

impl AudioSynth {
    pub fn new() -> Self {
        Self {
            ctx: None,
            muted: false,
        }
    }

    pub fn unlock(&mut self) {
        if self.muted {
            return;
        }
        #[cfg(target_arch = "wasm32")]
        {
            if self.ctx.is_none() {
                if let Ok(ctx) = AudioContext::new() {
                    self.ctx = Some(ctx);
                }
            }
            if let Some(ctx) = &self.ctx {
                let _ = ctx.resume();
            }
        }
    }

    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
    }

    pub fn play(&mut self, sfx: Sfx) {
        if self.muted {
            return;
        }
        self.unlock();
        let Some(ctx) = &self.ctx else {
            return;
        };
        let now = ctx.current_time();
        match sfx {
            Sfx::Jump => self.tone(ctx, OscillatorType::Square, 260.0, 520.0, now, 0.11, 0.09),
            Sfx::Spring => self.tone(ctx, OscillatorType::Triangle, 280.0, 860.0, now, 0.18, 0.12),
            Sfx::PodEnter => {
                self.tone(ctx, OscillatorType::Sine, 440.0, 554.0, now, 0.09, 0.09);
                self.tone(
                    ctx,
                    OscillatorType::Sine,
                    659.0,
                    880.0,
                    now + 0.07,
                    0.12,
                    0.09,
                );
            }
            Sfx::PodBreak => {
                self.tone(ctx, OscillatorType::Sawtooth, 380.0, 95.0, now, 0.22, 0.12);
            }
            Sfx::Collect => {
                self.tone(ctx, OscillatorType::Square, 660.0, 660.0, now, 0.07, 0.08);
                self.tone(
                    ctx,
                    OscillatorType::Square,
                    990.0,
                    1020.0,
                    now + 0.07,
                    0.14,
                    0.09,
                );
            }
            Sfx::Hurt => {
                self.tone(ctx, OscillatorType::Sawtooth, 190.0, 75.0, now, 0.18, 0.12);
            }
            Sfx::Switch => {
                self.tone(ctx, OscillatorType::Square, 520.0, 780.0, now, 0.08, 0.08);
            }
            Sfx::LaserBeam => {
                self.tone(ctx, OscillatorType::Sawtooth, 980.0, 260.0, now, 0.24, 0.11);
            }
            Sfx::Win => {
                let notes = [523.25, 659.25, 783.99, 1046.5];
                for (i, freq) in notes.iter().enumerate() {
                    let t = now + (i as f64) * 0.09;
                    let dur = if i == 3 { 0.28 } else { 0.09 };
                    self.tone(ctx, OscillatorType::Square, *freq, *freq, t, dur, 0.09);
                }
            }
        }
    }

    fn tone(
        &self,
        ctx: &AudioContext,
        osc_type: OscillatorType,
        freq_start: f64,
        freq_end: f64,
        start_time: f64,
        duration: f64,
        peak_gain: f64,
    ) {
        let Ok(osc) = ctx.create_oscillator() else {
            return;
        };
        let Ok(gain) = ctx.create_gain() else {
            return;
        };

        osc.set_type(osc_type);
        let freq = osc.frequency();
        let _ = freq.set_value_at_time(freq_start as f32, start_time);
        if (freq_start - freq_end).abs() > 1.0 {
            let _ = freq.exponential_ramp_to_value_at_time(
                freq_end.max(20.0) as f32,
                start_time + duration,
            );
        }

        let g = gain.gain();
        let _ = g.set_value_at_time(0.0001, start_time);
        let _ = g.linear_ramp_to_value_at_time(peak_gain as f32, start_time + 0.012);
        let _ = g.exponential_ramp_to_value_at_time(0.0001, start_time + duration);

        let _ = osc.connect_with_audio_node(&gain);
        let _ = gain.connect_with_audio_node(&ctx.destination());

        let _ = osc.start_with_when(start_time);
        let _ = osc.stop_with_when(start_time + duration + 0.02);
    }
}
