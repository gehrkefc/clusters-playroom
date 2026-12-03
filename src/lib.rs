mod audio;
mod camera;
mod deployment;
mod input;
mod levels;
mod physics;
mod renderer;
mod types;

use audio::{AudioSynth, Sfx};
use camera::Camera;
use deployment::{DeployPhase, DeploymentCrate, SlotResult};
use input::InputState;
use physics::{
    spawn_particles, step_player, step_player_topdown, tick_gas, DEPLOY_DOOR_H, DEPLOY_DOOR_SECS,
    FIXED_DT,
};
use std::collections::{HashMap, HashSet};
use types::{
    CloneBot, DialogueData, Enemy, EnemyKind, FrameEvent, InteractableKind, LevelData, Particle,
    Player, Projectile, Rect, TileKind, Vec2, CANVAS_H, CANVAS_W,
};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, HtmlImageElement};

#[wasm_bindgen]
pub struct GameEngine {
    canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    render_scale_x: f64,
    render_scale_y: f64,
    level: LevelData,
    player: Player,
    clones: Vec<CloneBot>,
    particles: Vec<Particle>,
    projectiles: Vec<Projectile>,
    camera: Camera,
    input: InputState,
    audio: AudioSynth,
    accumulator: f64,
    time: f64,
    tooltip_timer: f64,
    current_tooltip: Option<String>,
    pending_dialogue: Option<DialogueData>,
    pending_artifact: Option<String>,
    pending_enter_level: Option<String>,
    pending_open_museum: bool,
    pending_yaml_modal: Option<String>,
    pending_secret_modal: Option<String>,
    completed_worlds: HashSet<String>,
    assets: HashMap<String, HtmlImageElement>,
    score: u32,
    coins: u32,
    level_completed: bool,
    is_victory: bool,
    deploy: DeploymentCrate,
}

#[wasm_bindgen]
impl GameEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(canvas_id: &str) -> Result<GameEngine, JsValue> {
        console_error_panic_hook::set_once();

        let window = web_sys::window().ok_or_else(|| JsValue::from_str("No window"))?;
        let document = window
            .document()
            .ok_or_else(|| JsValue::from_str("No document"))?;
        let el = document
            .get_element_by_id(canvas_id)
            .ok_or_else(|| JsValue::from_str("Canvas element not found"))?;
        let canvas: HtmlCanvasElement = el.dyn_into()?;
        canvas.set_width((CANVAS_W as u32) * 2);
        canvas.set_height((CANVAS_H as u32) * 2);

        let ctx = canvas
            .get_context("2d")?
            .ok_or_else(|| JsValue::from_str("2d context unavailable"))?
            .dyn_into::<CanvasRenderingContext2d>()?;

        let level =
            levels::load_level_by_id("control-plane-plaza").map_err(|e| JsValue::from_str(&e))?;
        let mut player = Player::new(level.spawn);
        if level.id == "rancher-frontier" {
            player.in_mech = true;
        }
        let mut camera = Camera::new();
        camera.snap(player.pos, level.width, level.height, level.is_top_down);

        let intro = level.intro_tooltip.clone();
        Ok(GameEngine {
            canvas,
            ctx,
            render_scale_x: 2.0,
            render_scale_y: 2.0,
            level,
            player,
            clones: Vec::new(),
            particles: Vec::new(),
            projectiles: Vec::new(),
            camera,
            input: InputState::new(),
            audio: AudioSynth::new(),
            accumulator: 0.0,
            time: 0.0,
            tooltip_timer: if intro.is_some() { 4.5 } else { 0.0 },
            current_tooltip: intro,
            pending_dialogue: None,
            pending_artifact: None,
            pending_enter_level: None,
            pending_open_museum: false,
            pending_yaml_modal: None,
            pending_secret_modal: None,
            completed_worlds: HashSet::new(),
            assets: HashMap::new(),
            score: 0,
            coins: 0,
            level_completed: false,
            is_victory: false,
            deploy: DeploymentCrate::new(),
        })
    }

    pub fn set_saved_stats(&mut self, coins: u32, score: u32) {
        self.coins = coins;
        self.score = score;
    }

    pub fn register_image(&mut self, key: &str, img: HtmlImageElement) {
        self.assets.insert(key.to_string(), img);
    }

    pub fn set_canvas_pixels(&mut self, w: u32, h: u32) {
        let cw = w.clamp(960, 3840);
        let ch = h.clamp(540, 2160);
        if self.canvas.width() != cw || self.canvas.height() != ch {
            self.canvas.set_width(cw);
            self.canvas.set_height(ch);
        }
        self.render_scale_x = cw as f64 / CANVAS_W;
        self.render_scale_y = ch as f64 / CANVAS_H;
    }

    pub fn set_completed_worlds(&mut self, completed_csv: &str) {
        self.completed_worlds = completed_csv
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
    }

    pub fn load_plaza(&mut self, from_world: &str) -> Result<(), JsValue> {
        let mut level =
            levels::load_level_by_id("control-plane-plaza").map_err(|e| JsValue::from_str(&e))?;
        if !from_world.is_empty() {
            for item in &level.interactables {
                if let InteractableKind::LevelPortal { level_id, .. } = &item.kind {
                    if level_id == from_world {
                        let sy = if item.rect.y > 540.0 {
                            item.rect.y - 46.0
                        } else {
                            item.rect.y + item.rect.h + 12.0
                        };
                        level.spawn = Vec2::new(item.rect.x + 18.0, sy);
                        break;
                    }
                }
            }
        }
        self.init_level_state(level, false);
        Ok(())
    }

    pub fn load_level(&mut self, level_id: &str) -> Result<(), JsValue> {
        let level = levels::load_level_by_id(level_id).map_err(|e| JsValue::from_str(&e))?;
        self.init_level_state(level, false);
        Ok(())
    }

    pub fn restart_level(&mut self) {
        if let Ok(fresh) = levels::load_level_by_id(&self.level.id) {
            self.init_level_state(fresh, false);
        }
    }

    pub fn on_key_down(&mut self, code: &str) {
        self.audio.unlock();
        self.input.on_key_down(code);
    }

    pub fn on_key_up(&mut self, code: &str) {
        self.input.on_key_up(code);
    }

    pub fn clear_input(&mut self) {
        self.input.clear();
    }

    pub fn set_muted(&mut self, muted: bool) {
        self.audio.set_muted(muted);
    }

    pub fn tick(&mut self, dt_ms: f64) -> JsValue {
        let dt_sec = (dt_ms / 1000.0).clamp(0.0, 0.05);
        self.accumulator += dt_sec;

        while self.accumulator >= FIXED_DT {
            self.step_fixed();
            self.accumulator -= FIXED_DT;
        }

        let cam_off = self.camera.offset();
        renderer::render_scene(
            &self.ctx,
            &self.level,
            &self.player,
            &self.clones,
            &self.particles,
            &self.projectiles,
            &self.completed_worlds,
            &self.assets,
            cam_off,
            self.render_scale_x,
            self.render_scale_y,
            self.score,
            self.coins,
            self.time,
            &self.deploy,
        );

        let (boss_hp, boss_max_hp, cluster_health) = if let Some(b) = &self.level.boss {
            (Some(b.hp), Some(b.max_hp), Some(b.cluster_health))
        } else {
            (None, None, None)
        };

        let event = FrameEvent {
            level_id: self.level.id.clone(),
            level_name: format!("{} ({})", self.level.name, self.level.subtitle),
            health: self.player.health,
            max_health: self.player.max_health,
            lives: self.player.lives,
            score: self.score,
            coins: self.coins,
            active_ability: self.compute_active_ability(),
            tooltip: if self.tooltip_timer > 0.0 {
                self.current_tooltip.clone()
            } else {
                None
            },
            dialogue: self.pending_dialogue.take(),
            artifact_collected: self.pending_artifact.take(),
            level_completed: self.level_completed,
            boss_hp,
            boss_max_hp,
            cluster_health,
            is_victory: self.is_victory,
            enter_level: self.pending_enter_level.take(),
            open_museum: std::mem::take(&mut self.pending_open_museum),
            yaml_modal: self.pending_yaml_modal.take(),
            secret_found: self.pending_secret_modal.take(),
        };
        self.level_completed = false;
        self.is_victory = false;

        serde_wasm_bindgen::to_value(&event).unwrap_or(JsValue::NULL)
    }
}

