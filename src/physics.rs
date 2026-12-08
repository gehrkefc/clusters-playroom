use crate::audio::{AudioSynth, Sfx};
use crate::input::InputState;
use crate::types::{InteractableKind, LevelData, Particle, Player, Rect, TileKind, Vec2};

pub const FIXED_DT: f64 = 1.0 / 60.0;
const GRAVITY: f64 = 1480.0;
const MAX_FALL_SPEED: f64 = 840.0;
const MOVE_ACCEL: f64 = 2200.0;
const AIR_ACCEL: f64 = 1650.0;
const GROUND_FRICTION: f64 = 1950.0;
const MAX_RUN_SPEED: f64 = 265.0;
const MECH_RUN_SPEED: f64 = 325.0;
const JUMP_VEL: f64 = -545.0;
const MECH_JUMP_VEL: f64 = -635.0;
const SPRING_VEL: f64 = -760.0;
const COYOTE_TIME: f64 = 0.100;

pub fn collect_dynamic_solids(level: &LevelData) -> Vec<Rect> {
    let mut rects = Vec::new();
    for item in &level.interactables {
        match &item.kind {
            InteractableKind::KubeletGate
            | InteractableKind::ReplicaGate
            | InteractableKind::AmbushGate { .. }
            | InteractableKind::CoreGate
            | InteractableKind::SmashCrate { .. }
            | InteractableKind::LaserWall
            | InteractableKind::EtcdVaultGate => {
                if item.active {
                    rects.push(item.rect);
                }
            }
            InteractableKind::ShiftingPod { .. } => {
                rects.push(item.rect);
            }
            _ => {}
        }
    }

    // Service Totem ClusterIP light bridges connecting shifting pods in World 3
    if level.service_bridge_active {
        let mut pod_rects: Vec<Rect> = level
            .interactables
            .iter()
            .filter_map(|i| match i.kind {
                InteractableKind::ShiftingPod { .. } => Some(i.rect),
                _ => None,
            })
            .collect();
        pod_rects.sort_by(|a, b| a.x.partial_cmp(&b.x).unwrap_or(std::cmp::Ordering::Equal));
        for pair in pod_rects.windows(2) {
            let left = pair[0];
            let right = pair[1];
            let x1 = left.x + left.w;
            let x2 = right.x;
            if x2 > x1 {
                let y = (left.y + right.y) * 0.5;
                rects.push(Rect::new(x1 - 4.0, y, x2 - x1 + 8.0, 12.0));
            }
        }
        // Also anchor bridge slightly before first pod and after last pod
        if let Some(first) = pod_rects.first() {
            rects.push(Rect::new(first.x - 90.0, first.y, 94.0, 12.0));
        }
        if let Some(last) = pod_rects.last() {
            rects.push(Rect::new(last.x + last.w - 4.0, last.y, 94.0, 12.0));
        }
    }

    rects
}

