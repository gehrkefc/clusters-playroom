mod audio;
mod camera;
mod enduro;
mod input;
mod levels;
mod physics;
mod renderer;
mod types;

use audio::{AudioSynth, Sfx};
use camera::Camera;
use enduro::EnduroState;
use input::InputState;
use physics::{
    spawn_particles, step_player, step_player_belt_scroller, step_player_topdown, BELT_MAX_Y,
    BELT_MIN_Y, FIXED_DT,
};
use std::collections::{HashMap, HashSet};
use types::{
    CloneBot, CrateReward, DialogueData, Enemy, EnemyKind, FrameEvent, InteractableKind,
    LevelData, Particle, Player, Projectile, Rect, TileKind, Vec2, CANVAS_H, CANVAS_W,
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
    enduro: EnduroState,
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
    pending_open_shop: bool,
    pending_yaml_modal: Option<String>,
    pending_secret_modal: Option<String>,
    completed_worlds: HashSet<String>,
    assets: HashMap<String, HtmlImageElement>,
    score: u32,
    coins: u32,
    upgrade_rapid_fire: bool,
    upgrade_extra_life: bool,
    upgrade_golden_aura: bool,
    level_completed: bool,
    is_victory: bool,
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
            enduro: EnduroState::new(),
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
            pending_open_shop: false,
            pending_yaml_modal: None,
            pending_secret_modal: None,
            completed_worlds: HashSet::new(),
            assets: HashMap::new(),
            score: 0,
            coins: 0,
            upgrade_rapid_fire: false,
            upgrade_extra_life: false,
            upgrade_golden_aura: false,
            level_completed: false,
            is_victory: false,
        })
    }

    pub fn set_saved_stats(&mut self, coins: u32, score: u32) {
        self.coins = coins;
        self.score = score;
    }

    pub fn set_upgrades(&mut self, rapid_fire: bool, extra_life: bool, golden_aura: bool) {
        self.upgrade_rapid_fire = rapid_fire;
        self.upgrade_extra_life = extra_life;
        self.upgrade_golden_aura = golden_aura;
        self.player.golden_aura = golden_aura;
        if extra_life && self.player.lives < 4 {
            self.player.lives = 4;
        }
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
            level.spawn = match from_world {
                "pod-springs" => Vec2::new(856.0, 368.0),
                "deployment-speedway" => Vec2::new(586.0, 224.0),
                "ingress-highway" => Vec2::new(304.0, 368.0),
                "persistent-caverns" => Vec2::new(586.0, 514.0),
                _ => Vec2::new(586.0, 444.0),
            };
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
            &self.enduro,
            &self.completed_worlds,
            &self.assets,
            cam_off,
            self.render_scale_x,
            self.render_scale_y,
            self.score,
            self.coins,
            self.time,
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
            open_shop: std::mem::take(&mut self.pending_open_shop),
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
        if self.upgrade_extra_life {
            self.player.lives = 4;
        }
        self.player.golden_aura = self.upgrade_golden_aura;
        if self.level.id == "rancher-frontier" {
            self.player.in_mech = true;
        }
        self.clones.clear();
        self.particles.clear();
        self.projectiles.clear();
        if self.level.id == "ingress-highway" {
            self.enduro.start_fresh();
        } else {
            self.enduro.active = false;
        }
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
        self.pending_open_shop = false;
        self.pending_yaml_modal = None;
        self.pending_secret_modal = None;
        self.level_completed = false;
        self.is_victory = false;
    }

    fn add_score(&mut self, base: u32) {
        let pts = if self.upgrade_golden_aura {
            base + (base / 5)
        } else {
            base
        };
        self.score = self.score.saturating_add(pts);
    }

    fn set_tooltip(&mut self, msg: &str, dur: f64) {
        self.current_tooltip = Some(msg.to_string());
        self.tooltip_timer = dur;
    }

    fn compute_active_ability(&self) -> String {
        if self.player.in_mech {
            return "Rancher Mech".to_string();
        }
        if self.enduro.active {
            return match self.enduro.sector {
                1 => "Cabriolet [WASD + Pulse F/Space] (ClusterIP)".to_string(),
                2 => "Cabriolet [ClusterIP 10.96.4.12] (Ingress)".to_string(),
                _ => "Cabriolet [Ingress 200 OK] (502 Boss)".to_string(),
            };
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
        if self.player.has_v2_image {
            return "Holding app:v2 -> Slam into Engine Template!".to_string();
        }
        if !self.clones.is_empty() {
            let alive = 1 + self.clones.iter().filter(|c| c.alive).count();
            if self.player.v2_weapon {
                return format!("Pod Squad v2 ({alive}/3) + Blaster");
            }
            return format!("Pod Squad ({alive}/3) + Blaster [F]");
        }
        if self.player.v2_weapon {
            return "v2 Blaster [F]".to_string();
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
        if self.level.go_banner_timer > 0.0 {
            self.level.go_banner_timer = (self.level.go_banner_timer - FIXED_DT).max(0.0);
        }

        if self.input.restart_just_pressed() {
            self.restart_level();
            return;
        }

        self.input.tick_timers(FIXED_DT);

        if self.enduro.active {
            let pulse = self.input.shoot_just_pressed() || self.input.space_just_pressed();
            let ev = self.enduro.tick(FIXED_DT, &self.input, pulse, &mut self.audio);
            if let Some(m) = ev.modal_to_open {
                self.pending_yaml_modal = Some(m.to_string());
            }
            if ev.score_gain > 0 {
                self.add_score(ev.score_gain);
            }
            if ev.coin_gain > 0 {
                self.coins = self.coins.saturating_add(ev.coin_gain);
            }
            if ev.helm_collected {
                self.pending_artifact = Some("helm-wheel".to_string());
            }
            if let Some((t, d)) = ev.tooltip {
                self.set_tooltip(&t, d);
            }
            if ev.damage_taken > 0 {
                self.camera.trigger_shake(7.5, 0.24);
                self.player.health = self.player.health.saturating_sub(ev.damage_taken);
            }
            if ev.heal_amount > 0 {
                self.player.health =
                    (self.player.health.saturating_add(ev.heal_amount)).min(self.player.max_health);
            }
            if ev.timeout || self.player.health == 0 {
                self.camera.trigger_shake(12.0, 0.35);
                self.player.lives = self.player.lives.saturating_sub(1);
                if self.player.lives == 0 {
                    self.restart_level();
                    self.set_tooltip("Out of Lives! Race restarted (3 Lives restored).", 3.0);
                } else {
                    self.player.health = self.player.max_health;
                    self.enduro.reset_to_checkpoint();
                }
            } else if ev.victory {
                if self.player.lives >= 3 {
                    self.coins = self.coins.saturating_add(3);
                }
                self.level_completed = true;
                self.pending_dialogue = Some(DialogueData {
                    speaker: "Act III Complete: Service & Edge Proxy (200 OK) Restored!".to_string(),
                    text: "The 3 Subway Pods now have a stable ClusterIP, /api & /web Ingress routes, and a healthy 200 OK Edge Proxy! Next: secure cluster state in Persistent Caverns!".to_string(),
                    kind: "takeaway".to_string(),
                });
            }
            self.input.end_frame();
            return;
        }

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
            if self.input.shoot_just_pressed() && self.player.shoot_cooldown <= 0.0 {
                self.player.shoot_cooldown = if self.upgrade_rapid_fire {
                    0.11
                } else if self.player.v2_weapon {
                    0.16
                } else {
                    0.21
                };
                let dir = if self.player.facing >= 0.0 { 1.0 } else { -1.0 };
                let sx = if dir > 0.0 {
                    self.player.pos.x + self.player.size.x
                } else {
                    self.player.pos.x - 14.0
                };
                self.projectiles.push(Projectile {
                    pos: Vec2::new(sx, self.player.pos.y - self.player.jump_z + 10.0),
                    vel: Vec2::new(560.0 * dir, 0.0),
                    size: Vec2::new(14.0, 8.0),
                    life: 1.1,
                    active: true,
                    is_v2: self.player.v2_weapon,
                    is_ally: false,
                });
                self.audio.play(Sfx::Switch);
            }
            if self.level.is_belt_scroller {
                step_player_belt_scroller(
                    &mut self.player,
                    &self.level,
                    &self.input,
                    &mut self.audio,
                    &mut self.particles,
                );
            } else {
                step_player(
                    &mut self.player,
                    &self.level,
                    &mut self.input,
                    &mut self.audio,
                    &mut self.particles,
                );
            }
        }

        self.update_shifting_pods();
        self.update_rolling_wave();
        self.update_projectiles();
        self.update_enemies();
        self.update_clones();
        self.update_boss();
        self.handle_interactables();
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
            let next_x = wx + 220.0 * FIXED_DT;
            for tile in &mut self.level.tiles {
                if tile.kind == TileKind::V1Platform && tile.rect.x <= next_x {
                    tile.kind = TileKind::V2Platform;
                }
            }
            if next_x >= self.level.width {
                self.level.rolling_wave_x = None;
                self.level.rolling_done = true;
                self.set_tooltip("Rolling Update Complete: 100% app:v2!", 2.8);
            } else {
                self.level.rolling_wave_x = Some(next_x);
            }
        }
    }

    fn apply_crate_reward(&mut self, reward: CrateReward, origin: Vec2) -> (String, f64) {
        match reward {
            CrateReward::HealthFood => {
                self.player.health = (self.player.health + 35).min(self.player.max_health);
                self.score = self.score.saturating_add(100);
                self.audio.play(Sfx::PodEnter);
                spawn_particles(&mut self.particles, origin, "#30BA78", 14, 130.0);
                ("Server Ration eaten! +35 HP!".to_string(), 2.4)
            }
            CrateReward::Coins(n) => {
                self.coins = self.coins.saturating_add(n);
                self.score = self.score.saturating_add(n * 50);
                self.audio.play(Sfx::Collect);
                spawn_particles(&mut self.particles, origin, "#FBBF24", 14, 130.0);
                (format!("Smashed Crate! +{n} Kube Coins!"), 2.2)
            }
        }
    }

    fn update_projectiles(&mut self) {
        let mut msg: Option<(String, f64)> = None;
        let mut smashed_rewards: Vec<(CrateReward, Vec2)> = Vec::new();
        let mut boss_hit_dmg: u8 = 0;

        for proj in &mut self.projectiles {
            if !proj.active {
                continue;
            }
            proj.pos.x += proj.vel.x * FIXED_DT;
            proj.pos.y += proj.vel.y * FIXED_DT;
            proj.life -= FIXED_DT;
            if proj.life <= 0.0 {
                proj.active = false;
                continue;
            }
            let pr = proj.rect();

            // 1. Smashable Crates (player shots only so clones don't waste heals)
            if !proj.is_ally {
                for item in &mut self.level.interactables {
                    if !item.active {
                        continue;
                    }
                    if let InteractableKind::SmashCrate { reward } = &item.kind {
                        if pr.intersects(&item.rect) {
                            proj.active = false;
                            item.active = false;
                            smashed_rewards.push((*reward, item.rect.center()));
                            break;
                        }
                    }
                }
            }
            if !proj.active {
                continue;
            }

            // 2. Subway Boss (Act 3 of World 2)
            if let Some(boss) = &self.level.boss {
                if boss.active && !boss.defeated && boss.is_subway_boss {
                    let b_rect = Rect::new(boss.pos.x - 44.0, boss.pos.y - 28.0, 88.0, 58.0);
                    if pr.intersects(&b_rect) {
                        proj.active = false;
                        if boss.shielded_v1 && !proj.is_v2 {
                            self.audio.play(Sfx::Switch);
                            msg = Some((
                                "426 Upgrade Required! Grab app:v2 on the upper gantry first!"
                                    .to_string(),
                                2.4,
                            ));
                        } else {
                            boss_hit_dmg = boss_hit_dmg.saturating_add(if proj.is_v2 { 2 } else { 1 });
                        }
                        continue;
                    }
                }
            }

            // 3. Enemies (OOM tune OR Arcade Combat HP)
            for enemy in &mut self.level.enemies {
                if !enemy.active || enemy.is_pending || enemy.applying_timer > 0.0 {
                    continue;
                }
                if !pr.intersects(&enemy.rect()) {
                    continue;
                }

                if enemy.combat_hp > 0 {
                    proj.active = false;
                    let dmg = if proj.is_v2 { 2 } else { 1 };
                    enemy.combat_hp = enemy.combat_hp.saturating_sub(dmg);
                    enemy.vel.x = proj.vel.x.signum() * 90.0;
                    if enemy.combat_hp == 0 {
                        enemy.active = false;
                        self.score = self.score.saturating_add(150);
                        self.audio.play(Sfx::PodBreak);
                        spawn_particles(
                            &mut self.particles,
                            enemy.rect().center(),
                            "#30BA78",
                            14,
                            135.0,
                        );
                    } else {
                        self.audio.play(Sfx::Collect);
                        spawn_particles(
                            &mut self.particles,
                            enemy.rect().center(),
                            "#FBBF24",
                            6,
                            85.0,
                        );
                    }
                    break;
                }

                if !enemy.supports_oom_tune {
                    continue;
                }
                proj.active = false;
                let bump = if proj.is_v2 { 64 } else { 32 };
                enemy.mem_mi = if !enemy.supports_overalloc {
                    enemy.mem_mi.saturating_add(bump).min(enemy.target_mem_mi)
                } else {
                    enemy.mem_mi.saturating_add(bump)
                };
                if enemy.mem_mi == enemy.target_mem_mi && !enemy.is_running {
                    enemy.vel = Vec2::default();
                    enemy.pos.y = enemy.base_y;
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
        self.projectiles.retain(|p| p.active);

        for (reward, origin) in smashed_rewards {
            let (m, d) = self.apply_crate_reward(reward, origin);
            msg = Some((m, d));
        }

        if boss_hit_dmg > 0 {
            let mut defeated_now = false;
            if let Some(boss) = &mut self.level.boss {
                boss.hp = boss.hp.saturating_sub(boss_hit_dmg);
                boss.flash_timer = 0.16;
                if boss.hp == 0 {
                    boss.defeated = true;
                    defeated_now = true;
                }
            }
            self.audio.play(Sfx::Collect);
            self.camera.trigger_shake(4.5, 0.15);
            if defeated_now {
                for item in &mut self.level.interactables {
                    if matches!(item.kind, InteractableKind::CoreGate) {
                        item.active = false;
                    }
                }
                self.score = self.score.saturating_add(600);
                self.audio.play(Sfx::Win);
                self.camera.trigger_shake(10.0, 0.35);
                msg = Some((
                    "Traffic Overlord defeated! Core Gate unlocked — enter Control Plane!".to_string(),
                    3.2,
                ));
            }
        }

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
        let mut bounce_stomp = false;
        let mut oom_stomp_msg: Option<String> = None;
        let belt_mode = self.level.is_belt_scroller;
        let jump_z = self.player.jump_z;
        let vel_z = self.player.vel_z;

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
                    patched_crashloop = Some(if enemy.requires_env_config {
                        "crashloop_env_done"
                    } else {
                        "crashloop_done"
                    });
                }
                continue;
            }
            if enemy.is_running {
                enemy.pos.y = enemy.base_y;
                enemy.vel = Vec2::default();
                continue;
            }

            match enemy.kind {
                EnemyKind::OomKilled if belt_mode => {
                    // Final Fight 2.5D movement: weave UP & DOWN + Left/Right toward Geeko!
                    let dx = (self.player.pos.x + self.player.size.x * 0.5)
                        - (enemy.pos.x + enemy.size.x * 0.5);
                    let dy = self.player.pos.y - enemy.pos.y;
                    enemy.aggro = dx.abs() < 340.0 && dy.abs() < 160.0;
                    enemy.phase += FIXED_DT * 4.5;

                    if enemy.aggro {
                        let dir_x = if dx.abs() > 16.0 { dx.signum() } else { 0.0 };
                        let dir_y = if dy.abs() > 10.0 { dy.signum() } else { 0.0 };
                        enemy.vel.x = 185.0 * dir_x;
                        enemy.vel.y = 115.0 * dir_y;
                        enemy.shoot_timer -= FIXED_DT;
                        if enemy.shoot_timer <= 0.0 && dy.abs() < 42.0 {
                            enemy.shoot_timer = 0.78;
                            let shot_dir = if dx >= 0.0 { 1.0 } else { -1.0 };
                            spawned_spikes.push(Enemy::basic(
                                950 + spawned_spikes.len(),
                                EnemyKind::TrafficSpike,
                                Vec2::new(enemy.pos.x + enemy.size.x * 0.5, enemy.pos.y + 10.0),
                                Vec2::new(420.0 * shot_dir, 0.0),
                                Vec2::new(14.0, 14.0),
                                0.0,
                                self.level.width,
                                0.0,
                                0.0,
                            ));
                        }
                    } else {
                        if enemy.vel.x.abs() < 10.0 {
                            enemy.vel.x = 115.0;
                        }
                        if enemy.vel.y.abs() < 10.0 {
                            enemy.vel.y = 65.0;
                        }
                    }

                    enemy.pos.x += enemy.vel.x * FIXED_DT;
                    enemy.pos.y += enemy.vel.y * FIXED_DT;
                    if enemy.pos.x <= enemy.patrol_min_x {
                        enemy.pos.x = enemy.patrol_min_x;
                        enemy.vel.x = enemy.vel.x.abs();
                    } else if enemy.pos.x + enemy.size.x >= enemy.patrol_max_x {
                        enemy.pos.x = enemy.patrol_max_x - enemy.size.x;
                        enemy.vel.x = -enemy.vel.x.abs();
                    }
                    if enemy.pos.y <= BELT_MIN_Y {
                        enemy.pos.y = BELT_MIN_Y;
                        enemy.vel.y = enemy.vel.y.abs();
                    } else if enemy.pos.y >= BELT_MAX_Y - 36.0 {
                        enemy.pos.y = BELT_MAX_Y - 36.0;
                        enemy.vel.y = -enemy.vel.y.abs();
                    }
                    enemy.base_y = enemy.pos.y;
                }
                EnemyKind::OomKilled => {
                    let dx = (self.player.pos.x + self.player.size.x * 0.5)
                        - (enemy.pos.x + enemy.size.x * 0.5);
                    let dy = (self.player.pos.y - enemy.pos.y).abs();
                    enemy.aggro = dx.abs() < 340.0 && dy < 150.0;

                    if enemy.aggro {
                        let dir = if dx >= 0.0 { 1.0 } else { -1.0 };
                        enemy.vel.x = 260.0 * dir;
                        enemy.lunge_timer -= FIXED_DT;
                        if enemy.lunge_timer <= 0.0 && enemy.pos.y >= enemy.base_y - 1.0 {
                            enemy.lunge_timer = 0.58;
                            enemy.vel.y = -415.0;
                            spawn_particles(
                                &mut self.particles,
                                enemy.rect().center(),
                                "#EF4444",
                                12,
                                145.0,
                            );
                        }
                        enemy.shoot_timer -= FIXED_DT;
                        if enemy.shoot_timer <= 0.0 {
                            enemy.shoot_timer = if self.level.id == "pod-springs"
                                || self.level.id == "deployment-speedway"
                            {
                                0.68
                            } else {
                                1.05
                            };
                            let shot_spd = if self.level.id == "pod-springs"
                                || self.level.id == "deployment-speedway"
                            {
                                460.0
                            } else {
                                350.0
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
                        let speed = 145.0;
                        if enemy.vel.x.abs() < 10.0 {
                            enemy.vel.x = speed;
                        } else {
                            enemy.vel.x = enemy.vel.x.signum() * speed;
                        }
                        enemy.lunge_timer -= FIXED_DT;
                        if enemy.lunge_timer <= 0.0 && enemy.pos.y >= enemy.base_y - 1.0 {
                            enemy.lunge_timer = 0.72;
                            enemy.vel.y = -310.0;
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

                    enemy.vel.y += 1250.0 * FIXED_DT;
                    enemy.pos.y += enemy.vel.y * FIXED_DT;
                    if enemy.pos.y >= enemy.base_y {
                        enemy.pos.y = enemy.base_y;
                        enemy.vel.y = 0.0;
                    }
                }
                EnemyKind::CrashLoopBackOff if belt_mode => {
                    // Final Fight lane-weaving hopper!
                    enemy.phase += FIXED_DT * 5.6;
                    if enemy.vel.x.abs() < 10.0 {
                        enemy.vel.x = 90.0;
                    }
                    if enemy.vel.y.abs() < 10.0 {
                        enemy.vel.y = 95.0;
                    }
                    enemy.pos.x += enemy.vel.x * FIXED_DT;
                    enemy.pos.y += enemy.vel.y * FIXED_DT;
                    if enemy.pos.x <= enemy.patrol_min_x {
                        enemy.pos.x = enemy.patrol_min_x;
                        enemy.vel.x = enemy.vel.x.abs();
                    } else if enemy.pos.x + enemy.size.x >= enemy.patrol_max_x {
                        enemy.pos.x = enemy.patrol_max_x - enemy.size.x;
                        enemy.vel.x = -enemy.vel.x.abs();
                    }
                    if enemy.pos.y <= BELT_MIN_Y {
                        enemy.pos.y = BELT_MIN_Y;
                        enemy.vel.y = enemy.vel.y.abs();
                    } else if enemy.pos.y >= BELT_MAX_Y - 36.0 {
                        enemy.pos.y = BELT_MAX_Y - 36.0;
                        enemy.vel.y = -enemy.vel.y.abs();
                    }
                    enemy.base_y = enemy.pos.y;
                    let dx = (self.player.pos.x + self.player.size.x * 0.5)
                        - (enemy.pos.x + enemy.size.x * 0.5);
                    let dy = (self.player.pos.y - enemy.pos.y).abs();
                    if dx.abs() < 420.0 && dy < 135.0 {
                        let dir = if dx >= 0.0 { 1.0 } else { -1.0 };
                        enemy.shoot_timer -= FIXED_DT;
                        if enemy.shoot_timer <= 0.0 {
                            enemy.shoot_timer = 0.62;
                            let mut shot = Enemy::basic(
                                960 + spawned_spikes.len(),
                                EnemyKind::TrafficSpike,
                                Vec2::new(enemy.pos.x + enemy.size.x * 0.5, enemy.pos.y + 10.0),
                                Vec2::new(415.0 * dir, 0.0),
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
                EnemyKind::CrashLoopBackOff => {
                    enemy.phase += FIXED_DT * 5.6;
                    enemy.pos.y = enemy.base_y - enemy.phase.sin().abs() * 70.0;
                    let dx = (self.player.pos.x + self.player.size.x * 0.5)
                        - (enemy.pos.x + enemy.size.x * 0.5);
                    let dy = (self.player.pos.y - enemy.pos.y).abs();
                    if dx.abs() < 340.0 && dy < 165.0 {
                        let dir = if dx >= 0.0 { 1.0 } else { -1.0 };
                        enemy.shoot_timer -= FIXED_DT;
                        if enemy.shoot_timer <= 0.0 {
                            enemy.shoot_timer = if self.level.id == "pod-springs"
                                || self.level.id == "deployment-speedway"
                            {
                                0.88
                            } else {
                                1.25
                            };
                            let mut shot = Enemy::basic(
                                960 + spawned_spikes.len(),
                                EnemyKind::TrafficSpike,
                                Vec2::new(enemy.pos.x + enemy.size.x * 0.5, enemy.pos.y + 10.0),
                                Vec2::new(390.0 * dir, 0.0),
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
                    if enemy.pod_name == "404-storm" && enemy.patrol_max_x > enemy.patrol_min_x {
                        if enemy.pos.x <= enemy.patrol_min_x {
                            enemy.pos.x = enemy.patrol_min_x;
                            enemy.vel.x = enemy.vel.x.abs();
                        } else if enemy.pos.x + enemy.size.x >= enemy.patrol_max_x {
                            enemy.pos.x = enemy.patrol_max_x - enemy.size.x;
                            enemy.vel.x = -enemy.vel.x.abs();
                        }
                    } else if enemy.pos.x < -60.0 || enemy.pos.x > self.level.width + 60.0 {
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
            if enemy.active && enemy.kind == EnemyKind::CrashLoopBackOff && enemy.combat_hp == 0 {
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
                let player_bottom = p_rect.y + p_rect.h;
                let enemy_mid_y = e_rect.y + e_rect.h * 0.55;
                let stomping = if belt_mode {
                    jump_z > 8.0 && vel_z < 0.0
                } else {
                    self.player.vel.y > 40.0 && player_bottom <= enemy_mid_y
                };

                // Jumping high over low projectiles/enemies in belt-scroller mode!
                if belt_mode && jump_z > 30.0 && !stomping {
                    continue;
                }

                // Stage 2 OOM Pods: Stomp tunes +64Mi (without overalloc)!
                if belt_mode && enemy.supports_oom_tune && stomping {
                    enemy.mem_mi = enemy.mem_mi.saturating_add(64).min(enemy.target_mem_mi);
                    bounce_stomp = true;
                    if enemy.mem_mi >= enemy.target_mem_mi {
                        enemy.vel = Vec2::default();
                        enemy.pos.y = enemy.base_y;
                        enemy.is_running = true;
                        self.score = self.score.saturating_add(250);
                        self.audio.play(Sfx::Win);
                        spawn_particles(
                            &mut self.particles,
                            e_rect.center(),
                            "#30BA78",
                            16,
                            135.0,
                        );
                        oom_stomp_msg = Some(format!(
                            "{}: 512Mi OK -> +250 PTS! Pod Running!",
                            enemy.pod_name
                        ));
                    } else {
                        self.score = self.score.saturating_add(50);
                        self.audio.play(Sfx::Collect);
                        spawn_particles(
                            &mut self.particles,
                            e_rect.center(),
                            "#38BDF8",
                            10,
                            110.0,
                        );
                        oom_stomp_msg = Some(format!(
                            "{}: Memory bumped to {}Mi / {}Mi (+64Mi)",
                            enemy.pod_name, enemy.mem_mi, enemy.target_mem_mi
                        ));
                    }
                    continue;
                }

                // Mario stomp on Arcade Combat enemies
                if enemy.combat_hp > 0 && stomping {
                    let dmg = 2;
                    enemy.combat_hp = enemy.combat_hp.saturating_sub(dmg);
                    bounce_stomp = true;
                    self.audio.play(Sfx::PodBreak);
                    spawn_particles(
                        &mut self.particles,
                        e_rect.center(),
                        "#38BDF8",
                        12,
                        135.0,
                    );
                    if enemy.combat_hp == 0 {
                        enemy.active = false;
                        self.score = self.score.saturating_add(150);
                    }
                    continue;
                }

                if enemy.kind == EnemyKind::CrashLoopBackOff {
                    if drain_amount < 45 {
                        drain_amount = 45;
                        drain_reason = Some("CrashLoopBackOff drained -45 HP!");
                    }
                } else if enemy.is_crashloop_shot {
                    if drain_amount < 25 {
                        drain_amount = 25;
                        drain_reason = Some("CrashLoop shot hit! -25 HP!");
                    }
                } else if enemy.kind == EnemyKind::OomKilled
                    || enemy.kind == EnemyKind::TrafficSpike
                {
                    if drain_amount < 25 {
                        drain_amount = 25;
                        drain_reason = Some("OOMKilled hit! -25 HP!");
                    }
                }
                if enemy.kind == EnemyKind::TrafficSpike {
                    enemy.active = false;
                }
            }
        }

        if bounce_stomp {
            if belt_mode {
                self.player.vel_z = 420.0;
            } else {
                self.player.vel.y = -460.0;
            }
            self.player.invuln_timer = self.player.invuln_timer.max(0.25);
        }

        if !spawned_spikes.is_empty() {
            self.level.enemies.extend(spawned_spikes);
        }

        if let Some(modal_kind) = patched_crashloop {
            let msg = match modal_kind {
                "crashloop_applying" => "Applying app:latest to Pod (ContainerCreating)...",
                "crashloop_env_applying" => {
                    "Injecting ConfigMap ENV: PORT=8080 (Restarting Pod)..."
                }
                "crashloop_env_done" => {
                    "ConfigMap ENV: PORT=8080 applied -> auth-worker Running! +250 PTS"
                }
                _ => "Image updated to :latest -> checkout-api Running! +250 PTS",
            };
            self.set_tooltip(msg, 2.6);
        }

        if let Some(m) = oom_stomp_msg {
            self.set_tooltip(&m, 2.4);
        }

        // Check Final Fight Ambush Gate clearance unconditionally (even if cleared via blasts before trigger!)
        let mut unlocked_ambush = false;
        for item in &mut self.level.interactables {
            if let InteractableKind::AmbushGate { group } = item.kind {
                if item.active {
                    let any_unresolved = self.level.enemies.iter().any(|e| {
                        e.active && !e.is_running && e.ambush_group == Some(group)
                    });
                    if !any_unresolved {
                        item.active = false;
                        unlocked_ambush = true;
                    }
                }
            }
        }
        if unlocked_ambush {
            self.level.ambush_bounds = None;
            self.level.go_banner_timer = 2.6;
            self.score = self.score.saturating_add(300);
            self.audio.play(Sfx::Win);
            self.set_tooltip("Ambush Cleared! All Pods Running -> GO!", 2.8);
        }

        if drain_amount > 0 && !bounce_stomp {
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
        let mut ally_shots: Vec<Projectile> = Vec::new();
        let boss_ahead = self.level.boss.as_ref().is_some_and(|b| {
            b.active && !b.defeated && b.is_subway_boss && (b.pos.x - self.player.pos.x).abs() < 620.0
        });
        let boss_rect = self.level.boss.as_ref().and_then(|b| {
            if b.active && !b.defeated && b.is_subway_boss {
                Some(Rect::new(b.pos.x - 44.0, b.pos.y - 28.0, 88.0, 58.0))
            } else {
                None
            }
        });
        let mut any_healed = false;

        for clone in &mut self.clones {
            if !clone.alive {
                clone.drone_respawn_timer -= FIXED_DT;
                clone.drone_drop_y += 220.0 * FIXED_DT;
                if clone.drone_respawn_timer <= 0.0 {
                    clone.alive = true;
                    clone.pos = self.player.pos;
                    clone.facing = self.player.facing;
                    any_healed = true;
                    spawn_particles(&mut self.particles, clone.pos, "#30BA78", 12, 110.0);
                }
                continue;
            }

            if hist.len() > clone.delay_frames {
                let idx = hist.len() - 1 - clone.delay_frames;
                clone.pos = hist[idx].0;
                clone.facing = hist[idx].1;
            }

            // Pod Crewmates actively aim and rapid-fire RES bolts at nearby enemies or Subway Boss!
            clone.shoot_timer -= FIXED_DT;
            if clone.shoot_timer <= 0.0 {
                let mut target_center: Option<Vec2> = None;
                let mut best_dist_sq = 520.0 * 520.0;
                for e in enemies {
                    if !e.active || e.is_running || e.is_pending {
                        continue;
                    }
                    if e.combat_hp == 0 && !e.supports_oom_tune {
                        continue;
                    }
                    let ec = e.rect().center();
                    let dx = ec.x - (clone.pos.x + 14.0);
                    let dy = ec.y - (clone.pos.y + 14.0);
                    let d2 = dx * dx + dy * dy;
                    if d2 < best_dist_sq {
                        best_dist_sq = d2;
                        target_center = Some(ec);
                    }
                }
                if target_center.is_none() && boss_ahead {
                    if let Some(br) = boss_rect {
                        target_center = Some(br.center());
                    }
                }
                if let Some(tc) = target_center {
                    clone.shoot_timer = if self.player.v2_weapon { 0.24 } else { 0.38 };
                    let origin = Vec2::new(clone.pos.x + 14.0, clone.pos.y + 12.0);
                    let dx = tc.x - origin.x;
                    let dy = tc.y - origin.y;
                    let dist = (dx * dx + dy * dy).sqrt().max(1.0);
                    clone.facing = if dx >= 0.0 { 1.0 } else { -1.0 };
                    ally_shots.push(Projectile {
                        pos: origin,
                        vel: Vec2::new(620.0 * (dx / dist), 620.0 * (dy / dist)),
                        size: Vec2::new(12.0, 6.0),
                        life: 0.95,
                        active: true,
                        is_v2: self.player.v2_weapon,
                        is_ally: true,
                    });
                } else {
                    clone.shoot_timer = 0.16;
                }
            }

            let c_rect = Rect::new(clone.pos.x, clone.pos.y, 28.0, 30.0);
            if boss_rect.is_some_and(|br| br.intersects(&c_rect)) {
                clone.alive = false;
                clone.drone_respawn_timer = 1.05;
                clone.drone_drop_y = (clone.pos.y - 180.0).max(10.0);
                any_died = true;
                spawn_particles(&mut self.particles, clone.pos, "#EF4444", 10, 110.0);
                continue;
            }
            for enemy in enemies {
                if enemy.active
                    && !enemy.is_running
                    && !enemy.is_pending
                    && c_rect.intersects(&enemy.rect())
                {
                    clone.alive = false;
                    clone.drone_respawn_timer = 1.05;
                    clone.drone_drop_y = (clone.pos.y - 180.0).max(10.0);
                    any_died = true;
                    break;
                }
            }
        }

        if !ally_shots.is_empty() {
            self.projectiles.extend(ally_shots);
        }

        if any_died {
            self.audio.play(Sfx::PodBreak);
            self.set_tooltip(
                "Pod knocked down! ReplicaSet self-healing (2/3 -> 3/3)...",
                2.2,
            );
        } else if any_healed && boss_ahead {
            self.audio.play(Sfx::PodEnter);
            self.set_tooltip("ReplicaSet self-healed Pod! Squad back at 3/3!", 2.0);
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
        let mut blocked_by_oom = false;
        if pressed_count >= 3 {
            let act2_unresolved = self.level.enemies.iter().any(|e| {
                e.active
                    && !e.is_running
                    && !e.is_pending
                    && (e.supports_oom_tune || e.combat_hp > 0)
                    && e.pos.x > 1300.0
                    && e.pos.x < 3660.0
            });
            if act2_unresolved {
                blocked_by_oom = true;
            } else {
                for item in &mut self.level.interactables {
                    if matches!(item.kind, InteractableKind::ReplicaGate) && item.active {
                        item.active = false;
                        self.audio.play(Sfx::Switch);
                        unlocked_gate = true;
                    }
                }
            }
        }
        if unlocked_gate {
            self.set_tooltip("3/3 Replicas synced & OOM fixed! Gate unlocked!", 2.5);
        } else if blocked_by_oom {
            self.set_tooltip("Tune tunnel-enforcer to 512Mi (+32Mi [F]) to unlock the gate!", 2.2);
        }
    }

    fn update_boss(&mut self) {
        let player_x = self.player.pos.x;
        let player_y = self.player.pos.y;
        let player_rect = self.player.rect();
        let stomp_boss = self.player.jump_z > 10.0 && self.player.vel_z < 0.0;
        let high_jump = self.player.jump_z > 34.0;
        let mut subway_hit_player = false;
        let mut stomp_damaged_boss = false;
        let mut boss_defeated_now = false;
        let mut subway_boss_active = false;
        let clone_target_pos = self
            .clones
            .iter()
            .find(|c| c.alive)
            .map(|c| c.pos);

        if let Some(boss) = &mut self.level.boss {
            if !boss.active || boss.defeated {
                return;
            }
            if boss.beam_timer > 0.0 {
                boss.beam_timer = (boss.beam_timer - FIXED_DT).max(0.0);
            }
            if boss.flash_timer > 0.0 {
                boss.flash_timer = (boss.flash_timer - FIXED_DT).max(0.0);
            }

            if boss.is_subway_boss {
                subway_boss_active = true;
                if (player_x - boss.pos.x).abs() <= 820.0 {
                    // Focus on hunting live Pods first in both X and Y aisle depth, otherwise Geeko!
                    let (hunt_x, hunt_y) = clone_target_pos
                        .map(|p| (p.x, p.y))
                        .unwrap_or((player_x, player_y));
                    let enraged = boss.hp <= boss.max_hp / 2;
                    let spd = if enraged { 265.0 } else { 195.0 };
                    let y_spd = if enraged { 145.0 } else { 105.0 };
                    if (hunt_x - boss.pos.x).abs() > 26.0 {
                        let desired_dir = if hunt_x > boss.pos.x { 1.0 } else { -1.0 };
                        boss.vel_x = desired_dir * spd;
                    }
                    boss.pos.x += boss.vel_x * FIXED_DT;
                    if boss.pos.x <= boss.min_x {
                        boss.pos.x = boss.min_x;
                        boss.vel_x = spd;
                    } else if boss.pos.x >= boss.max_x {
                        boss.pos.x = boss.max_x;
                        boss.vel_x = -spd;
                    }
                    if (hunt_y - boss.pos.y).abs() > 10.0 {
                        boss.pos.y += (hunt_y - boss.pos.y).signum() * y_spd * FIXED_DT;
                    }
                    boss.pos.y = boss.pos.y.clamp(295.0, 448.0);

                    let b_rect = Rect::new(boss.pos.x - 44.0, boss.pos.y - 28.0, 88.0, 58.0);
                    if player_rect.intersects(&b_rect) {
                        if stomp_boss && !boss.shielded_v1 && self.player.invuln_timer <= 0.0 {
                            stomp_damaged_boss = true;
                        } else if !high_jump {
                            subway_hit_player = true;
                        }
                    }

                    boss.attack_timer -= FIXED_DT;
                    if boss.attack_timer <= 0.0 {
                        boss.attack_timer = if enraged { 0.68 } else { 0.92 };
                        let dir = if hunt_x < boss.pos.x { -1.0 } else { 1.0 };
                        // 3-way Pod-Hunter Traffic Spike spread!
                        for vy in [-80.0, 0.0, 80.0] {
                            let mut spike = Enemy::basic(
                                930 + self.level.enemies.len(),
                                EnemyKind::TrafficSpike,
                                Vec2::new(boss.pos.x, boss.pos.y + 8.0),
                                Vec2::new(395.0 * dir, vy),
                                Vec2::new(15.0, 15.0),
                                0.0,
                                self.level.width,
                                0.0,
                                0.0,
                            );
                            spike.is_crashloop_shot = true;
                            self.level.enemies.push(spike);
                        }
                    }

                    if stomp_damaged_boss {
                        boss.hp = boss.hp.saturating_sub(2);
                        boss.flash_timer = 0.2;
                        if boss.hp == 0 {
                            boss.defeated = true;
                            boss_defeated_now = true;
                        }
                    }
                }
            }
        }

        if subway_boss_active {
            if stomp_damaged_boss {
                self.player.vel_z = 440.0;
                self.player.invuln_timer = 0.45;
                self.audio.play(Sfx::PodBreak);
                self.camera.trigger_shake(6.0, 0.2);
            } else if subway_hit_player {
                self.damage_player_drain(25, Some("Traffic Overlord slammed you! -25 HP!"));
            }
            if boss_defeated_now {
                for item in &mut self.level.interactables {
                    if matches!(item.kind, InteractableKind::CoreGate) {
                        item.active = false;
                    }
                }
                self.score = self.score.saturating_add(600);
                self.audio.play(Sfx::Win);
                self.set_tooltip(
                    "Traffic Overlord defeated! Core Gate unlocked — enter Control Plane!",
                    3.2,
                );
            }
            return;
        }

        let Some(boss) = &mut self.level.boss else {
            return;
        };

        // Gentle passive cluster recovery + check overload (World 5 Finale)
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
            .any(|e| e.active && e.supports_oom_tune && !(e.is_running || e.flew_away));
        if missing_oom {
            return Some("Resolve all OOMKilled Pods (+32Mi [F]) before progressing!");
        }
        let missing_crash = self.level.enemies.iter().any(|e| {
            e.active
                && e.kind == EnemyKind::CrashLoopBackOff
                && e.combat_hp == 0
                && !(e.is_running || e.flew_away)
        });
        if missing_crash {
            return Some("Resolve all CrashLoop Pods (app:latest / ENV:8080) first!");
        }
        match self.level.id.as_str() {
            "deployment-speedway" => {
                if self.clones.is_empty() {
                    return Some("Step on the ReplicaSet Pad (replicas: 3) first!");
                }
                if self.level.boss.as_ref().is_some_and(|b| !b.defeated) {
                    return Some(
                        "Roll out app:v2 and defeat the Traffic Overlord (or hit the Bridge Switch)!",
                    );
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
        let mut smashed_rewards: Vec<(CrateReward, Vec2)> = Vec::new();
        let mut drop_bridge_boss = false;

        let boss_weak = self.level.boss.as_ref().is_some_and(|b| b.hp <= 6);
        let task_blocker = self.pending_stage_task_msg();
        let all_oom_helped = self
            .level
            .enemies
            .iter()
            .filter(|e| e.active && e.supports_oom_tune)
            .all(|e| e.is_running || e.flew_away);
        let all_crash_helped = self
            .level
            .enemies
            .iter()
            .filter(|e| e.active && e.kind == EnemyKind::CrashLoopBackOff && e.combat_hp == 0)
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
                InteractableKind::SmashCrate { reward } => {
                    let hit_belt = self.level.is_belt_scroller
                        && (self.player.jump_z > 4.0 || near)
                        && p_rect.intersects(&Rect::new(
                            item.rect.x - 4.0,
                            item.rect.y - 4.0,
                            item.rect.w + 8.0,
                            item.rect.h + 8.0,
                        ));
                    let hit_from_below = !self.level.is_belt_scroller
                        && self.player.vel.y < -10.0
                        && p_rect.intersects(&Rect::new(
                            item.rect.x - 4.0,
                            item.rect.y,
                            item.rect.w + 8.0,
                            item.rect.h + 10.0,
                        ));
                    let hit_from_above = !self.level.is_belt_scroller
                        && self.player.vel.y >= 0.0
                        && p_rect.y + p_rect.h <= item.rect.y + 14.0
                        && p_rect.x + p_rect.w > item.rect.x
                        && p_rect.x < item.rect.x + item.rect.w
                        && p_rect.y + p_rect.h >= item.rect.y - 2.0;
                    if hit_belt || hit_from_below || hit_from_above {
                        item.active = false;
                        if hit_from_below {
                            self.player.vel.y = 60.0;
                        } else if hit_from_above {
                            self.player.vel.y = -320.0;
                        } else if self.level.is_belt_scroller && self.player.jump_z > 4.0 {
                            self.player.vel_z = 300.0;
                        }
                        smashed_rewards.push((*reward, item.rect.center()));
                    }
                }
                InteractableKind::AmbushTrigger {
                    group,
                    min_x,
                    max_x,
                } => {
                    if touching && !item.triggered {
                        let any_unresolved = self.level.enemies.iter().any(|e| {
                            e.active && !e.is_running && e.ambush_group == Some(*group)
                        });
                        if any_unresolved {
                            item.triggered = true;
                            self.level.ambush_bounds = Some((*min_x, *max_x));
                            self.audio.play(Sfx::Switch);
                            pending_tooltip = Some((
                                "AMBUSH! Tune OOMs (+32Mi [F]) & clear CrashLoop Pods to unlock GO ->!"
                                    .into(),
                                3.0,
                            ));
                        }
                    }
                }
                InteractableKind::AmbushGate { .. } => {
                    if near && p_rect.x < item.rect.x {
                        pending_tooltip = Some(("Tune all Act 1 OOM Pods (+32Mi [F]) & clear CrashLoop first!".into(), 2.0));
                    }
                }
                InteractableKind::CoreGate => {
                    if near && item.active {
                        pending_tooltip = Some(("Defeat the Traffic Overlord / Pull Emergency Brake [E] to unlock!".into(), 2.2));
                    }
                }
                InteractableKind::ReplicaGate => {
                    if near && item.active {
                        pending_tooltip =
                            Some(("Step across all 3 Pressure Plates (3/3 Replicas)!".into(), 2.0));
                    }
                }
                InteractableKind::V2Cartridge => {
                    if touching && !self.player.has_v2_image {
                        item.active = false;
                        self.player.has_v2_image = true;
                        self.audio.play(Sfx::Collect);
                        spawn_particles(
                            &mut self.particles,
                            item.rect.center(),
                            "#30BA78",
                            14,
                            130.0,
                        );
                        pending_tooltip = Some((
                            "Grabbed app:v2! Slam it into the Engine Template back at the bridge!"
                                .into(),
                            3.0,
                        ));
                    }
                }
                InteractableKind::EngineTemplateSlot => {
                    if near && !item.triggered && self.player.has_v2_image {
                        self.player.has_v2_image = false;
                        self.player.v2_weapon = true;
                        item.triggered = true;
                        start_rolling = true;
                        self.pending_yaml_modal = Some("rollout".to_string());
                        if let Some(boss) = &mut self.level.boss {
                            boss.shielded_v1 = false;
                        }
                        self.audio.play(Sfx::Win);
                        spawn_particles(
                            &mut self.particles,
                            item.rect.center(),
                            "#30BA78",
                            20,
                            150.0,
                        );
                    } else if near && !item.triggered {
                        pending_tooltip = Some((
                            "Needs app:v2 Cartridge from the upper gantry ahead!".into(),
                            2.2,
                        ));
                    }
                }
                InteractableKind::BridgeAxeSwitch => {
                    if near && !item.triggered && (touching || interact) {
                        if !self.player.v2_weapon {
                            pending_tooltip = Some((
                                "Needs app:v2 Rollout active before pulling the Emergency Brake!"
                                    .into(),
                                2.4,
                            ));
                        } else if !boss_weak {
                            pending_tooltip = Some((
                                "Weaken the Traffic Overlord below 6 HP with your Pod Squad first!"
                                    .into(),
                                2.4,
                            ));
                        } else {
                            item.triggered = true;
                            item.active = false;
                            drop_bridge_boss = true;
                        }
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
                            self.score = self.score.saturating_add(150);
                            self.audio.play(Sfx::Switch);
                            spawn_particles(
                                &mut self.particles,
                                item.rect.center(),
                                "#30BA78",
                                12,
                                120.0,
                            );
                            pending_tooltip =
                                Some((format!("Ingress routed {route} -> 200 OK! (+150 PTS)"), 2.4));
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
                        if !item.triggered {
                            item.triggered = true;
                            self.score = self.score.saturating_add(200);
                        }
                        self.audio.play(Sfx::Spring);
                        pending_tooltip =
                            Some(("Zooming along Fiber-Optic Rail! (+200 PTS)".into(), 2.2));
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
                            self.score = self.score.saturating_add(150);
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
                InteractableKind::ShopTerminal => {
                    if near && interact {
                        self.audio.play(Sfx::Switch);
                        self.pending_open_shop = true;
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
                            let pts = if self.upgrade_golden_aura { 1200 } else { 1000 };
                            self.score = self.score.saturating_add(pts);
                            self.coins = self.coins.saturating_add(5);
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

        for (reward, origin) in smashed_rewards {
            let (m, d) = self.apply_crate_reward(reward, origin);
            pending_tooltip = Some((m, d));
        }

        if let Some((msg, dur)) = pending_tooltip {
            self.set_tooltip(&msg, dur);
        }

        if drop_bridge_boss {
            if let Some(boss) = &mut self.level.boss {
                boss.hp = 0;
                boss.defeated = true;
            }
            for item in &mut self.level.interactables {
                if matches!(item.kind, InteractableKind::CoreGate) {
                    item.active = false;
                }
            }
            self.score = self.score.saturating_add(600);
            self.audio.play(Sfx::Win);
            self.camera.trigger_shake(11.0, 0.4);
            self.set_tooltip(
                "Emergency Brake pulled! Traffic Overlord stopped — enter Driver Cab!",
                3.2,
            );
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
                    delay_frames: 15,
                    pos: self.player.pos,
                    facing: self.player.facing,
                    alive: true,
                    drone_respawn_timer: 0.0,
                    drone_drop_y: 0.0,
                    shoot_timer: 0.25,
                },
                CloneBot {
                    delay_frames: 30,
                    pos: self.player.pos,
                    facing: self.player.facing,
                    alive: true,
                    drone_respawn_timer: 0.0,
                    drone_drop_y: 0.0,
                    shoot_timer: 0.45,
                },
            ];
            self.audio.play(Sfx::PodEnter);
            self.set_tooltip(
                "Pod Squad (3/3) deployed! They shoot enemies & self-heal on death!",
                3.2,
            );
        }

        if start_rolling {
            self.level.rolling_wave_x = Some(2815.0);
            self.audio.play(Sfx::Switch);
            self.set_tooltip(
                "Rolling Update v1 -> v2! Shield broken — blast the Overlord with your Pod Squad!",
                3.2,
            );
        }

        if activate_bridge {
            self.level.service_bridge_active = true;
            for enemy in &mut self.level.enemies {
                if enemy.pod_name == "404-storm" {
                    enemy.active = false;
                    spawn_particles(&mut self.particles, enemy.rect().center(), "#30BA78", 16, 130.0);
                }
            }
            self.add_score(250);
            self.audio.play(Sfx::PodEnter);
            self.set_tooltip(
                "ClusterIP Service (10.96.4.12) active! 404 storm cleared & bridge locked! +250 PTS",
                3.2,
            );
        }

        if let Some(bx) = boss_hit_from_x {
            let mut defeated_now = false;
            if let Some(boss) = &mut self.level.boss {
                let hit_idx = boss.target_cluster as usize;
                boss.cluster_pods[hit_idx] = (boss.cluster_pods[hit_idx] + 2).min(5);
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
            self.add_score(300);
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

        if self.player.has_v2_image {
            self.player.has_v2_image = false;
            if !self.player.v2_weapon {
                for item in &mut self.level.interactables {
                    if matches!(item.kind, InteractableKind::V2Cartridge) {
                        item.active = true;
                    }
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

        self.reset_carried_items();
        self.restore_pod_suit();
        if self.level.ambush_bounds.is_some() {
            self.level.ambush_bounds = None;
            for item in &mut self.level.interactables {
                if let InteractableKind::AmbushTrigger { group, .. } = item.kind {
                    let any_alive = self
                        .level
                        .enemies
                        .iter()
                        .any(|e| e.active && e.ambush_group == Some(group));
                    if any_alive {
                        item.triggered = false;
                    }
                }
            }
        }
        self.player.pos = self.player.checkpoint;
        self.player.vel = Vec2::default();
        self.player.jump_z = 0.0;
        self.player.vel_z = 0.0;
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
