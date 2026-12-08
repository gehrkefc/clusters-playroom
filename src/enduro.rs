use crate::audio::{AudioSynth, Sfx};
use crate::input::InputState;

pub const ENDURO_VIEW_RANGE: f64 = 420.0;
pub const ENDURO_PLAYER_MIN_X: f64 = -1.08;
pub const ENDURO_PLAYER_MAX_X: f64 = 1.08;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TargetKind {
    PodIp,
    IngressVan,
    BossRig,
}

#[derive(Clone, Debug)]
pub struct EnduroTarget {
    #[allow(dead_code)]
    pub id: usize,
    pub label: String,
    pub kind: TargetKind,
    pub x: f64,
    pub d: f64,
    pub speed: f64,
    pub progress: f64,
    pub fixed: bool,
    pub boss_stage: u8, // 0..3 for BossRig
    pub swerve_phase: f64,
    pub swerve_amp: f64,
    pub swerve_freq: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ConfigKind {
    Port8080,
    Tls443,
    IngressRoute,
}

impl ConfigKind {
    pub fn index(self) -> usize {
        match self {
            Self::Port8080 => 0,
            Self::Tls443 => 1,
            Self::IngressRoute => 2,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Port8080 => "PORT 8080",
            Self::Tls443 => "TLS 443",
            Self::IngressRoute => "ROUTE /api",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HazardKind {
    Cone404,
    HoleDeadIp,
    OilSlick503,
    BossBarrel502,
    NitroStrip,
    HpOilTank,
    ConfigPickup(ConfigKind),
    KubeCoin,
    HelmRelic,
}

#[derive(Clone, Debug)]
pub struct EnduroShot {
    pub x: f64,
    pub d: f64,
    pub speed: f64,
    pub z: f64,
    pub vz: f64,
    pub bounces: u8,
    pub kind: ConfigKind,
    pub active: bool,
}

#[derive(Clone, Debug)]
pub struct EnduroObstacle {
    pub kind: HazardKind,
    pub x: f64,
    pub d: f64,
    pub speed: f64,
    pub active: bool,
    pub warning_timer: f64,
}

#[derive(Clone, Debug)]
pub struct EnduroState {
    pub active: bool,
    pub sector: u8, // 1 = ClusterIP Pods, 2 = Ingress Vans, 3 = 502 Boss, 4 = Finish Sprint
    pub checkpoint_sector: u8,
    pub distance: f64,
    pub speed: f64,
    pub player_x: f64,
    pub steer_lean: i8, // -1 left, 0 straight, 1 right
    pub ttl: f64,
    pub curve: f64,
    pub nitro_timer: f64,
    pub oil_spin_timer: f64,
    pub hit_invuln: f64,
    pub wrench_pulse_timer: f64,
    pub wrench_side: i8, // -1 left, 1 right, 0 none
    pub active_target_idx: Option<usize>,
    pub held_config: Option<ConfigKind>,
    pub boss_configs_done: [bool; 3],
    pub boss_dodge_cd: f64,
    pub boss_hit_flash: f64,
    pub config_respawn_timer: f64,
    pub config_spawn_seed: usize,
    pub shots: Vec<EnduroShot>,
    pub targets: Vec<EnduroTarget>,
    pub obstacles: Vec<EnduroObstacle>,
    pub next_spawn_d: f64,
    pub boss_throw_timer: f64,
    pub finish_d: Option<f64>,
    pub helm_spawned: bool,
    pub helm_collected: bool,
    pub modal_shown: [bool; 3],
    pub cfg_modal_shown: [bool; 3],
    pub finished: bool,
}

pub struct EnduroStepEvents {
    pub modal_to_open: Option<&'static str>,
    pub tooltip: Option<(String, f64)>,
    pub score_gain: u32,
    pub coin_gain: u32,
    pub helm_collected: bool,
    pub damage_taken: u8,
    pub heal_amount: u8,
    pub timeout: bool,
    pub victory: bool,
}

impl Default for EnduroState {
    fn default() -> Self {
        Self::new()
    }
}

impl EnduroState {
    pub fn new() -> Self {
        let mut st = Self {
            active: false,
            sector: 1,
            checkpoint_sector: 1,
            distance: 0.0,
            speed: 130.0,
            player_x: 0.0,
            steer_lean: 0,
            ttl: 72.0,
            curve: 0.0,
            nitro_timer: 0.0,
            oil_spin_timer: 0.0,
            hit_invuln: 0.0,
            wrench_pulse_timer: 0.0,
            wrench_side: 0,
            active_target_idx: None,
            held_config: None,
            boss_configs_done: [false; 3],
            boss_dodge_cd: 0.0,
            boss_hit_flash: 0.0,
            config_respawn_timer: 1.0,
            config_spawn_seed: 1,
            shots: Vec::new(),
            targets: Vec::new(),
            obstacles: Vec::new(),
            next_spawn_d: 260.0,
            boss_throw_timer: 1.4,
            finish_d: None,
            helm_spawned: false,
            helm_collected: false,
            modal_shown: [false; 3],
            cfg_modal_shown: [false; 3],
            finished: false,
        };
        st.setup_sector(1);
        st
    }

    pub fn start_fresh(&mut self) {
        *self = Self::new();
        self.active = true;
    }

    pub fn reset_to_checkpoint(&mut self) {
        let cp = self.checkpoint_sector.clamp(1, 3);
        self.setup_sector(cp);
    }

    pub fn setup_sector(&mut self, sector: u8) {
        self.sector = sector;
        self.checkpoint_sector = sector;
        self.speed = 155.0;
        self.player_x = 0.0;
        self.steer_lean = 0;
        self.nitro_timer = 0.0;
        self.oil_spin_timer = 0.0;
        self.hit_invuln = 0.0;
        self.wrench_pulse_timer = 0.0;
        self.wrench_side = 0;
        self.active_target_idx = None;
        self.held_config = None;
        self.boss_configs_done = [false; 3];
        self.boss_dodge_cd = 0.0;
        self.boss_hit_flash = 0.0;
        self.config_respawn_timer = 1.0;
        self.shots.clear();
        self.obstacles.clear();
        self.finish_d = None;
        self.finished = false;
        self.ttl = match sector {
            1 => 80.0,
            2 => 70.0,
            _ => 75.0,
        };
        self.next_spawn_d = self.distance + 300.0;
        self.boss_throw_timer = 1.6;

        match sector {
            1 => {
                self.targets = vec![
                    EnduroTarget {
                        id: 1,
                        label: "Pod 10.244.1.4".to_string(),
                        kind: TargetKind::PodIp,
                        x: -0.58,
                        d: self.distance + 175.0,
                        speed: 175.0,
                        progress: 0.0,
                        fixed: false,
                        boss_stage: 0,
                        swerve_phase: 0.0,
                        swerve_amp: 0.68,
                        swerve_freq: 1.55,
                    },
                    EnduroTarget {
                        id: 2,
                        label: "Pod 10.244.1.9".to_string(),
                        kind: TargetKind::PodIp,
                        x: 0.62,
                        d: self.distance + 320.0,
                        speed: 185.0,
                        progress: 0.0,
                        fixed: false,
                        boss_stage: 0,
                        swerve_phase: 1.8,
                        swerve_amp: 0.72,
                        swerve_freq: 1.75,
                    },
                    EnduroTarget {
                        id: 3,
                        label: "Pod 10.244.2.7".to_string(),
                        kind: TargetKind::PodIp,
                        x: 0.0,
                        d: self.distance + 470.0,
                        speed: 195.0,
                        progress: 0.0,
                        fixed: false,
                        boss_stage: 0,
                        swerve_phase: 3.1,
                        swerve_amp: 0.78,
                        swerve_freq: 1.9,
                    },
                ];
            }
            2 => {
                self.targets = vec![
                    EnduroTarget {
                        id: 4,
                        label: "Ingress /api Van".to_string(),
                        kind: TargetKind::IngressVan,
                        x: -0.64,
                        d: self.distance + 190.0,
                        speed: 215.0,
                        progress: 0.0,
                        fixed: false,
                        boss_stage: 0,
                        swerve_phase: 0.4,
                        swerve_amp: 0.65,
                        swerve_freq: 1.85,
                    },
                    EnduroTarget {
                        id: 5,
                        label: "Ingress /web Van".to_string(),
                        kind: TargetKind::IngressVan,
                        x: 0.64,
                        d: self.distance + 350.0,
                        speed: 225.0,
                        progress: 0.0,
                        fixed: false,
                        boss_stage: 0,
                        swerve_phase: 2.2,
                        swerve_amp: 0.74,
                        swerve_freq: 2.05,
                    },
                ];
            }
            _ => {
                self.targets = vec![EnduroTarget {
                    id: 6,
                    label: "BAD PROXY (502)".to_string(),
                    kind: TargetKind::BossRig,
                    x: 0.0,
                    d: self.distance + 210.0,
                    speed: 225.0,
                    progress: 0.0,
                    fixed: false,
                    boss_stage: 0,
                    swerve_phase: 0.0,
                    swerve_amp: 0.66,
                    swerve_freq: 1.35,
                }];
            }
        }
    }

    pub fn tick(
        &mut self,
        dt: f64,
        input: &InputState,
        pulse_pressed: bool,
        audio: &mut AudioSynth,
    ) -> EnduroStepEvents {
        let mut ev = EnduroStepEvents {
            modal_to_open: None,
            tooltip: None,
            score_gain: 0,
            coin_gain: 0,
            helm_collected: false,
            damage_taken: 0,
            heal_amount: 0,
            timeout: false,
            victory: false,
        };

        if !self.active || self.finished {
            return ev;
        }

        // Trigger sector story modals cleanly once per sector
        if self.sector == 1 && !self.modal_shown[0] {
            self.modal_shown[0] = true;
            ev.modal_to_open = Some("ingress_service");
            return ev;
        }
        if self.sector == 2 && !self.modal_shown[1] {
            self.modal_shown[1] = true;
            ev.modal_to_open = Some("ingress_routing");
            return ev;
        }
        if self.sector == 3 && !self.modal_shown[2] {
            self.modal_shown[2] = true;
            ev.modal_to_open = Some("ingress_boss");
            return ev;
        }

        // TTL clock countdown (504 Gateway Timeout)
        self.ttl = (self.ttl - dt).max(0.0);
        if self.ttl <= 0.0 {
            audio.play(Sfx::Hurt);
            ev.timeout = true;
            ev.tooltip = Some((
                "504 Gateway Timeout! Restarting Sector Checkpoint...".to_string(),
                2.8,
            ));
            return ev;
        }

        if self.nitro_timer > 0.0 {
            self.nitro_timer = (self.nitro_timer - dt).max(0.0);
        }
        if self.oil_spin_timer > 0.0 {
            self.oil_spin_timer = (self.oil_spin_timer - dt).max(0.0);
        }
        if self.hit_invuln > 0.0 {
            self.hit_invuln = (self.hit_invuln - dt).max(0.0);
        }
        if self.wrench_pulse_timer > 0.0 {
            self.wrench_pulse_timer = (self.wrench_pulse_timer - dt).max(0.0);
        }
        if self.boss_dodge_cd > 0.0 {
            self.boss_dodge_cd = (self.boss_dodge_cd - dt).max(0.0);
        }
        if self.boss_hit_flash > 0.0 {
            self.boss_hit_flash = (self.boss_hit_flash - dt).max(0.0);
        }
        if pulse_pressed {
            self.wrench_pulse_timer = 0.24;
            if self.sector == 3 {
                if let Some(cfg) = self.held_config.take() {
                    self.shots.push(EnduroShot {
                        x: self.player_x,
                        d: self.distance + 18.0,
                        speed: self.speed + 265.0,
                        z: 28.0,
                        vz: 135.0,
                        bounces: 0,
                        kind: cfg,
                        active: true,
                    });
                    audio.play(Sfx::LaserBeam);
                }
            }
        }

        // Throttle & Braking
        let max_spd = if self.nitro_timer > 0.0 {
            345.0
        } else if self.oil_spin_timer > 0.0 {
            160.0
        } else {
            285.0
        };
        if input.up() {
            self.speed = (self.speed + 235.0 * dt).min(max_spd);
        } else if input.down() {
            self.speed = (self.speed - 290.0 * dt).max(95.0);
        } else {
            let cruise = if self.nitro_timer > 0.0 { 300.0 } else { 195.0 };
            if self.speed < cruise {
                self.speed = (self.speed + 95.0 * dt).min(cruise);
            } else {
                self.speed = (self.speed - 70.0 * dt).max(cruise);
            }
        }

        // Road curvature & Steering (Top Gear 3000 pull!)
        self.curve = (self.distance * 0.0042).sin() * 0.65 + (self.distance * 0.011).cos() * 0.3;
        let steer_dir =
            (if input.right() { 1.0 } else { 0.0 }) - (if input.left() { 1.0 } else { 0.0 });
        self.steer_lean = if steer_dir < -0.1 {
            -1
        } else if steer_dir > 0.1 {
            1
        } else {
            0
        };

        let steer_speed = if self.oil_spin_timer > 0.0 { 0.95 } else { 1.95 };
        let oil_wobble = if self.oil_spin_timer > 0.0 {
            (self.distance * 0.12).sin() * 1.15
        } else {
            0.0
        };
        let curve_pull = -self.curve * (self.speed / 285.0) * 0.34;
        self.player_x = (self.player_x + (steer_dir * steer_speed + curve_pull + oil_wobble) * dt)
            .clamp(ENDURO_PLAYER_MIN_X, ENDURO_PLAYER_MAX_X);

        self.distance += self.speed * dt;

        // Spawn upcoming highway obstacles (spaced cleanly so the player can weave & draft!)
        while self.next_spawn_d < self.distance + ENDURO_VIEW_RANGE + 80.0
            && self.finish_d.is_none()
        {
            self.spawn_road_pattern(self.next_spawn_d);
            self.next_spawn_d += match self.sector {
                1 => 260.0,
                2 => 235.0,
                _ => 310.0,
            };
        }

        // Boss throws single barrels/cones & spawns collectible K8s Configs on random cooldowns!
        if self.sector == 3 {
            self.boss_throw_timer -= dt;
            if self.boss_throw_timer <= 0.0 {
                if let Some(boss) = self.targets.first() {
                    if !boss.fixed {
                        let enraged = boss.boss_stage >= 2;
                        self.boss_throw_timer = if enraged { 1.15 } else { 1.45 };
                        let lanes = [-0.68_f64, 0.0, 0.68];
                        let drop_idx = ((self.distance * 0.13) as usize) % 3;
                        let kind = if drop_idx % 2 == 0 {
                            HazardKind::BossBarrel502
                        } else {
                            HazardKind::Cone404
                        };
                        self.obstacles.push(EnduroObstacle {
                            kind,
                            x: lanes[drop_idx],
                            d: boss.d - 8.0,
                            speed: if enraged { -50.0 } else { -25.0 },
                            active: true,
                            warning_timer: 0.0,
                        });
                    }
                }
            }

            let boss_alive = self.targets.first().is_some_and(|b| !b.fixed);
            let pickup_on_road = self
                .obstacles
                .iter()
                .any(|o| o.active && matches!(o.kind, HazardKind::ConfigPickup(_)));
            if boss_alive
                && self.held_config.is_none()
                && !pickup_on_road
                && self.shots.is_empty()
            {
                self.config_respawn_timer -= dt;
                if self.config_respawn_timer <= 0.0 {
                    let next_cfg = if !self.boss_configs_done[0] {
                        ConfigKind::Port8080
                    } else if !self.boss_configs_done[1] {
                        ConfigKind::Tls443
                    } else {
                        ConfigKind::IngressRoute
                    };
                    self.config_spawn_seed = self.config_spawn_seed.wrapping_add(1);
                    let lanes = [-0.68_f64, 0.0, 0.68];
                    let lane_idx = (self.config_spawn_seed * 5 + (self.distance as usize)) % 3;
                    self.obstacles.push(EnduroObstacle {
                        kind: HazardKind::ConfigPickup(next_cfg),
                        x: lanes[lane_idx],
                        d: self.distance + ENDURO_VIEW_RANGE * 0.85,
                        speed: 0.0,
                        active: true,
                        warning_timer: 0.0,
                    });
                    // Random-feeling respawn window if player misses grabbing it (1.5s .. 3.4s)
                    let jitter = ((self.distance * 0.37) as usize + self.config_spawn_seed * 7) % 20;
                    self.config_respawn_timer = 1.5 + (jitter as f64) * 0.1;
                }
            }
        }

        // Update Obstacles & Collisions
        for obs in &mut self.obstacles {
            if !obs.active {
                continue;
            }
            if obs.warning_timer > 0.0 {
                obs.warning_timer = (obs.warning_timer - dt).max(0.0);
            }
            obs.d += obs.speed * dt;
            let rel_z = (obs.d - self.distance) / ENDURO_VIEW_RANGE;
            if rel_z < -0.12 {
                obs.active = false;
                continue;
            }
            if rel_z <= 0.045 && rel_z >= -0.045 {
                let dx = (self.player_x - obs.x).abs();
                match obs.kind {
                    HazardKind::NitroStrip if dx < 0.34 => {
                        obs.active = false;
                        self.nitro_timer = 2.2;
                        self.speed = self.speed.max(325.0);
                        audio.play(Sfx::Spring);
                        ev.tooltip = Some(("ClusterIP NITRO! 340 km/h!".to_string(), 1.5));
                    }
                    HazardKind::HpOilTank if dx < 0.34 => {
                        obs.active = false;
                        ev.heal_amount = ev.heal_amount.saturating_add(25);
                        ev.score_gain += 50;
                        audio.play(Sfx::PodEnter);
                        ev.tooltip = Some(("HP Oil Tank! +25 HP restored!".to_string(), 1.8));
                    }
                    HazardKind::ConfigPickup(cfg) if dx < 0.38 => {
                        obs.active = false;
                        self.held_config = Some(cfg);
                        audio.play(Sfx::Collect);
                        let c_idx = cfg.index();
                        if !self.cfg_modal_shown[c_idx] {
                            self.cfg_modal_shown[c_idx] = true;
                            ev.modal_to_open = Some(match cfg {
                                ConfigKind::Port8080 => "boss_cfg_port",
                                ConfigKind::Tls443 => "boss_cfg_tls",
                                ConfigKind::IngressRoute => "boss_cfg_route",
                            });
                        }
                        ev.tooltip = Some((
                            format!(
                                "Grabbed [{}]! Aim at Boss & press [F/Space] to THROW!",
                                cfg.label()
                            ),
                            2.4,
                        ));
                    }
                    HazardKind::KubeCoin if dx < 0.32 => {
                        obs.active = false;
                        ev.coin_gain += 1;
                        ev.score_gain += 50;
                        audio.play(Sfx::Collect);
                    }
                    HazardKind::HelmRelic if dx < 0.36 => {
                        obs.active = false;
                        self.helm_collected = true;
                        ev.helm_collected = true;
                        ev.score_gain += 500;
                        audio.play(Sfx::Win);
                        ev.tooltip = Some((
                            "Artifact Found: The Helm Ship's Wheel! +500 PTS".to_string(),
                            3.0,
                        ));
                    }
                    HazardKind::OilSlick503 if dx < 0.24 => {
                        obs.active = false;
                        self.oil_spin_timer = 1.0;
                        audio.play(Sfx::PodBreak);
                        ev.tooltip =
                            Some(("503 Oil Slick! Steering wobbling — hold the wheel!".to_string(), 1.8));
                    }
                    HazardKind::HoleDeadIp
                        if obs.warning_timer <= 0.0 && dx < 0.21 && self.hit_invuln <= 0.0 =>
                    {
                        obs.active = false;
                        self.hit_invuln = 1.0;
                        self.speed = (self.speed * 0.68).max(115.0);
                        audio.play(Sfx::Hurt);
                        ev.damage_taken = ev.damage_taken.max(20);
                        ev.tooltip = Some((
                            "Dead Pod IP Hole! -20 HP (Keep dodging!)".to_string(),
                            1.8,
                        ));
                    }
                    HazardKind::Cone404 | HazardKind::BossBarrel502
                        if dx < 0.20 && self.hit_invuln <= 0.0 =>
                    {
                        obs.active = false;
                        self.hit_invuln = 1.0;
                        self.speed = (self.speed * 0.68).max(115.0);
                        audio.play(Sfx::Hurt);
                        ev.damage_taken = ev.damage_taken.max(20);
                        ev.tooltip = Some((
                            "Hit highway hazard! -20 HP".to_string(),
                            1.8,
                        ));
                    }
                    _ => {}
                }
            }
        }
        self.obstacles.retain(|o| o.active);

        // Update Crazy Targets & Check Mechanic Geeko Side-by-Side Tether + Pulse!
        let mut best_target: Option<(usize, i8)> = None;
        let mut newly_fixed: Option<String> = None;
        let mut boss_stage_broken = false;

        for (idx, t) in self.targets.iter_mut().enumerate() {
            t.swerve_phase += dt * t.swerve_freq;
            if !t.fixed {
                let desired_x = (t.swerve_phase.sin() * t.swerve_amp).clamp(-0.78, 0.78);
                let step = desired_x - t.x;
                t.x += step.clamp(-1.45 * dt, 1.45 * dt);
            } else if t.kind == TargetKind::BossRig {
                // Repaired Happy 200 OK Boss cruises steadily ahead on the shoulder!
                t.x += (0.0 - t.x) * (2.5 * dt);
                t.d = (self.distance + 135.0).max(t.d);
            } else {
                // Bound 200 OK pods cruise neatly out on the shoulder lane!
                let escort_x = if idx % 2 == 0 { -0.88 } else { 0.88 };
                t.x += (escort_x - t.x) * (3.0 * dt);
            }

            t.d += t.speed * dt;
            // Keep active targets within an exciting chase window
            if !t.fixed {
                let min_d = self.distance - 18.0;
                let max_d = self.distance + 310.0;
                if t.d < min_d {
                    t.d = min_d;
                } else if t.d > max_d {
                    t.d = max_d;
                }
            }

            let rel_z = (t.d - self.distance) / ENDURO_VIEW_RANGE;
            let dx = t.x - self.player_x;

            // Bumper scrape check against another car -> -20 HP & gentle nudge, no instant wipeout!
            if rel_z.abs() < 0.036 && dx.abs() < 0.20 && self.hit_invuln <= 0.0 {
                self.hit_invuln = 1.0;
                self.speed = (self.speed * 0.72).max(115.0);
                let nudge = if self.player_x < t.x { -0.26 } else { 0.26 };
                self.player_x =
                    (self.player_x + nudge).clamp(ENDURO_PLAYER_MIN_X, ENDURO_PLAYER_MAX_X);
                audio.play(Sfx::Hurt);
                ev.damage_taken = ev.damage_taken.max(20);
                ev.tooltip = Some((
                    format!("Scraped {}! -20 HP (Pull alongside, don't rear-end!)", t.label),
                    2.0,
                ));
            }

            // Mechanic Geeko Drafting Sweet-Spot (Sectors 1 & 2 only; Sector 3 uses Grab & Throw!)
            if !t.fixed && t.kind != TargetKind::BossRig {
                let in_range = rel_z >= -0.07 && rel_z <= 0.17 && dx.abs() >= 0.20 && dx.abs() <= 0.92;
                if in_range {
                    let side = if dx < 0.0 { -1 } else { 1 };
                    if best_target.is_none() {
                        best_target = Some((idx, side));
                    }
                    if pulse_pressed {
                        self.wrench_pulse_timer = 0.24;
                        let gain = match t.kind {
                            TargetKind::PodIp => 16.5,
                            TargetKind::IngressVan => 14.5,
                            TargetKind::BossRig => 12.5,
                        };
                        t.progress = (t.progress + gain).min(100.0);
                        ev.score_gain += 15;
                        audio.play(Sfx::Switch);
                        if t.progress >= 100.0 {
                            t.fixed = true;
                            t.progress = 100.0;
                            newly_fixed = Some(t.label.clone());
                            ev.score_gain += 250;
                            audio.play(Sfx::Win);
                        }
                    }
                } else if t.progress > 0.0 {
                    // Gentle decay when Pilot drifts out of range
                    t.progress = (t.progress - 4.5 * dt).max(0.0);
                }
            }
        }

        // Update Bouncing Config Projectiles + Boss Evasive Deviation!
        if self.sector == 3 && !self.shots.is_empty() {
            let mut boss_hit_cfg: Option<ConfigKind> = None;
            let mut dodge_dir: Option<f64> = None;
            let boss_pos = self
                .targets
                .first()
                .filter(|b| !b.fixed)
                .map(|b| (b.x, b.d));

            for shot in &mut self.shots {
                if !shot.active {
                    continue;
                }
                shot.d += shot.speed * dt;
                // Gravity + asphalt bounce physics ("kicando na pista")
                shot.vz -= 720.0 * dt;
                shot.z += shot.vz * dt;
                let mut just_bounced = false;
                if shot.z <= 0.0 {
                    shot.z = 0.0;
                    shot.vz = (-shot.vz * 0.76).clamp(115.0, 210.0);
                    shot.bounces = shot.bounces.saturating_add(1);
                    just_bounced = true;
                    audio.play(Sfx::Switch);
                }

                if let Some((bx, bd)) = boss_pos {
                    let dist_to_boss = bd - shot.d;
                    // Boss sees the config bounce/approach and swerves out of the lane!
                    if ((just_bounced && dist_to_boss > 14.0 && dist_to_boss < 185.0)
                        || (dist_to_boss > 16.0 && dist_to_boss < 115.0))
                        && (shot.x - bx).abs() < 0.44
                        && self.boss_dodge_cd <= 0.0
                    {
                        self.boss_dodge_cd = 1.45;
                        dodge_dir = Some(if bx >= 0.0 { -0.76 } else { 0.76 });
                    }
                    if (shot.d - bd).abs() < 26.0 && (shot.x - bx).abs() < 0.36 {
                        shot.active = false;
                        boss_hit_cfg = Some(shot.kind);
                        continue;
                    }
                    if shot.d > bd + 65.0 {
                        shot.active = false;
                        let jitter = ((self.distance * 0.43) as usize + self.config_spawn_seed * 5) % 19;
                        self.config_respawn_timer = 1.4 + (jitter as f64) * 0.1;
                        ev.tooltip = Some((
                            "Boss dodged the bouncing config! Grab it again when it respawns!"
                                .to_string(),
                            2.2,
                        ));
                    }
                } else if shot.d > self.distance + ENDURO_VIEW_RANGE {
                    shot.active = false;
                }
            }
            self.shots.retain(|s| s.active);

            if let Some(target_x) = dodge_dir {
                if let Some(boss) = self.targets.first_mut() {
                    let shift = (target_x - boss.x).clamp(-0.62, 0.62);
                    boss.x = (boss.x + shift * 0.72).clamp(-0.78, 0.78);
                    boss.swerve_phase = if boss.x >= 0.0 { 1.1 } else { -1.1 };
                }
            }

            if let Some(cfg) = boss_hit_cfg {
                self.boss_configs_done[cfg.index()] = true;
                self.boss_hit_flash = 0.72;
                let done_cnt = self.boss_configs_done.iter().filter(|&&b| b).count() as u8;
                ev.score_gain += 300;
                if let Some(boss) = self.targets.first_mut() {
                    boss.boss_stage = done_cnt;
                    if done_cnt >= 3 {
                        boss.fixed = true;
                        boss.label = "200 OK PROXY (HAPPY!)".to_string();
                        boss.progress = 100.0;
                        boss.speed = self.speed.max(220.0);
                        boss.d = (self.distance + 135.0).max(boss.d);
                        ev.score_gain += 600;
                        audio.play(Sfx::Win);
                        newly_fixed = Some("200 OK Proxy".to_string());
                    } else {
                        boss_stage_broken = true;
                        boss.swerve_freq += 0.25;
                        audio.play(Sfx::PodBreak);
                    }
                }
                let jitter = ((self.distance * 0.29) as usize) % 14;
                self.config_respawn_timer = 1.1 + (jitter as f64) * 0.1;
            }
        }

        if let Some((idx, side)) = best_target {
            self.active_target_idx = Some(idx);
            self.wrench_side = side;
        } else {
            self.active_target_idx = None;
            self.wrench_side = 0;
        }

        if boss_stage_broken {
            let stage_name = match self.targets[0].boss_stage {
                1 => "Fixed service.port (80->8080)! Now renew expired TLS 443 Cert!",
                _ => "Mounted valid TLS 443 Secret! Now flush corrupt Ingress route!",
            };
            ev.tooltip = Some((stage_name.to_string(), 2.6));
        } else if let Some(lbl) = newly_fixed {
            ev.tooltip = Some((format!("{lbl} patched -> 200 OK!"), 2.4));
        }

        // Check Sector Progression
        let all_fixed = self.targets.iter().all(|t| t.fixed);
        if all_fixed {
            match self.sector {
                1 => {
                    self.ttl = (self.ttl + 15.0).min(85.0);
                    self.setup_sector(2);
                    if !self.helm_spawned {
                        self.helm_spawned = true;
                        self.obstacles.push(EnduroObstacle {
                            kind: HazardKind::HelmRelic,
                            x: 0.0,
                            d: self.distance + 260.0,
                            speed: 0.0,
                            active: true,
                            warning_timer: 0.0,
                        });
                    }
                    ev.tooltip = Some((
                        "ClusterIP (10.96.4.12) Bound! +15s TTL -> Ingress Sector!".to_string(),
                        2.8,
                    ));
                }
                2 => {
                    self.ttl = (self.ttl + 15.0).min(85.0);
                    self.setup_sector(3);
                    ev.tooltip = Some((
                        "Ingress Routes Wired (/api & /web)! +15s TTL -> Boss Chase!".to_string(),
                        2.8,
                    ));
                }
                3 => {
                    self.sector = 4;
                    self.finish_d = Some(self.distance + 240.0);
                    ev.tooltip = Some((
                        "502 Edge Proxy Healed (200 OK)! Race through the Finish Arch!".to_string(),
                        3.0,
                    ));
                }
                _ => {}
            }
        }

        if let Some(fd) = self.finish_d {
            if self.distance >= fd {
                self.finished = true;
                ev.victory = true;
                ev.score_gain += 1000;
                ev.coin_gain += 5;
                audio.play(Sfx::Win);
            }
        }

        ev
    }

    fn spawn_road_pattern(&mut self, spawn_d: f64) {
        let seed = ((spawn_d * 0.07) as usize).wrapping_mul(17);
        let lanes = [-0.68_f64, 0.0, 0.68];
        let pat = seed % 5;
        match pat {
            0 => {
                // Single 404 Cone + Coin in adjacent lane
                let c_lane = lanes[seed % 3];
                let coin_lane = lanes[(seed + 1) % 3];
                self.obstacles.push(EnduroObstacle {
                    kind: HazardKind::Cone404,
                    x: c_lane,
                    d: spawn_d,
                    speed: 0.0,
                    active: true,
                    warning_timer: 0.0,
                });
                self.obstacles.push(EnduroObstacle {
                    kind: HazardKind::KubeCoin,
                    x: coin_lane,
                    d: spawn_d,
                    speed: 0.0,
                    active: true,
                    warning_timer: 0.0,
                });
            }
            1 => {
                // Pothole / Dead Pod IP crack (with warning flash!)
                let h_lane = lanes[(seed / 2) % 3];
                self.obstacles.push(EnduroObstacle {
                    kind: HazardKind::HoleDeadIp,
                    x: h_lane,
                    d: spawn_d,
                    speed: 0.0,
                    active: true,
                    warning_timer: 0.45,
                });
            }
            2 => {
                // Thinking chicane: 1 Cone + 1 Oil Slick (only in Sector 2+)
                if self.sector >= 2 {
                    let c_lane = lanes[seed % 3];
                    let o_lane = lanes[(seed + 1) % 3];
                    self.obstacles.push(EnduroObstacle {
                        kind: HazardKind::Cone404,
                        x: c_lane,
                        d: spawn_d,
                        speed: 0.0,
                        active: true,
                        warning_timer: 0.0,
                    });
                    self.obstacles.push(EnduroObstacle {
                        kind: HazardKind::OilSlick503,
                        x: o_lane,
                        d: spawn_d + 28.0,
                        speed: 0.0,
                        active: true,
                        warning_timer: 0.0,
                    });
                } else {
                    self.obstacles.push(EnduroObstacle {
                        kind: HazardKind::OilSlick503,
                        x: lanes[seed % 3],
                        d: spawn_d,
                        speed: 0.0,
                        active: true,
                        warning_timer: 0.0,
                    });
                }
            }
            3 => {
                // ClusterIP Nitro Strip + HP Oil Tank in side lane!
                let n_lane = lanes[seed % 3];
                let hp_lane = lanes[(seed + 1) % 3];
                self.obstacles.push(EnduroObstacle {
                    kind: HazardKind::NitroStrip,
                    x: n_lane,
                    d: spawn_d,
                    speed: 0.0,
                    active: true,
                    warning_timer: 0.0,
                });
                self.obstacles.push(EnduroObstacle {
                    kind: HazardKind::HpOilTank,
                    x: hp_lane,
                    d: spawn_d + 24.0,
                    speed: 0.0,
                    active: true,
                    warning_timer: 0.0,
                });
            }
            _ => {
                // Single Cone in one lane + occasional HP Oil Tank in opposite lane
                self.obstacles.push(EnduroObstacle {
                    kind: HazardKind::Cone404,
                    x: lanes[(seed + 2) % 3],
                    d: spawn_d,
                    speed: 0.0,
                    active: true,
                    warning_timer: 0.0,
                });
                if seed % 2 == 0 {
                    self.obstacles.push(EnduroObstacle {
                        kind: HazardKind::HpOilTank,
                        x: lanes[seed % 3],
                        d: spawn_d + 16.0,
                        speed: 0.0,
                        active: true,
                        warning_timer: 0.0,
                    });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mechanic_pulse_fixes_pod_when_drafting_and_decays_when_far() {
        let mut st = EnduroState::new();
        st.active = true;
        st.modal_shown = [true, true, true];
        let mut audio = AudioSynth::new();
        let input = InputState::new();

        // Place Pod 1 directly beside player
        st.targets[0].d = st.distance + 20.0;
        st.targets[0].x = -0.5;
        st.player_x = 0.0;

        let ev = st.tick(1.0 / 60.0, &input, true, &mut audio);
        assert!(st.targets[0].progress >= 10.0, "pulse should raise bar");
        assert_eq!(ev.damage_taken, 0);

        // Move far away and tick -> bar decays
        let before = st.targets[0].progress;
        st.player_x = 1.0;
        st.targets[0].x = -0.8;
        st.tick(0.5, &input, false, &mut audio);
        assert!(st.targets[0].progress < before, "bar should decay when out of range");
    }

    #[test]
    fn hitting_cone_reduces_hp_without_instant_wipeout() {
        let mut st = EnduroState::new();
        st.active = true;
        st.modal_shown = [true, true, true];
        let mut audio = AudioSynth::new();
        let input = InputState::new();

        st.obstacles.push(EnduroObstacle {
            kind: HazardKind::Cone404,
            x: 0.0,
            d: st.distance + 2.0,
            speed: 0.0,
            active: true,
            warning_timer: 0.0,
        });
        let ev = st.tick(1.0 / 60.0, &input, false, &mut audio);
        assert_eq!(ev.damage_taken, 20, "cone hit should reduce HP by 20");
        assert!(!ev.timeout, "cone hit should not cause instant wipeout");
    }

    #[test]
    fn throwing_all_three_configs_makes_boss_happy() {
        let mut st = EnduroState::new();
        st.active = true;
        st.modal_shown = [true, true, true];
        st.setup_sector(3);
        let mut audio = AudioSynth::new();
        let input = InputState::new();

        for cfg in [
            ConfigKind::Port8080,
            ConfigKind::Tls443,
            ConfigKind::IngressRoute,
        ] {
            st.held_config = Some(cfg);
            st.boss_dodge_cd = 1.0; // prevent dodge during direct hit check
            st.player_x = st.targets[0].x;
            st.tick(1.0 / 60.0, &input, true, &mut audio);
            assert!(!st.shots.is_empty(), "pressing pulse should throw held config");
            // Advance projectile until it reaches Boss
            for _ in 0..80 {
                st.shots.iter_mut().for_each(|s| s.x = st.targets[0].x);
                st.tick(1.0 / 60.0, &input, false, &mut audio);
                if st.boss_configs_done[cfg.index()] {
                    break;
                }
            }
            assert!(st.boss_configs_done[cfg.index()]);
        }
        assert!(st.targets[0].fixed, "boss becomes happy after all 3 configs land");
    }

    #[test]
    fn thrown_config_bounces_on_road_and_boss_dodges() {
        let mut st = EnduroState::new();
        st.active = true;
        st.modal_shown = [true, true, true];
        st.setup_sector(3);
        let mut audio = AudioSynth::new();
        let input = InputState::new();

        st.held_config = Some(ConfigKind::Port8080);
        st.targets[0].x = 0.0;
        st.player_x = 0.0;
        st.tick(1.0 / 60.0, &input, true, &mut audio);
        assert_eq!(st.shots.len(), 1);

        let mut saw_bounce = false;
        let mut saw_dodge = false;
        let initial_boss_x = st.targets[0].x;
        for _ in 0..70 {
            st.tick(1.0 / 60.0, &input, false, &mut audio);
            if st.shots.iter().any(|s| s.bounces > 0) {
                saw_bounce = true;
            }
            if (st.targets[0].x - initial_boss_x).abs() > 0.25 {
                saw_dodge = true;
            }
        }
        assert!(saw_bounce, "thrown config should bounce on the road");
        assert!(saw_dodge, "boss should swerve away from the bouncing config");
    }
}