pub fn step_player(
    player: &mut Player,
    level: &LevelData,
    input: &mut InputState,
    audio: &mut AudioSynth,
    particles: &mut Vec<Particle>,
) {
    let dt = FIXED_DT;
    player.anim_time += dt;
    if player.invuln_timer > 0.0 {
        player.invuln_timer = (player.invuln_timer - dt).max(0.0);
    }

    // Fiber-optic rail override (World 3)
    if player.on_rail {
        player.vel.x = 560.0;
        player.vel.y = 0.0;
        player.pos.x += player.vel.x * dt;
        player.facing = 1.0;
        spawn_particles(
            particles,
            Vec2::new(player.pos.x, player.pos.y + player.size.y),
            "#38BDF8",
            2,
            70.0,
        );
        if player.pos.x >= player.rail_end_x {
            player.on_rail = false;
            player.vel.x = 180.0;
            player.vel.y = -240.0;
        }
        record_history(player);
        return;
    }

    let was_grounded = player.grounded;
    let move_dir = (if input.right() { 1.0 } else { 0.0 }) - (if input.left() { 1.0 } else { 0.0 });
    // Horizontal acceleration
    let max_speed = if player.in_mech {
        MECH_RUN_SPEED
    } else {
        MAX_RUN_SPEED
    };
    let accel = if player.grounded { MOVE_ACCEL } else { AIR_ACCEL };

    if move_dir != 0.0 {
        player.facing = move_dir;
        player.vel.x += move_dir * accel * dt;
        player.vel.x = player.vel.x.clamp(-max_speed, max_speed);
    } else if player.grounded {
        let drop = GROUND_FRICTION * dt;
        if player.vel.x.abs() <= drop {
            player.vel.x = 0.0;
        } else {
            player.vel.x -= player.vel.x.signum() * drop;
        }
    } else {
        // Gentle air drag
        player.vel.x *= 0.985;
    }

    // Ground surface boosts (conveyor / speed pad)
    let mut surface_push = 0.0;
    if player.grounded {
        let feet = Rect::new(
            player.pos.x + 2.0,
            player.pos.y + player.size.y,
            player.size.x - 4.0,
            4.0,
        );
        for tile in &level.tiles {
            if feet.intersects(&tile.rect) {
                match tile.kind {
                    TileKind::Conveyor(spd) => surface_push = spd,
                    TileKind::SpeedPad(spd) => {
                        surface_push = spd;
                        player.vel.x = player.vel.x.max(spd);
                    }
                    _ => {}
                }
            }
        }
    }

    // Coyote time
    if player.grounded {
        player.coyote_timer = COYOTE_TIME;
    } else {
        player.coyote_timer = (player.coyote_timer - dt).max(0.0);
    }

    // Jump with coyote time + jump buffering
    if input.jump_buffered() && player.coyote_timer > 0.0 {
        player.vel.y = if player.in_mech {
            MECH_JUMP_VEL
        } else {
            JUMP_VEL
        };
        player.grounded = false;
        player.coyote_timer = 0.0;
        input.consume_jump_buffer();
        audio.play(Sfx::Jump);
        spawn_particles(
            particles,
            Vec2::new(
                player.pos.x + player.size.x * 0.5,
                player.pos.y + player.size.y,
            ),
            "#E2E8F0",
            5,
            85.0,
        );
    }

    // Variable jump height
    if input.jump_just_released() && player.vel.y < -155.0 {
        player.vel.y *= 0.52;
    }

    player.vel.y = (player.vel.y + GRAVITY * dt).min(MAX_FALL_SPEED);

    let dynamic_solids = collect_dynamic_solids(level);
    let (clamp_min_x, clamp_max_x) = match level.ambush_bounds {
        Some((min_x, max_x)) => (min_x, (max_x - player.size.x).max(min_x)),
        None => (0.0, (level.width - player.size.x).max(0.0)),
    };

    // Move & collide X
    player.pos.x += (player.vel.x + surface_push) * dt;
    player.pos.x = player.pos.x.clamp(clamp_min_x, clamp_max_x);
    let mut p_rect = player.rect();

    for tile in &level.tiles {
        if tile.is_solid_collision() && p_rect.intersects(&tile.rect) {
            if (player.vel.x + surface_push) > 0.0 {
                player.pos.x = tile.rect.x - player.size.x;
            } else if (player.vel.x + surface_push) < 0.0 {
                player.pos.x = tile.rect.x + tile.rect.w;
            }
            player.vel.x = 0.0;
            p_rect = player.rect();
        }
    }
    for rect in &dynamic_solids {
        if p_rect.intersects(rect) {
            if (player.vel.x + surface_push) > 0.0 {
                player.pos.x = rect.x - player.size.x;
            } else if (player.vel.x + surface_push) < 0.0 {
                player.pos.x = rect.x + rect.w;
            }
            player.vel.x = 0.0;
            p_rect = player.rect();
        }
    }

    // Move & collide Y
    let prev_bottom = player.pos.y + player.size.y;
    player.pos.y += player.vel.y * dt;
    player.grounded = false;
    let mut hit_spring = false;
    let mut p_rect = player.rect();

    for tile in &level.tiles {
        if tile.is_solid_collision() && p_rect.intersects(&tile.rect) {
            if player.vel.y > 0.0 {
                player.pos.y = tile.rect.y - player.size.y;
                if matches!(tile.kind, TileKind::Spring) {
                    hit_spring = true;
                } else {
                    player.vel.y = 0.0;
                    player.grounded = true;
                }
            } else if player.vel.y < 0.0 {
                player.pos.y = tile.rect.y + tile.rect.h;
                player.vel.y = 0.0;
            }
            p_rect = player.rect();
        } else if tile.kind == TileKind::OneWay
            && player.vel.y >= 0.0
            && prev_bottom <= tile.rect.y + 6.0
            && p_rect.intersects(&tile.rect)
        {
            player.pos.y = tile.rect.y - player.size.y;
            player.vel.y = 0.0;
            player.grounded = true;
            p_rect = player.rect();
        }
    }

    for rect in &dynamic_solids {
        if p_rect.intersects(rect) {
            if player.vel.y > 0.0 {
                player.pos.y = rect.y - player.size.y;
                player.vel.y = 0.0;
                player.grounded = true;
            } else if player.vel.y < 0.0 {
                player.pos.y = rect.y + rect.h;
                player.vel.y = 0.0;
            }
            p_rect = player.rect();
        }
    }

    if hit_spring {
        player.vel.y = SPRING_VEL;
        player.grounded = false;
        audio.play(Sfx::Spring);
        spawn_particles(
            particles,
            Vec2::new(
                player.pos.x + player.size.x * 0.5,
                player.pos.y + player.size.y,
            ),
            "#30BA78",
            8,
            130.0,
        );
    } else if !was_grounded && player.grounded {
        spawn_particles(
            particles,
            Vec2::new(
                player.pos.x + player.size.x * 0.5,
                player.pos.y + player.size.y,
            ),
            "#CBD5E1",
            4,
            60.0,
        );
    }

    record_history(player);
}