impl GameEngine {
    fn init_level_state(&mut self, level: LevelData, preserve_pv: bool) {
        let old_pv = self.level.pv_keys_stored;
        self.level = level;
        if preserve_pv {
            self.level.pv_keys_stored = old_pv;
            for item in &mut self.level.interactables {
                if let InteractableKind::PvChest(idx) = item.kind {
                    if old_pv[idx as usize] {
                        item.triggered = true;
                    }
                } else if let InteractableKind::DataKey(idx) = item.kind {
                    if old_pv[idx as usize] {
                        item.active = false;
                    }
                }
            }
            if old_pv[0] && old_pv[1] {
                for item in &mut self.level.interactables {
                    if matches!(item.kind, InteractableKind::EtcdVaultGate) {
                        item.active = false;
                    }
                }
            }
        }

        self.player = Player::new(self.level.spawn);
        if self.level.id == "rancher-frontier" {
            self.player.in_mech = true;
        }
        self.clones.clear();
        self.particles.clear();
        self.projectiles.clear();
        self.input.clear();
        self.camera.snap(
            self.player.pos,
            self.level.width,
            self.level.height,
            self.level.is_top_down,
        );
        self.accumulator = 0.0;
        self.current_tooltip = self.level.intro_tooltip.clone();
        self.tooltip_timer = if self.current_tooltip.is_some() {
            4.5
        } else {
            0.0
        };
        self.pending_dialogue = None;
        self.pending_artifact = None;
        self.pending_enter_level = None;
        self.pending_open_museum = false;
        self.pending_yaml_modal = None;
        self.pending_secret_modal = None;
        self.level_completed = false;
        self.is_victory = false;
        self.deploy = DeploymentCrate::new();
    }

    fn set_tooltip(&mut self, msg: &str, dur: f64) {
        self.current_tooltip = Some(msg.to_string());
        self.tooltip_timer = dur;
    }

    fn compute_active_ability(&self) -> String {
        if self.player.in_mech {
            return "Rancher Mech".to_string();
        }
        if self.player.in_pod {
            let mut tags = vec![format!("Gecko Suit ({:.1}s)", self.player.pod_timer)];
            if self.player.has_latest_image {
                tags.push("[app:latest]".to_string());
            }
            if self.player.has_env_config {
                tags.push("[ENV:8080]".to_string());
            }
            if self.player.has_battery {
                tags.push("Secret Key".to_string());
            }
            return tags.join(" + ");
        }
        if self.player.has_latest_image {
            return "Holding [app:latest] -> Enter Pod Station!".to_string();
        }
        if self.player.has_env_config {
            return "Holding [ENV:8080] -> Apply to auth-worker!".to_string();
        }
        if self.player.carrying_pod_id.is_some() {
            return if self.player.has_rocket {
                "Holding Pod + Rocket — hold Jump to fly".to_string()
            } else {
                "Holding Pod -> Deployment bay".to_string()
            };
        }
        if self.player.has_rocket {
            let fly = if self.player.gas <= 0.0 {
                "Rocket — GAS refilling"
            } else {
                "Rocket — hold Jump to fly"
            };
            return if self.player.has_deploy_key {
                format!("{fly}. Key — press E at the gate")
            } else {
                fly.to_string()
            };
        }
        if self.player.has_deploy_key {
            return "Deploy key — press E at the gate".to_string();
        }
        if self.level.id == "deployment-speedway"
            && (self.deploy.count() > 0 || self.deploy.phase != DeployPhase::Filling)
        {
            return format!("Deployment {}/3", self.deploy.count());
        }
        if !self.clones.is_empty() {
            let alive = 1 + self.clones.iter().filter(|c| c.alive).count();
            return format!("ReplicaSet ({alive}/3)");
        }
        if let Some(route) = &self.player.route_badge {
            return format!("Route Badge: {route}");
        }
        if self.player.has_secret {
            return "Secret: ******".to_string();
        }
        if let Some(k) = self.player.carrying_key {
            return format!("Carrying Data Key #{} (Ephemeral)", k + 1);
        }
        "Geeko (Exposed)".to_string()
    }

    fn step_fixed(&mut self) {
        self.time += FIXED_DT;
        if self.tooltip_timer > 0.0 {
            self.tooltip_timer = (self.tooltip_timer - FIXED_DT).max(0.0);
        }

        if self.input.restart_just_pressed() {
            self.restart_level();
            return;
        }

        self.input.tick_timers(FIXED_DT);

        if self.player.shoot_cooldown > 0.0 {
            self.player.shoot_cooldown = (self.player.shoot_cooldown - FIXED_DT).max(0.0);
        }

        if self.player.in_pod {
            self.player.pod_timer = (self.player.pod_timer - FIXED_DT).max(0.0);
            if self.player.pod_timer <= 0.0 {
                self.restore_pod_suit();
                self.audio.play(Sfx::PodBreak);
                spawn_particles(&mut self.particles, self.player.pos, "#F59E0B", 12, 110.0);
                self.set_tooltip(
                    "Gecko Suit expired (6s)! Suit returned to Pod Wrapper.",
                    2.6,
                );
            }
        }

        if self.level.is_top_down {
            step_player_topdown(&mut self.player, &self.level, &self.input);
        } else {
            if self.player.has_rocket {
                let before = self.player.gas;
                let (gas, flight) = tick_gas(self.player.gas, self.input.jump_held(), FIXED_DT);
                self.player.gas = gas;
                self.player.rocket_flight = flight;
                if before > 0.0 && gas <= 0.0 {
                    self.audio.play(Sfx::Switch);
                    spawn_particles(&mut self.particles, self.player.pos, "#38BDF8", 10, 80.0);
                    self.set_tooltip(
                        "Out of gas! Release Jump and wait for the GAS bar to refill.",
                        2.4,
                    );
                }
            } else {
                self.player.rocket_flight = false;
            }
            if self.input.shoot_just_pressed() && self.player.shoot_cooldown <= 0.0 {
                self.player.shoot_cooldown = 0.22;
                let dir = if self.player.facing >= 0.0 { 1.0 } else { -1.0 };
                let sx = if dir > 0.0 {
                    self.player.pos.x + self.player.size.x
                } else {
                    self.player.pos.x - 14.0
                };
                self.projectiles.push(Projectile {
                    pos: Vec2::new(sx, self.player.pos.y + 10.0),
                    vel: Vec2::new(540.0 * dir, 0.0),
                    size: Vec2::new(14.0, 8.0),
                    life: 1.1,
                    active: true,
                });
                self.audio.play(Sfx::Switch);
            }
            step_player(
                &mut self.player,
                &self.level,
                &mut self.input,
                &mut self.audio,
                &mut self.particles,
            );
        }

        self.update_shifting_pods();
        self.update_rolling_wave();
        self.update_projectiles();
        self.update_enemies();
        self.update_clones();
        self.update_boss();
        self.handle_interactables();
        self.update_deployment();
        self.check_hazards();
        self.update_particles();

        self.camera.update(
            self.player.pos,
            self.level.width,
            self.level.height,
            self.level.is_top_down,
            FIXED_DT,
        );

        self.input.end_frame();
    }

    fn update_shifting_pods(&mut self) {
        for item in &mut self.level.interactables {
            if let InteractableKind::ShiftingPod {
                base_pos,
                alt_pos,
                period,
                ..
            } = &item.kind
            {
                item.timer += FIXED_DT;
                if item.timer >= *period {
                    item.timer = 0.0;
                    item.triggered = !item.triggered;
                    let target = if item.triggered { *alt_pos } else { *base_pos };
                    item.rect.x = target.x;
                    item.rect.y = target.y;
                }
            }
        }
    }

    fn update_rolling_wave(&mut self) {
        if let Some(wx) = self.level.rolling_wave_x {
            let next_x = wx + 210.0 * FIXED_DT;
            for tile in &mut self.level.tiles {
                if tile.kind == TileKind::V1Platform && tile.rect.x <= next_x {
                    tile.kind = TileKind::V2Platform;
                }
            }
            let flipped: Vec<u8> = self
                .level
                .interactables
                .iter()
                .filter_map(|item| match item.kind {
                    InteractableKind::DeployBay(idx) if item.rect.x <= next_x => Some(idx),
                    _ => None,
                })
                .collect();
            for idx in flipped {
                self.deploy.mark_v2(idx as usize);
            }
            if next_x >= self.level.width {
                self.level.rolling_wave_x = None;
                self.level.rolling_done = true;
                self.set_tooltip("Rolling Update Complete: 100% v2 Zero-Downtime!", 3.2);
            } else {
                self.level.rolling_wave_x = Some(next_x);
            }
        }
    }