pub fn step_player_topdown(player: &mut Player, level: &LevelData, input: &InputState) {
    let dt = FIXED_DT;
    player.anim_time += dt;
    player.grounded = true;

    let mut dx: f64 =
        (if input.right() { 1.0 } else { 0.0 }) - (if input.left() { 1.0 } else { 0.0 });
    let mut dy: f64 = (if input.down() { 1.0 } else { 0.0 }) - (if input.up() { 1.0 } else { 0.0 });
    let len = (dx * dx + dy * dy).sqrt();
    if len > 0.0 {
        dx /= len;
        dy /= len;
    }

    let speed = 250.0;
    player.vel.x = dx * speed;
    player.vel.y = dy * speed;
    if dx.abs() > 0.05 {
        player.facing = dx.signum();
    }

    // Move X + AABB collide
    player.pos.x += player.vel.x * dt;
    player.pos.x = player
        .pos
        .x
        .clamp(0.0, (level.width - player.size.x).max(0.0));
    let mut p_rect = player.rect();
    for tile in &level.tiles {
        if tile.is_solid_collision() && p_rect.intersects(&tile.rect) {
            if player.vel.x > 0.0 {
                player.pos.x = tile.rect.x - player.size.x;
            } else if player.vel.x < 0.0 {
                player.pos.x = tile.rect.x + tile.rect.w;
            }
            p_rect = player.rect();
        }
    }

    // Move Y + AABB collide
    player.pos.y += player.vel.y * dt;
    player.pos.y = player
        .pos
        .y
        .clamp(0.0, (level.height - player.size.y).max(0.0));
    let mut p_rect = player.rect();
    for tile in &level.tiles {
        if tile.is_solid_collision() && p_rect.intersects(&tile.rect) {
            if player.vel.y > 0.0 {
                player.pos.y = tile.rect.y - player.size.y;
            } else if player.vel.y < 0.0 {
                player.pos.y = tile.rect.y + tile.rect.h;
            }
            p_rect = player.rect();
        }
    }
}

pub const BELT_MIN_Y: f64 = 278.0;
pub const BELT_MAX_Y: f64 = 496.0;

pub fn step_player_belt_scroller(
    player: &mut Player,
    level: &LevelData,
    input: &InputState,
    audio: &mut AudioSynth,
    particles: &mut Vec<Particle>,
) {
    let dt = FIXED_DT;
    player.anim_time += dt;
    if player.invuln_timer > 0.0 {
        player.invuln_timer = (player.invuln_timer - dt).max(0.0);
    }

    let mut dx: f64 =
        (if input.right() { 1.0 } else { 0.0 }) - (if input.left() { 1.0 } else { 0.0 });
    let mut dy: f64 = (if input.down() { 1.0 } else { 0.0 }) - (if input.up() { 1.0 } else { 0.0 });
    let len = (dx * dx + dy * dy).sqrt();
    if len > 0.0 {
        dx /= len;
        dy /= len;
    }

    let speed_x = 285.0;
    let speed_y = 205.0;
    player.vel.x = dx * speed_x;
    player.vel.y = dy * speed_y;
    if dx.abs() > 0.05 {
        player.facing = dx.signum();
    }

    // Spacebar jumps vertically above the subway aisle floor (Final Fight Z-axis)
    if input.space_just_pressed() && player.jump_z <= 0.0 {
        player.vel_z = 520.0;
        audio.play(Sfx::Jump);
        spawn_particles(
            particles,
            Vec2::new(
                player.pos.x + player.size.x * 0.5,
                player.pos.y + player.size.y,
            ),
            "#E2E8F0",
            5,
            85.0,
        );
    }
    if player.jump_z > 0.0 || player.vel_z > 0.0 {
        player.jump_z += player.vel_z * dt;
        player.vel_z -= GRAVITY * dt;
        if player.jump_z <= 0.0 {
            player.jump_z = 0.0;
            player.vel_z = 0.0;
            spawn_particles(
                particles,
                Vec2::new(
                    player.pos.x + player.size.x * 0.5,
                    player.pos.y + player.size.y,
                ),
                "#CBD5E1",
                4,
                60.0,
            );
        }
    }
    player.grounded = player.jump_z <= 0.0;

    let dynamic_solids = collect_dynamic_solids(level);
    let (clamp_min_x, clamp_max_x) = match level.ambush_bounds {
        Some((min_x, max_x)) => (min_x, (max_x - player.size.x).max(min_x)),
        None => (0.0, (level.width - player.size.x).max(0.0)),
    };

    // Move X + collide against train walls & gates/crates
    player.pos.x = (player.pos.x + player.vel.x * dt).clamp(clamp_min_x, clamp_max_x);
    let mut p_rect = player.rect();
    for tile in &level.tiles {
        if tile.is_solid_collision() && p_rect.intersects(&tile.rect) {
            if player.vel.x > 0.0 {
                player.pos.x = tile.rect.x - player.size.x;
            } else if player.vel.x < 0.0 {
                player.pos.x = tile.rect.x + tile.rect.w;
            }
            p_rect = player.rect();
        }
    }
    for rect in &dynamic_solids {
        if p_rect.intersects(rect) {
            if player.vel.x > 0.0 {
                player.pos.x = rect.x - player.size.x;
            } else if player.vel.x < 0.0 {
                player.pos.x = rect.x + rect.w;
            }
            p_rect = player.rect();
        }
    }

    // Move Y (belt-scroller depth lane inside train aisle)
    player.pos.y = (player.pos.y + player.vel.y * dt).clamp(BELT_MIN_Y, BELT_MAX_Y);
    let mut p_rect = player.rect();
    for tile in &level.tiles {
        if tile.is_solid_collision() && p_rect.intersects(&tile.rect) {
            if player.vel.y > 0.0 {
                player.pos.y = tile.rect.y - player.size.y;
            } else if player.vel.y < 0.0 {
                player.pos.y = tile.rect.y + tile.rect.h;
            }
            p_rect = player.rect();
        }
    }
    for rect in &dynamic_solids {
        if p_rect.intersects(rect) {
            if player.vel.y > 0.0 {
                player.pos.y = rect.y - player.size.y;
            } else if player.vel.y < 0.0 {
                player.pos.y = rect.y + rect.h;
            }
            p_rect = player.rect();
        }
    }

    record_history(player);
}