    fn update_projectiles(&mut self) {
        let mut msg: Option<(String, f64)> = None;
        for proj in &mut self.projectiles {
            if !proj.active {
                continue;
            }
            proj.pos.x += proj.vel.x * FIXED_DT;
            proj.life -= FIXED_DT;
            if proj.life <= 0.0 {
                proj.active = false;
                continue;
            }
            let pr = proj.rect();
            for enemy in &mut self.level.enemies {
                if !enemy.active
                    || enemy.is_pending
                    || enemy.applying_timer > 0.0
                    || !enemy.supports_oom_tune
                {
                    continue;
                }
                if pr.intersects(&enemy.rect()) {
                    proj.active = false;
                    enemy.mem_mi = enemy.mem_mi.saturating_add(32);
                    if enemy.mem_mi == enemy.target_mem_mi {
                        enemy.vel = Vec2::default();
                        enemy.pos.y = enemy.base_y;
                        if self.level.id == "deployment-speedway" {
                            enemy.is_running = false;
                            enemy.applying_timer = 2.0;
                            self.audio.play(Sfx::Switch);
                            spawn_particles(
                                &mut self.particles,
                                enemy.rect().center(),
                                "#38BDF8",
                                12,
                                110.0,
                            );
                            msg = Some((
                                format!("{}: 512Mi reached. APPLYING the Pod...", enemy.pod_name),
                                2.4,
                            ));
                        } else {
                            enemy.is_running = true;
                            enemy.grace_timer = if enemy.supports_overalloc { 1.15 } else { 0.0 };
                            self.score = self.score.saturating_add(250);
                            self.audio.play(Sfx::Win);
                            spawn_particles(
                                &mut self.particles,
                                enemy.rect().center(),
                                "#30BA78",
                                16,
                                130.0,
                            );
                            msg = Some((
                                format!("{}: 512Mi OK -> +250 PTS! Pod Running!", enemy.pod_name),
                                2.8,
                            ));
                        }
                    } else if enemy.mem_mi < enemy.target_mem_mi {
                        self.score = self.score.saturating_add(25);
                        self.audio.play(Sfx::Collect);
                        spawn_particles(
                            &mut self.particles,
                            enemy.rect().center(),
                            "#38BDF8",
                            8,
                            90.0,
                        );
                        msg = Some((
                            format!(
                                "{}: Memory bumped to {}Mi / {}Mi (+32Mi)",
                                enemy.pod_name, enemy.mem_mi, enemy.target_mem_mi
                            ),
                            2.2,
                        ));
                    } else if enemy.supports_overalloc
                        && enemy.grace_timer <= 0.0
                        && enemy.mem_mi > enemy.max_node_mem_mi
                    {
                        enemy.is_running = false;
                        enemy.is_pending = true;
                        enemy.pending_timer = 3.2;
                        self.audio.play(Sfx::PodBreak);
                        spawn_particles(
                            &mut self.particles,
                            enemy.rect().center(),
                            "#F59E0B",
                            14,
                            120.0,
                        );
                        msg = Some((
                            format!(
                                "{}: {}Mi > Node RAM! Pending: Insufficient memory (resetting...)",
                                enemy.pod_name, enemy.mem_mi
                            ),
                            3.0,
                        ));
                    } else if enemy.is_running {
                        self.audio.play(Sfx::Collect);
                        spawn_particles(
                            &mut self.particles,
                            enemy.rect().center(),
                            "#30BA78",
                            6,
                            80.0,
                        );
                    }
                    break;
                }
            }
        }
        self.projectiles.retain(|p| p.active);
        if let Some((m, d)) = msg {
            self.set_tooltip(&m, d);
        }
    }

    fn update_enemies(&mut self) {
        let p_rect = self.player.rect();
        let mut drain_amount: u8 = 0;
        let mut drain_reason: Option<&'static str> = None;
        let mut patched_crashloop: Option<&'static str> = None;
        let mut spawned_spikes: Vec<Enemy> = Vec::new();
        let mut grab_pod_id: Option<usize> = None;
        let mut grab_blocked = false;
        let hands_free = self.player.carrying_pod_id.is_none()
            && !self.player.has_latest_image
            && !self.player.has_env_config
            && !self.player.has_battery
            && self.player.carrying_key.is_none();

        for enemy in &mut self.level.enemies {
            if !enemy.active {
                continue;
            }
            if enemy.grace_timer > 0.0 {
                enemy.grace_timer = (enemy.grace_timer - FIXED_DT).max(0.0);
            }
            if enemy.is_pending {
                enemy.pos.y = enemy.base_y - 68.0;
                enemy.pending_timer -= FIXED_DT;
                if enemy.pending_timer <= 0.0 {
                    enemy.is_pending = false;
                    enemy.mem_mi = 384;
                    enemy.pos.y = enemy.base_y;
                }
                continue;
            }
            if enemy.applying_timer > 0.0 {
                enemy.pos.y = enemy.base_y;
                enemy.vel = Vec2::default();
                enemy.applying_timer = (enemy.applying_timer - FIXED_DT).max(0.0);
                if enemy.applying_timer <= 0.0 {
                    enemy.is_running = true;
                    self.score = self.score.saturating_add(250);
                    self.audio.play(Sfx::Win);
                    spawn_particles(
                        &mut self.particles,
                        enemy.rect().center(),
                        "#30BA78",
                        20,
                        150.0,
                    );
                    patched_crashloop = Some(match enemy.kind {
                        EnemyKind::OomKilled => "oom_done",
                        EnemyKind::CrashLoopBackOff if enemy.requires_env_config => {
                            "crashloop_env_done"
                        }
                        _ => "crashloop_done",
                    });
                }
                continue;
            }
            if enemy.is_running {
                enemy.pos.y = enemy.base_y;
                enemy.vel = Vec2::default();
                if self.level.id == "deployment-speedway"
                    && self.deploy.can_carry()
                    && p_rect.intersects(&enemy.rect())
                {
                    if hands_free && grab_pod_id.is_none() {
                        enemy.active = false;
                        grab_pod_id = Some(enemy.id);
                    } else if grab_pod_id.is_none() {
                        grab_blocked = true;
                    }
                }
                continue;
            }

            match enemy.kind {
                EnemyKind::OomKilled => {
                    let dx = (self.player.pos.x + self.player.size.x * 0.5)
                        - (enemy.pos.x + enemy.size.x * 0.5);
                    let dy = (self.player.pos.y - enemy.pos.y).abs();
                    enemy.aggro = dx.abs() < 270.0 && dy < 130.0;

                    if enemy.aggro {
                        let dir = if dx >= 0.0 { 1.0 } else { -1.0 };
                        enemy.vel.x = 225.0 * dir;
                        enemy.lunge_timer -= FIXED_DT;
                        if enemy.lunge_timer <= 0.0 && enemy.pos.y >= enemy.base_y - 1.0 {
                            enemy.lunge_timer = 0.85;
                            enemy.vel.y = -375.0;
                            spawn_particles(
                                &mut self.particles,
                                enemy.rect().center(),
                                "#EF4444",
                                10,
                                130.0,
                            );
                        }
                        enemy.shoot_timer -= FIXED_DT;
                        if enemy.shoot_timer <= 0.0 {
                            enemy.shoot_timer = if self.level.id == "pod-springs" {
                                0.85
                            } else {
                                1.25
                            };
                            let shot_spd = if self.level.id == "pod-springs" {
                                435.0
                            } else {
                                320.0
                            };
                            spawned_spikes.push(Enemy::basic(
                                950 + spawned_spikes.len(),
                                EnemyKind::TrafficSpike,
                                Vec2::new(enemy.pos.x + enemy.size.x * 0.5, enemy.pos.y + 10.0),
                                Vec2::new(shot_spd * dir, 0.0),
                                Vec2::new(14.0, 14.0),
                                0.0,
                                self.level.width,
                                0.0,
                                0.0,
                            ));
                        }
                    } else {
                        let speed = 125.0;
                        if enemy.vel.x.abs() < 10.0 {
                            enemy.vel.x = speed;
                        } else {
                            enemy.vel.x = enemy.vel.x.signum() * speed;
                        }
                        // Jump continuously even while patrolling with error!
                        enemy.lunge_timer -= FIXED_DT;
                        if enemy.lunge_timer <= 0.0 && enemy.pos.y >= enemy.base_y - 1.0 {
                            enemy.lunge_timer = 0.95;
                            enemy.vel.y = -270.0;
                        }
                    }

                    enemy.pos.x += enemy.vel.x * FIXED_DT;
                    if enemy.pos.x <= enemy.patrol_min_x {
                        enemy.pos.x = enemy.patrol_min_x;
                        enemy.vel.x = enemy.vel.x.abs();
                    } else if enemy.pos.x + enemy.size.x >= enemy.patrol_max_x {
                        enemy.pos.x = enemy.patrol_max_x - enemy.size.x;
                        enemy.vel.x = -enemy.vel.x.abs();
                    }

                    // Violent jump arc gravity
                    enemy.vel.y += 1250.0 * FIXED_DT;
                    enemy.pos.y += enemy.vel.y * FIXED_DT;
                    if enemy.pos.y >= enemy.base_y {
                        enemy.pos.y = enemy.base_y;
                        enemy.vel.y = 0.0;
                    }
                }
                EnemyKind::CrashLoopBackOff => {
                    enemy.phase += FIXED_DT * 4.2;
                    enemy.pos.y = enemy.base_y - enemy.phase.sin().abs() * 58.0;
                    let dx = (self.player.pos.x + self.player.size.x * 0.5)
                        - (enemy.pos.x + enemy.size.x * 0.5);
                    let dy = (self.player.pos.y - enemy.pos.y).abs();
                    if dx.abs() < 290.0 && dy < 150.0 {
                        let dir = if dx >= 0.0 { 1.0 } else { -1.0 };
                        enemy.shoot_timer -= FIXED_DT;
                        if enemy.shoot_timer <= 0.0 {
                            enemy.shoot_timer = if self.level.id == "pod-springs" {
                                1.2
                            } else {
                                1.55
                            };
                            let mut shot = Enemy::basic(
                                960 + spawned_spikes.len(),
                                EnemyKind::TrafficSpike,
                                Vec2::new(enemy.pos.x + enemy.size.x * 0.5, enemy.pos.y + 10.0),
                                Vec2::new(340.0 * dir, 0.0),
                                Vec2::new(14.0, 14.0),
                                0.0,
                                self.level.width,
                                0.0,
                                0.0,
                            );
                            shot.is_crashloop_shot = true;
                            spawned_spikes.push(shot);
                        }
                    }
                }
                EnemyKind::TrafficSpike => {
                    enemy.pos.x += enemy.vel.x * FIXED_DT;
                    enemy.pos.y += enemy.vel.y * FIXED_DT;
                    if enemy.pos.x < -60.0 || enemy.pos.x > self.level.width + 60.0 {
                        enemy.active = false;
                    }
                    if let Some(c_idx) = enemy.target_cluster {
                        if enemy.pos.y >= 390.0 {
                            enemy.active = false;
                            if let Some(boss) = &mut self.level.boss {
                                let i = c_idx as usize;
                                boss.cluster_health[i] = boss.cluster_health[i].saturating_sub(14);
                            }
                        }
                    }
                }
            }

            let e_rect = enemy.rect();
            if enemy.active && enemy.kind == EnemyKind::CrashLoopBackOff {
                let patch_zone = Rect::new(
                    e_rect.x - 14.0,
                    e_rect.y - 14.0,
                    e_rect.w + 28.0,
                    e_rect.h + 28.0,
                );
                if p_rect.intersects(&patch_zone) {
                    if !enemy.requires_env_config && self.player.has_latest_image {
                        enemy.applying_timer = 2.0;
                        enemy.pos.y = enemy.base_y;
                        enemy.vel = Vec2::default();
                        self.player.has_latest_image = false;
                        self.player.carried_source_id = None;
                        patched_crashloop = Some("crashloop_applying");
                        self.audio.play(Sfx::Switch);
                        spawn_particles(&mut self.particles, e_rect.center(), "#38BDF8", 12, 110.0);
                        continue;
                    }
                    if enemy.requires_env_config && self.player.has_env_config {
                        enemy.applying_timer = 2.0;
                        enemy.pos.y = enemy.base_y;
                        enemy.vel = Vec2::default();
                        self.player.has_env_config = false;
                        self.player.carried_source_id = None;
                        patched_crashloop = Some("crashloop_env_applying");
                        self.audio.play(Sfx::Switch);
                        spawn_particles(&mut self.particles, e_rect.center(), "#38BDF8", 12, 110.0);
                        continue;
                    }
                }
            }

            if enemy.active && p_rect.intersects(&e_rect) {
                if enemy.kind == EnemyKind::CrashLoopBackOff {
                    if drain_amount < 45 {
                        drain_amount = 45;
                        drain_reason = Some("CrashLoopBackOff drained -45 HP! Grab the fix first!");
                    }
                } else if enemy.is_crashloop_shot {
                    if drain_amount < 25 {
                        drain_amount = 25;
                        drain_reason = Some("CrashLoop shot hit! -25 HP!");
                    }
                } else if enemy.pod_name == "node-drain" {
                    if drain_amount < 25 {
                        drain_amount = 25;
                        drain_reason = Some("Node drain surge! -25 HP!");
                    }
                } else if enemy.kind == EnemyKind::OomKilled
                    || enemy.kind == EnemyKind::TrafficSpike
                {
                    if drain_amount < 25 {
                        drain_amount = 25;
                        drain_reason = Some("OOMKilled hit! -25 HP! Bump memory with [F]!");
                    }
                }
                if enemy.kind == EnemyKind::TrafficSpike {
                    enemy.active = false;
                }
            }
        }

        if !spawned_spikes.is_empty() {
            self.level.enemies.extend(spawned_spikes);
        }

        if let Some(id) = grab_pod_id {
            self.player.carrying_pod_id = Some(id);
            self.audio.play(Sfx::Collect);
            self.set_tooltip("Holding Pod. Walk it into an empty Deployment bay.", 2.8);
        } else if grab_blocked {
            self.set_tooltip("Hands full! Deliver what you are holding first.", 1.6);
        }

        if grab_pod_id.is_none() {
            if let Some(modal_kind) = patched_crashloop {
                let msg = match modal_kind {
                    "crashloop_applying" => "Applying app:latest to Pod (ContainerCreating)...",
                    "crashloop_env_applying" => {
                        "Injecting ConfigMap ENV: PORT=8080 (Restarting Pod)..."
                    }
                    "crashloop_env_done" => {
                        "ConfigMap ENV: PORT=8080 applied -> auth-worker Running! +250 PTS"
                    }
                    "oom_done" => {
                        "OOM Pod Running! Touch it to carry it into the Deployment. +250 PTS"
                    }
                    "crashloop_done" if self.level.id == "deployment-speedway" => {
                        "speedway-api Running! Touch the Pod to carry it. +250 PTS"
                    }
                    _ => "Image updated to :latest -> checkout-api Running! +250 PTS",
                };
                self.set_tooltip(msg, 2.6);
            }
        }

        if drain_amount > 0 {
            self.damage_player_drain(drain_amount, drain_reason);
        }
    }