fn record_history(player: &mut Player) {
    player.history.push((player.pos, player.facing));
    if player.history.len() > 96 {
        player.history.remove(0);
    }
}

pub fn spawn_particles(
    particles: &mut Vec<Particle>,
    origin: Vec2,
    color: &str,
    count: usize,
    speed: f64,
) {
    for i in 0..count {
        let angle = (i as f64 / count.max(1) as f64) * std::f64::consts::TAU + (origin.x * 0.13);
        let mag = speed * (0.45 + ((i * 37 % 10) as f64) * 0.06);
        particles.push(Particle {
            pos: origin,
            vel: Vec2::new(angle.cos() * mag, angle.sin() * mag - 45.0),
            life: 0.42,
            max_life: 0.42,
            color: color.to_string(),
            size: 3.0 + (i % 3) as f64,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::AudioSynth;
    use crate::input::InputState;
    use crate::types::{LevelData, Player, Tile};

    fn arena() -> LevelData {
        LevelData {
            id: "t".into(),
            name: "t".into(),
            subtitle: "t".into(),
            theme: "t".into(),
            is_top_down: false,
            is_belt_scroller: false,
            width: 800.0,
            height: 540.0,
            spawn: Vec2::new(0.0, 0.0),
            tiles: vec![Tile::solid(0.0, 500.0, 800.0, 40.0)],
            enemies: vec![],
            interactables: vec![],
            intro_tooltip: None,
            service_bridge_active: false,
            rolling_wave_x: None,
            rolling_done: false,
            pv_keys_stored: [false, false],
            ambush_bounds: None,
            go_banner_timer: 0.0,
            boss: None,
        }
    }

    #[test]
    fn belt_scroller_moves_up_down_and_jumps_z() {
        let mut level = arena();
        level.is_belt_scroller = true;
        level.tiles.clear();
        let mut audio = AudioSynth::new();
        let mut particles = Vec::new();

        let mut p = Player::new(Vec2::new(100.0, 380.0));
        let mut input = InputState::new();
        input.on_key_down("KeyW");
        input.on_key_down("Space");
        step_player_belt_scroller(&mut p, &level, &input, &mut audio, &mut particles);
        assert!(p.pos.y < 380.0, "W moves up the subway aisle");
        assert!(p.jump_z > 0.0, "Space launches vertically into jump_z");
    }

    #[test]
    fn ambush_bounds_clamp_player_inside_arena() {
        let mut level = arena();
        level.ambush_bounds = Some((200.0, 420.0));
        let mut audio = AudioSynth::new();
        let mut particles = Vec::new();

        let mut p = Player::new(Vec2::new(400.0, 460.0));
        p.grounded = true;
        let mut input = InputState::new();
        input.on_key_down("KeyD");
        for _ in 0..10 {
            step_player(&mut p, &level, &mut input, &mut audio, &mut particles);
            input.end_frame();
        }
        assert!(p.pos.x <= 420.0 - p.size.x + 1e-6);
        assert!(p.pos.x >= 200.0);
    }
}