    fn update_clones(&mut self) {
        if self.clones.is_empty() {
            return;
        }
        let enemies = &self.level.enemies;
        let hist = &self.player.history;
        let mut any_died = false;

        for clone in &mut self.clones {
            if !clone.alive {
                clone.drone_respawn_timer -= FIXED_DT;
                clone.drone_drop_y += 220.0 * FIXED_DT;
                if clone.drone_respawn_timer <= 0.0 {
                    clone.alive = true;
                    clone.pos = self.player.pos;
                    clone.facing = self.player.facing;
                    spawn_particles(&mut self.particles, clone.pos, "#38BDF8", 8, 90.0);
                }
                continue;
            }

            if hist.len() > clone.delay_frames {
                let idx = hist.len() - 1 - clone.delay_frames;
                clone.pos = hist[idx].0;
                clone.facing = hist[idx].1;
            }

            let c_rect = Rect::new(clone.pos.x, clone.pos.y, 28.0, 30.0);
            for enemy in enemies {
                if enemy.active
                    && !enemy.is_running
                    && !enemy.is_pending
                    && c_rect.intersects(&enemy.rect())
                {
                    clone.alive = false;
                    clone.drone_respawn_timer = 0.9;
                    clone.drone_drop_y = (clone.pos.y - 180.0).max(10.0);
                    any_died = true;
                    break;
                }
            }
        }

        if any_died {
            self.audio.play(Sfx::PodBreak);
            self.set_tooltip("Replica lost! Control Plane self-healing clone...", 2.2);
        }

        // Check 3-plate pressure puzzle (1.0s hold grace so trailing clones lock cleanly)
        let mut pressed_count = 0usize;
        let p_rect = self.player.rect();
        for item in &mut self.level.interactables {
            if let InteractableKind::PressurePlate(_) = item.kind {
                let mut on_plate = p_rect.intersects(&item.rect);
                if !on_plate {
                    for c in &self.clones {
                        if c.alive && Rect::new(c.pos.x, c.pos.y, 28.0, 30.0).intersects(&item.rect)
                        {
                            on_plate = true;
                            break;
                        }
                    }
                }
                if on_plate {
                    item.timer = 1.0;
                } else {
                    item.timer = (item.timer - FIXED_DT).max(0.0);
                }
                item.triggered = item.timer > 0.0;
                if item.triggered {
                    pressed_count += 1;
                }
            }
        }

        let mut unlocked_gate = false;
        if pressed_count >= 3 {
            for item in &mut self.level.interactables {
                if matches!(item.kind, InteractableKind::ReplicaGate) && item.active {
                    item.active = false;
                    self.audio.play(Sfx::Switch);
                    unlocked_gate = true;
                }
            }
        }
        if unlocked_gate {
            self.set_tooltip("3/3 Replicas synced! Gate unlocked!", 2.5);
        }
    }

    fn update_boss(&mut self) {
        let Some(boss) = &mut self.level.boss else {
            return;
        };
        if !boss.active || boss.defeated {
            return;
        }
        if boss.beam_timer > 0.0 {
            boss.beam_timer = (boss.beam_timer - FIXED_DT).max(0.0);
        }

        // Gentle passive cluster recovery + check overload
        for hp in &mut boss.cluster_health {
            if *hp == 0 {
                *hp = 35;
            }
        }

        let surge_interval = if boss.hp <= 2 { 1.15 } else { 1.75 };
        boss.attack_timer -= FIXED_DT;
        if boss.attack_timer <= 0.0 {
            boss.attack_timer = surge_interval;
            boss.target_cluster = ((self.time * 13.0) as u8) % 3;
            let target_x = match boss.target_cluster {
                0 => 120.0,
                1 => 480.0,
                _ => 840.0,
            };
            boss.pos.x = target_x;

            // Spawn 3 Traffic Spike projectiles raining down on target cluster
            for offset in [-44.0, 0.0, 44.0] {
                let mut spike = Enemy::basic(
                    900 + self.level.enemies.len(),
                    EnemyKind::TrafficSpike,
                    Vec2::new(target_x + offset, boss.pos.y + 20.0),
                    Vec2::new(offset * 0.35, 220.0),
                    Vec2::new(14.0, 14.0),
                    0.0,
                    960.0,
                    0.0,
                    0.0,
                );
                spike.target_cluster = Some(boss.target_cluster);
                self.level.enemies.push(spike);
            }
        }
    }

    fn restore_pod_suit(&mut self) {
        self.player.in_pod = false;
        self.player.pod_timer = 0.0;
        if let Some(ps_id) = self.player.active_pod_station_id.take() {
            for item in &mut self.level.interactables {
                if item.id == ps_id {
                    item.active = true;
                }
            }
        }
    }

    fn pending_stage_task_msg(&self) -> Option<&'static str> {
        let missing_oom = self
            .level
            .enemies
            .iter()
            .any(|e| e.supports_oom_tune && !(e.is_running || e.flew_away));
        if missing_oom {
            return Some("Resolve all OOMKilled Pods (+32Mi [F]) before progressing!");
        }
        let missing_crash = self
            .level
            .enemies
            .iter()
            .any(|e| e.kind == EnemyKind::CrashLoopBackOff && !(e.is_running || e.flew_away));
        if missing_crash {
            return Some("Resolve all CrashLoop Pods (app:latest / ENV:8080) first!");
        }
        match self.level.id.as_str() {
            "deployment-speedway" => {
                if self.deploy.phase != DeployPhase::Healed {
                    return Some(
                        "Carry 3 Running Pods into the Deployment, then let it self-heal!",
                    );
                }
                if !self.level.rolling_done && self.level.rolling_wave_x.is_none() {
                    return Some("Sprint the Rolling Update so the Pods flip v1 -> v2!");
                }
            }
            "ingress-highway" => {
                if !self.level.service_bridge_active {
                    return Some("Activate the ClusterIP Service Totem [E] first!");
                }
            }
            "persistent-caverns" => {
                if !(self.level.pv_keys_stored[0] && self.level.pv_keys_stored[1]) {
                    return Some("Store both Data Keys in PV Chests [E] first!");
                }
            }
            _ => {}
        }
        None
    }

    fn handle_interactables(&mut self) {
        let p_rect = self.player.rect();
        let interact = self.input.interact_just_pressed();

        let mut new_clones = false;
        let mut start_rolling = false;
        let mut activate_bridge = false;
        let mut open_kubelet_gate = false;
        let mut open_laser_wall = false;
        let mut open_etcd_vault = false;
        let mut boss_hit_from_x: Option<f64> = None;
        let mut pending_tooltip: Option<(String, f64)> = None;
        let mut swap_old_pod_id: Option<usize> = None;
        let mut return_pod_suit = false;

        let task_blocker = self.pending_stage_task_msg();
        let all_oom_helped = self
            .level
            .enemies
            .iter()
            .filter(|e| e.supports_oom_tune)
            .all(|e| e.is_running || e.flew_away);
        let all_crash_helped = self
            .level
            .enemies
            .iter()
            .filter(|e| e.kind == EnemyKind::CrashLoopBackOff)
            .all(|e| e.is_running || e.flew_away);

        for item in &mut self.level.interactables {
            if !item.active {
                continue;
            }
            let near = p_rect.intersects(&Rect::new(
                item.rect.x - 10.0,
                item.rect.y - 10.0,
                item.rect.w + 20.0,
                item.rect.h + 20.0,
            ));
            let touching = p_rect.intersects(&item.rect);

            match &item.kind {
                InteractableKind::PodStation => {
                    if !self.player.in_pod && (touching || (near && interact)) {
                        self.player.pod_spawn = Vec2::new(item.rect.x + 6.0, item.rect.y);
                        self.player.checkpoint = self.player.pod_spawn;
                        if let Some(prev) = self.player.active_pod_station_id.replace(item.id) {
                            swap_old_pod_id = Some(prev);
                        }
                        item.active = false;
                        self.player.in_pod = true;
                        self.player.pod_timer = 6.0;
                        self.audio.play(Sfx::PodEnter);
                        spawn_particles(&mut self.particles, self.player.pos, "#30BA78", 10, 110.0);
                        pending_tooltip = Some((
                            "Gecko Suit equipped (6.0s TTL)! Cross Toxic Fog!".into(),
                            2.6,
                        ));
                    }
                }
                InteractableKind::ContainerBattery => {
                    if touching {
                        item.active = false;
                        self.player.has_battery = true;
                        self.audio.play(Sfx::Collect);
                        spawn_particles(
                            &mut self.particles,
                            item.rect.center(),
                            "#F59E0B",
                            12,
                            120.0,
                        );
                        self.pending_yaml_modal = Some("secret_key".to_string());
                        pending_tooltip =
                            Some(("Secret Key acquired! Deliver to Metal Door.".into(), 2.8));
                    }
                }
                InteractableKind::KubeletGate => {
                    if near && self.player.has_battery && all_oom_helped && all_crash_helped {
                        open_kubelet_gate = true;
                    } else if near && !all_crash_helped {
                        pending_tooltip = Some((
                            "Resolve both CrashLoop Pods (app:latest & ENV:8080) first!".into(),
                            2.5,
                        ));
                    } else if near && !all_oom_helped {
                        pending_tooltip = Some((
                            "Help both OOMKilled Pods reach 512Mi [F/Shift] before this door!"
                                .into(),
                            2.5,
                        ));
                    } else if near && !self.player.has_battery {
                        pending_tooltip =
                            Some(("Needs Secret Key from inside the Pod zone!".into(), 2.2));
                    }
                }
                InteractableKind::OomBriefingTrigger => {
                    if touching && !item.triggered {
                        item.triggered = true;
                        self.pending_yaml_modal = Some("oom".to_string());
                    }
                }
                InteractableKind::CrashLoopBriefingTrigger { modal_kind } => {
                    if touching && !item.triggered {
                        item.triggered = true;
                        self.pending_yaml_modal = Some(modal_kind.clone());
                    }
                }
                InteractableKind::LatestImageOrb {
                    min_x,
                    max_x,
                    speed,
                    base_y,
                } => {
                    item.timer += FIXED_DT;
                    let span = (max_x - min_x).max(1.0);
                    let freq = speed / span;
                    let t = item.timer * freq + item.id as f64 * 0.7;
                    let nx = 0.5 + 0.34 * (t * 2.1).sin() + 0.16 * (t * 3.7 + 0.9).cos();
                    let ny = 0.65 * (t * 3.1).sin() + 0.35 * (t * 5.3 + 1.4).cos();
                    item.rect.x = min_x + nx.clamp(0.0, 1.0) * span;
                    item.rect.y = base_y + ny * 26.0;
                    if p_rect.intersects(&item.rect) {
                        if self.player.has_latest_image || self.player.has_env_config {
                            pending_tooltip = Some((
                                "Hands full! Deliver your held update to a CrashLoop Pod first."
                                    .into(),
                                2.0,
                            ));
                        } else {
                            item.active = false;
                            self.player.has_latest_image = true;
                            self.player.carried_source_id = Some(item.id);
                            self.audio.play(Sfx::Collect);
                            spawn_particles(
                                &mut self.particles,
                                item.rect.center(),
                                "#38BDF8",
                                12,
                                120.0,
                            );
                            pending_tooltip = Some((
                                "Holding [app:latest]! Enter a Pod & touch the CrashLoop Pod to update it!"
                                    .into(),
                                3.4,
                            ));
                        }
                    }
                }
                InteractableKind::EnvConfigChip {
                    min_x,
                    max_x,
                    speed,
                    base_y,
                } => {
                    item.timer += FIXED_DT;
                    let span = (max_x - min_x).max(1.0);
                    let freq = speed / span;
                    let t = item.timer * freq + item.id as f64 * 1.1;
                    let nx = 0.5 + 0.35 * (t * 2.3 + 0.4).cos() + 0.15 * (t * 4.1).sin();
                    let ny = 0.6 * (t * 3.4 + 0.7).sin() + 0.4 * (t * 4.9).cos();
                    item.rect.x = min_x + nx.clamp(0.0, 1.0) * span;
                    item.rect.y = base_y + ny * 22.0;
                    if touching {
                        if self.player.has_latest_image || self.player.has_env_config {
                            pending_tooltip = Some((
                                "Hands full! Deliver your held update to a CrashLoop Pod first."
                                    .into(),
                                2.0,
                            ));
                        } else {
                            item.active = false;
                            self.player.has_env_config = true;
                            self.player.carried_source_id = Some(item.id);
                            self.audio.play(Sfx::Collect);
                            spawn_particles(
                                &mut self.particles,
                                item.rect.center(),
                                "#30BA78",
                                12,
                                120.0,
                            );
                            pending_tooltip = Some((
                                "Holding [ENV: PORT=8080]! Touch the CrashLoop Pod to inject config!"
                                    .into(),
                                3.4,
                            ));
                        }
                    }
                }
                InteractableKind::ReplicaSetPad => {
                    if touching && !item.triggered {
                        item.triggered = true;
                        new_clones = true;
                    }
                }
                InteractableKind::DeployBay(idx) => {
                    let slot = *idx as usize;
                    if item.timer > 0.0 {
                        item.timer = (item.timer - FIXED_DT).max(0.0);
                    }
                    if touching && self.deploy.can_carry() && slot < 3 && !self.deploy.filled[slot]
                    {
                        if self.player.carrying_pod_id.is_some() {
                            self.player.carrying_pod_id = None;
                            let placed = self.deploy.try_slot(slot);
                            item.triggered = self.deploy.filled[slot];
                            self.score = self.score.saturating_add(100);
                            self.audio.play(Sfx::Collect);
                            spawn_particles(
                                &mut self.particles,
                                item.rect.center(),
                                "#30BA78",
                                14,
                                120.0,
                            );
                            pending_tooltip = Some(match placed {
                                SlotResult::Sealed => (
                                    "Deployment 3/3. ReplicaSet is watching — the middle bay will drop!"
                                        .into(),
                                    2.8,
                                ),
                                _ => {
                                    let n = self.deploy.count();
                                    (format!("Pod scheduled. Deployment {n}/3."), 2.2)
                                }
                            });
                        } else if item.timer <= 0.0 {
                            item.timer = 1.6;
                            pending_tooltip =
                                Some(("Empty bay. Carry a Running Pod into it.".into(), 1.6));
                        }
                    }
                }
                InteractableKind::DeployKey => {
                    if touching && item.active {
                        item.active = false;
                        self.player.has_deploy_key = true;
                        self.audio.play(Sfx::Collect);
                        spawn_particles(
                            &mut self.particles,
                            item.rect.center(),
                            "#FBBF24",
                            14,
                            120.0,
                        );
                        pending_tooltip =
                            Some(("Deploy key. Carry it to the gate and press E.".into(), 2.6));
                    }
                }
                InteractableKind::ReplicaGate => {
                    if item.triggered {
                        item.timer = (item.timer + FIXED_DT).min(DEPLOY_DOOR_SECS);
                    } else {
                        let door_top = item.rect.y + item.rect.h - DEPLOY_DOOR_H;
                        let at_door = p_rect.x + p_rect.w > item.rect.x - 36.0
                            && p_rect.x < item.rect.x + item.rect.w + 12.0
                            && p_rect.y + p_rect.h > door_top + 40.0;
                        if at_door && self.player.has_deploy_key && interact {
                            item.triggered = true;
                            item.timer = 0.0;
                            self.player.has_deploy_key = false;
                            self.audio.play(Sfx::Switch);
                            let door = Rect::new(item.rect.x, door_top, item.rect.w, DEPLOY_DOOR_H);
                            spawn_particles(
                                &mut self.particles,
                                door.center(),
                                "#FBBF24",
                                16,
                                110.0,
                            );
                            pending_tooltip =
                                Some(("Key turned. The deploy gate is opening.".into(), 2.2));
                        } else if at_door && self.player.has_deploy_key {
                            pending_tooltip =
                                Some(("Press E to open the gate with the key.".into(), 1.4));
                        } else if at_door && interact {
                            pending_tooltip = Some(("The deploy gate is locked.".into(), 1.6));
                        }
                    }
                }
                InteractableKind::Rocket => {
                    if touching && !self.player.has_rocket {
                        item.active = false;
                        self.player.has_rocket = true;
                        self.player.gas = 1.0;
                        self.player.rocket_flight = false;
                        self.audio.play(Sfx::Collect);
                        spawn_particles(
                            &mut self.particles,
                            item.rect.center(),
                            "#38BDF8",
                            14,
                            110.0,
                        );
                        pending_tooltip = Some((
                            "Rocket equipped! Hold Jump to fly. When GAS runs out you fall — the bar refills when you let go.".into(),
                            3.2,
                        ));
                    }
                }
                InteractableKind::RollingUpdateTrigger => {
                    if touching && !item.triggered && self.deploy.phase == DeployPhase::Healed {
                        item.triggered = true;
                        start_rolling = true;
                    } else if touching && !item.triggered && item.timer <= 0.0 {
                        item.timer = 1.6;
                        pending_tooltip = Some((
                            "The Deployment must self-heal back to 3/3 before the rollout.".into(),
                            2.2,
                        ));
                    } else if item.timer > 0.0 {
                        item.timer = (item.timer - FIXED_DT).max(0.0);
                    }
                }
                InteractableKind::ServiceTotem => {
                    if near && !item.triggered && (interact || touching) {
                        item.triggered = true;
                        activate_bridge = true;
                    }
                }
                InteractableKind::RouteBadge(route) => {
                    if touching {
                        item.active = false;
                        self.player.route_badge = Some(route.clone());
                        self.audio.play(Sfx::Collect);
                        pending_tooltip = Some((format!("Route Badge {route} equipped!"), 2.4));
                    }
                }
                InteractableKind::IngressGate { route } => {
                    if near {
                        if self.player.route_badge.as_deref() == Some(route.as_str()) {
                            item.active = false;
                            self.audio.play(Sfx::Switch);
                            pending_tooltip =
                                Some((format!("Ingress routed {route} -> 200 OK!"), 2.4));
                        } else {
                            pending_tooltip =
                                Some((format!("404 Route Mismatch! Need {route} Badge."), 2.0));
                            if self.player.pos.x < item.rect.x {
                                self.player.pos.x = item.rect.x - self.player.size.x - 2.0;
                            }
                        }
                    }
                }
                InteractableKind::FiberRailStart { end_x } => {
                    if touching && !self.player.on_rail {
                        self.player.on_rail = true;
                        self.player.rail_end_x = *end_x;
                        self.player.pos.y = item.rect.y - 12.0;
                        self.audio.play(Sfx::Spring);
                        pending_tooltip = Some(("Zooming along Fiber-Optic Rail!".into(), 2.0));
                    }
                }
                InteractableKind::DataKey(idx) => {
                    if touching && self.player.carrying_key.is_none() {
                        item.active = false;
                        self.player.carrying_key = Some(*idx);
                        self.audio.play(Sfx::Collect);
                        pending_tooltip = Some((
                            "Key carried in memory (ephemeral)! Store in a PV Chest [E].".into(),
                            3.0,
                        ));
                    }
                }
                InteractableKind::PvChest(idx) => {
                    if near && !item.triggered && (interact || touching) {
                        if self.player.carrying_key == Some(*idx) {
                            item.triggered = true;
                            self.player.carrying_key = None;
                            self.level.pv_keys_stored[*idx as usize] = true;
                            self.audio.play(Sfx::PodEnter);
                            spawn_particles(
                                &mut self.particles,
                                item.rect.center(),
                                "#30BA78",
                                12,
                                120.0,
                            );
                            pending_tooltip = Some((
                                format!("PV #{}: Key persisted safely outside Pod!", idx + 1),
                                2.8,
                            ));
                            if self.level.pv_keys_stored[0]
                                && self.level.pv_keys_stored[1]
                                && all_crash_helped
                                && all_oom_helped
                            {
                                open_etcd_vault = true;
                            } else if self.level.pv_keys_stored[0] && self.level.pv_keys_stored[1] {
                                pending_tooltip = Some((
                                    "Keys bound! Also resolve all CrashLoop/OOM Pods to open etcd Vault!"
                                        .into(),
                                    2.8,
                                ));
                            }
                        }
                    }
                }
                InteractableKind::SecretKeycard => {
                    if touching {
                        item.active = false;
                        self.player.has_secret = true;
                        self.audio.play(Sfx::Collect);
                        self.pending_yaml_modal = Some("secret_key".to_string());
                        pending_tooltip = Some(("Encrypted Secret Keycard collected!".into(), 2.5));
                    }
                }
                InteractableKind::LaserWall => {
                    if near && self.player.has_secret {
                        open_laser_wall = true;
                    } else if near && !self.player.has_secret {
                        pending_tooltip = Some((
                            "Locked by Secret Gate! Find the purple Secret Keycard.".into(),
                            2.2,
                        ));
                        if self.player.pos.x < item.rect.x {
                            self.player.pos.x = item.rect.x - self.player.size.x - 2.0;
                        }
                    }
                }
                InteractableKind::AutoScaleButton { cluster_idx } => {
                    if near && (interact || (touching && self.player.vel.y > 40.0)) {
                        if let Some(boss) = &self.level.boss {
                            if boss.active && !boss.defeated && boss.target_cluster == *cluster_idx
                            {
                                item.triggered = true;
                                boss_hit_from_x = Some(item.rect.center().x);
                            }
                        }
                    } else if !near {
                        item.triggered = false;
                    }
                }
                InteractableKind::LevelPortal { level_id, .. } => {
                    if near && interact {
                        let worlds_done = [
                            "pod-springs",
                            "deployment-speedway",
                            "ingress-highway",
                            "persistent-caverns",
                        ]
                        .iter()
                        .filter(|w| self.completed_worlds.contains(**w))
                        .count();

                        if level_id == "rancher-frontier" && worlds_done < 4 {
                            self.audio.play(Sfx::Hurt);
                            pending_tooltip = Some((
                                format!("Restore all 4 Cluster Worlds first ({worlds_done}/4)!"),
                                2.6,
                            ));
                        } else {
                            self.audio.play(Sfx::PodEnter);
                            self.pending_enter_level = Some(level_id.clone());
                        }
                    }
                }
                InteractableKind::MuseumTerminal => {
                    if near && interact {
                        self.audio.play(Sfx::Switch);
                        self.pending_open_museum = true;
                    }
                }
                InteractableKind::Checkpoint => {
                    if touching && !item.triggered {
                        item.triggered = true;
                        self.player.checkpoint = Vec2::new(item.rect.x, item.rect.y - 6.0);
                        self.audio.play(Sfx::Switch);
                        pending_tooltip = Some(("Checkpoint saved!".into(), 1.8));
                    }
                }
                InteractableKind::Npc { name, line, .. } => {
                    if near && interact {
                        self.audio.play(Sfx::Switch);
                        self.pending_dialogue = Some(DialogueData {
                            speaker: name.clone(),
                            text: line.clone(),
                            kind: "npc".to_string(),
                        });
                    }
                }
                InteractableKind::Artifact { id, name } => {
                    if touching {
                        item.active = false;
                        self.score = self.score.saturating_add(500);
                        self.audio.play(Sfx::Win);
                        spawn_particles(
                            &mut self.particles,
                            item.rect.center(),
                            "#FBBF24",
                            16,
                            150.0,
                        );
                        self.pending_artifact = Some(id.clone());
                        pending_tooltip = Some((format!("Artifact Found: {name}! +500 PTS"), 3.2));
                    }
                }
                InteractableKind::HiddenBonus { id, name } => {
                    if touching {
                        item.active = false;
                        self.score = self.score.saturating_add(500);
                        self.audio.play(Sfx::Win);
                        spawn_particles(
                            &mut self.particles,
                            item.rect.center(),
                            "#FDE047",
                            24,
                            175.0,
                        );
                        self.pending_artifact = Some(id.clone());
                        self.pending_secret_modal = Some(id.clone());
                        pending_tooltip =
                            Some((format!("INVISIBLE SECRET FOUND! {name} (+500 PTS)!"), 3.8));
                    }
                }
                InteractableKind::KubeCoin => {
                    if touching {
                        item.active = false;
                        self.coins = self.coins.saturating_add(1);
                        self.score = self.score.saturating_add(50);
                        self.audio.play(Sfx::Collect);
                        spawn_particles(
                            &mut self.particles,
                            item.rect.center(),
                            "#FBBF24",
                            10,
                            100.0,
                        );
                    }
                }
                InteractableKind::GoalCore { title, takeaway } => {
                    if touching {
                        if let Some(msg) = task_blocker {
                            pending_tooltip = Some((msg.to_string(), 2.8));
                        } else {
                            item.active = false;
                            return_pod_suit = true;
                            self.score = self.score.saturating_add(1000);
                            self.audio.play(Sfx::Win);
                            spawn_particles(
                                &mut self.particles,
                                item.rect.center(),
                                "#30BA78",
                                24,
                                180.0,
                            );
                            self.level_completed = true;
                            self.pending_dialogue = Some(DialogueData {
                                speaker: title.clone(),
                                text: takeaway.clone(),
                                kind: "takeaway".to_string(),
                            });
                        }
                    }
                }
                _ => {}
            }
        }

        if let Some(old_id) = swap_old_pod_id {
            for item in &mut self.level.interactables {
                if item.id == old_id {
                    item.active = true;
                }
            }
        }
        if return_pod_suit {
            self.restore_pod_suit();
        }

        if let Some((msg, dur)) = pending_tooltip {
            self.set_tooltip(&msg, dur);
        }

        if open_kubelet_gate {
            for item in &mut self.level.interactables {
                if matches!(item.kind, InteractableKind::KubeletGate) {
                    item.active = false;
                }
            }
            self.player.has_battery = false;
            self.audio.play(Sfx::Switch);
            self.set_tooltip("Kubelet Gate powered open!", 2.4);
        }

        if open_laser_wall {
            for item in &mut self.level.interactables {
                if matches!(item.kind, InteractableKind::LaserWall) {
                    item.active = false;
                }
            }
            self.audio.play(Sfx::Switch);
            self.set_tooltip("Secret accepted! Laser barrier disabled.", 2.4);
        }

        if open_etcd_vault
            || (self.level.pv_keys_stored[0]
                && self.level.pv_keys_stored[1]
                && all_crash_helped
                && all_oom_helped)
        {
            let mut unlocked_vault = false;
            for item in &mut self.level.interactables {
                if matches!(item.kind, InteractableKind::EtcdVaultGate) && item.active {
                    item.active = false;
                    self.audio.play(Sfx::Win);
                    unlocked_vault = true;
                }
            }
            if unlocked_vault {
                self.set_tooltip(
                    "Both Persistent Keys bound & Pods healthy! etcd Vault unlocked!",
                    3.0,
                );
            }
        }

        if new_clones {
            self.clones = vec![
                CloneBot {
                    delay_frames: 16,
                    pos: self.player.pos,
                    facing: self.player.facing,
                    alive: true,
                    drone_respawn_timer: 0.0,
                    drone_drop_y: 0.0,
                },
                CloneBot {
                    delay_frames: 32,
                    pos: self.player.pos,
                    facing: self.player.facing,
                    alive: true,
                    drone_respawn_timer: 0.0,
                    drone_drop_y: 0.0,
                },
            ];
            self.audio.play(Sfx::PodEnter);
            self.set_tooltip("ReplicaSet active (3/3)! Clones mirror your path.", 3.0);
        }

        if start_rolling {
            let bay_origin = self.level.interactables.iter().find_map(|item| {
                if matches!(item.kind, InteractableKind::DeployBay(0)) {
                    Some(item.rect.x - 36.0)
                } else {
                    None
                }
            });
            self.level.rolling_wave_x = Some(bay_origin.unwrap_or(self.player.pos.x - 160.0));
            self.audio.play(Sfx::Switch);
            self.set_tooltip("Rolling Update initiated: v1 -> v2!", 2.6);
        }

        if activate_bridge {
            self.level.service_bridge_active = true;
            self.audio.play(Sfx::PodEnter);
            self.set_tooltip(
                "ClusterIP Service active! Stable bridge locked to Pods.",
                3.0,
            );
        }

        if let Some(bx) = boss_hit_from_x {
            let mut defeated_now = false;
            if let Some(boss) = &mut self.level.boss {
                boss.hp = boss.hp.saturating_sub(1);
                boss.beam_timer = 0.35;
                boss.beam_from_x = bx;
                boss.target_cluster = (boss.target_cluster + 1) % 3;
                let idx = boss.target_cluster as usize;
                boss.cluster_health[idx] = (boss.cluster_health[idx] + 25).min(100);
                if boss.hp == 0 {
                    boss.defeated = true;
                    defeated_now = true;
                }
            }
            self.score = self.score.saturating_add(300);
            self.audio.play(Sfx::LaserBeam);
            self.camera.trigger_shake(6.0, 0.25);
            if defeated_now {
                self.level.enemies.clear();
                self.audio.play(Sfx::Win);
                self.is_victory = true;
                self.level_completed = true;
                self.pending_dialogue = Some(DialogueData {
                    speaker: "Rancher Multi-Cluster Victory!".to_string(),
                    text: "All 3 clusters auto-scaled cleanly and neutralized The Traffic Spike!"
                        .to_string(),
                    kind: "takeaway".to_string(),
                });
            } else {
                self.set_tooltip(
                    "Auto-Scale Counter-Beam HIT! Jump to the next cluster!",
                    2.2,
                );
            }
        }
    }

    fn update_deployment(&mut self) {
        if self.level.id != "deployment-speedway" {
            return;
        }
        let player_near = self.player.pos.x > 1680.0;
        let was_waiting = self.deploy.wait_near;
        let ev = self.deploy.tick_near(FIXED_DT, player_near);
        if was_waiting && player_near {
            self.set_tooltip("Self-heal starting again. Stay off the middle bay!", 2.4);
        }
        if ev.just_draining {
            self.audio.play(Sfx::PodBreak);
            self.camera.trigger_shake(7.0, 0.28);
            self.set_tooltip(
                "Pod deleted. current 2/3. The controller replaces it — stay off the middle bay!",
                2.6,
            );
        }
        if ev.spawn_bolt {
            let (mut bolt_x, bolt_y) = self
                .level
                .tiles
                .iter()
                .find_map(|tile| {
                    if tile.kind == TileKind::OneWay && tile.rect.y < 220.0 {
                        Some((tile.rect.x - 240.0, tile.rect.y - 22.0))
                    } else {
                        None
                    }
                })
                .unwrap_or((1440.0, 106.0));
            let bolt_rect = Rect::new(bolt_x, bolt_y, 22.0, 12.0);
            if self.player.rect().intersects(&bolt_rect) {
                bolt_x = self.player.pos.x - 280.0;
            }
            let mut bolt = Enemy::basic(
                980,
                EnemyKind::TrafficSpike,
                Vec2::new(bolt_x, bolt_y),
                Vec2::new(340.0, 0.0),
                Vec2::new(22.0, 12.0),
                0.0,
                self.level.width,
                0.0,
                0.0,
            );
            bolt.pod_name = "node-drain".to_string();
            self.level.enemies.push(bolt);
        }
        if ev.just_healed {
            let mut burst = Vec2::new(1880.0, 80.0);
            for item in &mut self.level.interactables {
                if matches!(item.kind, InteractableKind::DeployBay(1)) {
                    burst = item.rect.center();
                }
                if matches!(item.kind, InteractableKind::DeployKey) {
                    item.active = true;
                }
            }
            self.audio.play(Sfx::Win);
            self.camera.trigger_shake(4.0, 0.16);
            spawn_particles(&mut self.particles, burst, "#30BA78", 18, 140.0);
            self.set_tooltip("ReplicaSet replaced the Pod. 3/3.", 3.0);
        }

        let hazard = if self.deploy.bay_is_hazard(1) {
            self.level
                .interactables
                .iter()
                .find_map(|item| match item.kind {
                    InteractableKind::DeployBay(1) => Some(item.rect),
                    _ => None,
                })
        } else {
            None
        };
        if let Some(bay) = hazard {
            if self.player.rect().intersects(&bay) {
                self.damage_player_drain(
                    25,
                    Some("Terminating Pod! The bay is down — get off it!"),
                );
            }
        }

        let filled = self.deploy.filled;
        for item in &mut self.level.interactables {
            if let InteractableKind::DeployBay(idx) = item.kind {
                let slot = idx as usize;
                if slot < 3 {
                    item.triggered = filled[slot];
                }
            }
        }
    }

    fn check_hazards(&mut self) {
        if self.player.pos.y > self.level.height + 60.0 {
            self.respawn_after_death();
            return;
        }
        let p_rect = self.player.rect();
        for tile in &self.level.tiles {
            if !p_rect.intersects(&tile.rect) {
                continue;
            }
            match tile.kind {
                TileKind::Hazard => {
                    self.respawn_after_death();
                    return;
                }
                TileKind::ToxicGas => {
                    if !self.player.in_pod {
                        self.set_tooltip("Toxic Dependency Gas! Enter a Pod Wrapper first!", 2.4);
                        self.damage_player(true);
                        return;
                    }
                }
                _ => {}
            }
        }
    }

    fn damage_player_drain(&mut self, amount: u8, reason: Option<&str>) {
        if self.player.invuln_timer > 0.0 {
            return;
        }
        self.audio.play(Sfx::Hurt);
        self.camera.trigger_shake(10.0, 0.28);
        spawn_particles(&mut self.particles, self.player.pos, "#F59E0B", 14, 145.0);
        self.player.invuln_timer = 1.05;
        self.player.health = self.player.health.saturating_sub(amount);
        if let Some(msg) = reason {
            self.set_tooltip(msg, 2.4);
        } else {
            self.set_tooltip(
                &format!(
                    "CrashLoopBackOff drained -{} HP! Grab the fix before touching!",
                    amount
                ),
                2.4,
            );
        }

        if self.player.health == 0 {
            self.respawn_after_death();
        } else {
            self.player.vel.y = -320.0;
            self.player.vel.x = -self.player.facing * 230.0;
        }
    }

    fn reset_carried_items(&mut self) {
        if let Some(k_idx) = self.player.carrying_key.take() {
            for item in &mut self.level.interactables {
                if let InteractableKind::DataKey(idx) = item.kind {
                    if idx == k_idx {
                        item.active = true;
                    }
                }
            }
            self.set_tooltip(
                "Ephemeral Data Key lost on death! Deposit keys in PV Chests.",
                2.8,
            );
        }

        if let Some(src_id) = self.player.carried_source_id.take() {
            for item in &mut self.level.interactables {
                if item.id == src_id {
                    item.active = true;
                }
            }
            self.player.has_latest_image = false;
            self.player.has_env_config = false;
        }

        if let Some(pod_id) = self.player.carrying_pod_id.take() {
            for enemy in &mut self.level.enemies {
                if enemy.id == pod_id {
                    enemy.active = true;
                    enemy.is_running = true;
                    enemy.pos.y = enemy.base_y;
                    enemy.vel = Vec2::default();
                }
            }
        }

        if self.player.has_battery {
            self.player.has_battery = false;
            let gate_still_locked = self
                .level
                .interactables
                .iter()
                .any(|i| matches!(i.kind, InteractableKind::KubeletGate) && i.active);
            if gate_still_locked {
                for item in &mut self.level.interactables {
                    if matches!(item.kind, InteractableKind::ContainerBattery) {
                        item.active = true;
                    }
                }
            }
        }

        if let Some(route) = self.player.route_badge.take() {
            let gate_locked = self.level.interactables.iter().any(|i| {
                matches!(&i.kind, InteractableKind::IngressGate { route: r } if r == &route && i.active)
            });
            if gate_locked {
                for item in &mut self.level.interactables {
                    if matches!(&item.kind, InteractableKind::RouteBadge(r) if r == &route) {
                        item.active = true;
                    }
                }
            }
        }

        if self.player.has_secret {
            self.player.has_secret = false;
            let wall_locked = self
                .level
                .interactables
                .iter()
                .any(|i| matches!(i.kind, InteractableKind::LaserWall) && i.active);
            if wall_locked {
                for item in &mut self.level.interactables {
                    if matches!(item.kind, InteractableKind::SecretKeycard) {
                        item.active = true;
                    }
                }
            }
        }
    }

    fn damage_player(&mut self, respawn_on_hit: bool) {
        if self.player.invuln_timer > 0.0 {
            return;
        }
        self.camera.trigger_shake(6.5, 0.22);

        if self.player.in_pod {
            self.restore_pod_suit();
            self.reset_carried_items();
            self.audio.play(Sfx::PodBreak);
            spawn_particles(&mut self.particles, self.player.pos, "#EF4444", 16, 150.0);
            self.set_tooltip(
                "Pod shattered! Lost carried items—Suit returned to Pod Wrapper.",
                2.6,
            );
            self.player.pos = self.player.pod_spawn;
            self.player.vel = Vec2::default();
            self.player.invuln_timer = 1.0;
            return;
        }

        self.audio.play(Sfx::Hurt);
        spawn_particles(&mut self.particles, self.player.pos, "#EF4444", 12, 135.0);
        self.player.invuln_timer = 1.05;
        self.player.health = self.player.health.saturating_sub(25);

        if respawn_on_hit || self.player.health == 0 {
            if self.player.health == 0 {
                self.set_tooltip("Geeko ran out of HP! Respawning at checkpoint.", 2.6);
            }
            self.respawn_after_death();
        } else {
            self.camera.trigger_shake(9.5, 0.28);
            self.player.vel.y = -345.0;
            self.player.vel.x = -self.player.facing * 240.0;
        }
    }

    fn respawn_after_death(&mut self) {
        self.audio.play(Sfx::Hurt);
        self.camera.trigger_shake(6.0, 0.22);
        self.player.lives = self.player.lives.saturating_sub(1);
        if self.player.lives == 0 {
            self.restart_level();
            self.set_tooltip("Out of Lives! Stage restarted (3 Lives restored).", 3.0);
            return;
        }
        self.player.health = self.player.max_health;

        let dropped_pod = self.player.carrying_pod_id.is_some();
        self.reset_carried_items();
        let healing = matches!(
            self.deploy.phase,
            DeployPhase::Sealing | DeployPhase::Draining
        );
        if self.level.id == "deployment-speedway" {
            self.deploy.replay_if_healing();
            for enemy in &mut self.level.enemies {
                if enemy.pod_name == "node-drain" {
                    enemy.active = false;
                }
            }
        }
        if healing {
            self.set_tooltip("Deployment kept its Pods. The self-heal plays again.", 2.8);
        } else if dropped_pod {
            self.set_tooltip("Carried Pod dropped back where it was healed.", 2.4);
        }

        self.restore_pod_suit();
        self.player.pos = self.player.checkpoint;
        self.player.vel = Vec2::default();
        self.player.on_rail = false;
        self.player.invuln_timer = 1.0;
    }

    fn update_particles(&mut self) {
        for p in &mut self.particles {
            p.pos.x += p.vel.x * FIXED_DT;
            p.pos.y += p.vel.y * FIXED_DT;
            p.vel.y += 380.0 * FIXED_DT;
            p.life -= FIXED_DT;
        }
        self.particles.retain(|p| p.life > 0.0);
    }
}
