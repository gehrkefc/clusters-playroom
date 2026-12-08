use std::collections::{HashMap, HashSet};
use web_sys::{CanvasRenderingContext2d, HtmlImageElement};

use crate::enduro::{EnduroState, HazardKind, TargetKind, ENDURO_VIEW_RANGE};
use crate::physics::collect_dynamic_solids;
use crate::types::{
    CloneBot, CrateReward, Enemy, EnemyKind, InteractableKind, LevelData, Particle, Player,
    Projectile, Rect, TileKind, Vec2, CANVAS_H, CANVAS_W,
};

fn get_ready_img<'a>(
    assets: &'a HashMap<String, HtmlImageElement>,
    key: &str,
) -> Option<&'a HtmlImageElement> {
    assets
        .get(key)
        .filter(|img| img.complete() && img.natural_width() > 0)
}

#[allow(clippy::too_many_arguments)]
fn draw_sprite_frame(
    ctx: &CanvasRenderingContext2d,
    img: &HtmlImageElement,
    sx: f64,
    sy: f64,
    sw: f64,
    sh: f64,
    dx: f64,
    dy: f64,
    dw: f64,
    dh: f64,
    flip_x: bool,
) {
    ctx.save();
    if flip_x {
        let _ = ctx.translate(dx + dw, dy);
        let _ = ctx.scale(-1.0, 1.0);
        let _ = ctx.draw_image_with_html_image_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
            img, sx, sy, sw, sh, 0.0, 0.0, dw, dh,
        );
    } else {
        let _ = ctx.draw_image_with_html_image_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
            img, sx, sy, sw, sh, dx, dy, dw, dh,
        );
    }
    ctx.restore();
}

#[allow(clippy::too_many_arguments)]
pub fn render_scene(
    ctx: &CanvasRenderingContext2d,
    level: &LevelData,
    player: &Player,
    clones: &[CloneBot],
    particles: &[Particle],
    projectiles: &[Projectile],
    enduro: &EnduroState,
    completed: &HashSet<String>,
    assets: &HashMap<String, HtmlImageElement>,
    cam: Vec2,
    scale_x: f64,
    scale_y: f64,
    score: u32,
    coins: u32,
    time: f64,
) {
    let _ = ctx.set_transform(scale_x, 0.0, 0.0, scale_y, 0.0, 0.0);
    ctx.set_image_smoothing_enabled(true);

    if enduro.active {
        render_enduro_scene(ctx, enduro, player, assets, score, coins, time);
        return;
    }

    // 1. Sky & Parallax Background (or Top-Down Plaza Void)
    if level.is_top_down {
        ctx.set_fill_style_str("#061311");
        ctx.fill_rect(0.0, 0.0, CANVAS_W, CANVAS_H);
    } else {
        draw_background(ctx, &level.theme, assets, cam, time);
    }

    ctx.save();
    let _ = ctx.translate(-cam.x, -cam.y);

    // 1b. Top-Down Control Plane Plaza Floor & Living Kubernetes Architecture
    if level.is_top_down {
        draw_topdown_plaza_floor(ctx, level, completed, assets, time);
    }

    // 2. Service Light Bridge (behind player)
    if level.service_bridge_active {
        draw_service_bridge(ctx, level, time);
    }

    // 3. Tiles (invisible collision walls in top-down Astro-Bot walkway Plaza)
    if !level.is_top_down {
        for tile in &level.tiles {
            if tile.rect.x + tile.rect.w < cam.x - 40.0 || tile.rect.x > cam.x + CANVAS_W + 40.0 {
                continue;
            }
            draw_tile(
                ctx,
                &tile.rect,
                tile.kind,
                tile.label.as_deref(),
                assets,
                time,
            );
        }
    }

    // 4. Rolling update vertical scan wave (World 2)
    if let Some(wave_x) = level.rolling_wave_x {
        if let Some(wave_img) = get_ready_img(assets, "fx_rolling_wave") {
            let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                wave_img,
                wave_x - 32.0,
                0.0,
                64.0,
                level.height,
            );
        } else {
            ctx.set_fill_style_str("rgba(48, 186, 120, 0.22)");
            ctx.fill_rect(wave_x - 18.0, 0.0, 36.0, level.height);
            ctx.set_stroke_style_str("#30BA78");
            ctx.set_line_width(3.0);
            ctx.begin_path();
            ctx.move_to(wave_x, 0.0);
            ctx.line_to(wave_x, level.height);
            ctx.stroke();
        }
        draw_tag(ctx, wave_x - 42.0, 56.0, "ROLLOUT app:v2", "#6EE7B7");
    }

    // 5. Boss Arena Cluster Islands & Beams (World 5) or Subway Overlord (World 2)
    if let Some(boss) = &level.boss {
        draw_boss_and_clusters(ctx, boss, assets, time);
    }

    // 6. Interactables & ground shadows
    for item in &level.interactables {
        if item.rect.x + item.rect.w < cam.x - 80.0 || item.rect.x > cam.x + CANVAS_W + 80.0 {
            continue;
        }
        if !level.is_top_down && item.active {
            if matches!(
                item.kind,
                InteractableKind::LatestImageOrb { .. }
                    | InteractableKind::EnvConfigChip { .. }
                    | InteractableKind::ContainerBattery
                    | InteractableKind::Artifact { .. }
                    | InteractableKind::KubeCoin
                    | InteractableKind::Npc { .. }
                    | InteractableKind::PodStation
                    | InteractableKind::V2Cartridge
                    | InteractableKind::SmashCrate { .. }
                    | InteractableKind::EngineTemplateSlot
            ) {
                if level.is_belt_scroller {
                    draw_floor_ellipse(
                        ctx,
                        item.rect.x + item.rect.w * 0.5,
                        item.rect.y + item.rect.h,
                        item.rect.w * 0.52,
                    );
                } else {
                    draw_ground_shadow(
                        ctx,
                        level,
                        item.rect.x + item.rect.w * 0.5,
                        item.rect.y + item.rect.h,
                        item.rect.w * 0.55,
                    );
                }
            }
        }
        draw_interactable(ctx, item, player, completed, assets, time);
    }

    // 7. Enemies & ground shadows (Y-sorted in belt-scroller mode!)
    let mut enemy_indices: Vec<usize> = (0..level.enemies.len())
        .filter(|&i| level.enemies[i].active)
        .collect();
    if level.is_belt_scroller {
        enemy_indices.sort_by(|&a, &b| {
            level.enemies[a]
                .pos
                .y
                .partial_cmp(&level.enemies[b].pos.y)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
    }
    for idx in enemy_indices {
        let enemy = &level.enemies[idx];
        if level.is_belt_scroller {
            draw_floor_ellipse(
                ctx,
                enemy.pos.x + enemy.size.x * 0.5,
                enemy.pos.y + enemy.size.y,
                enemy.size.x * 0.52,
            );
        } else if !level.is_top_down {
            draw_ground_shadow(
                ctx,
                level,
                enemy.pos.x + enemy.size.x * 0.5,
                enemy.pos.y + enemy.size.y,
                enemy.size.x * 0.58,
            );
        }
        draw_enemy(ctx, enemy, assets, time);
    }

    // 7b. Laser / RAM Patch Projectiles (using sprite particles!)
    for proj in projectiles {
        if !proj.active {
            continue;
        }
        let frame = if proj.is_v2 || proj.is_ally { 0.0 } else { 3.0 };
        if let Some(p_img) = get_ready_img(assets, "fx_particles") {
            draw_sprite_frame(
                ctx,
                p_img,
                frame * 64.0,
                0.0,
                64.0,
                64.0,
                proj.pos.x - 6.0,
                proj.pos.y - 8.0,
                26.0,
                24.0,
                false,
            );
        } else {
            ctx.set_fill_style_str(if proj.is_v2 || proj.is_ally { "#30BA78" } else { "#38BDF8" });
            ctx.fill_rect(proj.pos.x, proj.pos.y, proj.size.x, proj.size.y);
        }
        if proj.is_v2 && !proj.is_ally {
            draw_tag(ctx, proj.pos.x - 4.0, proj.pos.y - 6.0, "v2!", "#6EE7B7");
        } else if !proj.is_ally && level.id == "pod-springs" {
            draw_tag(ctx, proj.pos.x - 6.0, proj.pos.y - 6.0, "+32Mi", "#6EE7B7");
        }
    }

    // 8. ReplicaSet Clones (World 2)
    for clone in clones {
        if clone.alive {
            if level.is_belt_scroller {
                draw_floor_ellipse(ctx, clone.pos.x + 14.0, clone.pos.y + 30.0, 14.0);
            } else if !level.is_top_down {
                draw_ground_shadow(ctx, level, clone.pos.x + 14.0, clone.pos.y + 30.0, 14.0);
            }
        }
        draw_clone(ctx, clone, player.v2_weapon, assets, time);
    }

    // 9. Player (Geeko + Cowboy Hat / Pod / Mech) & ground shadow
    if level.is_top_down || level.is_belt_scroller {
        let shadow_scale = (1.0 - (player.jump_z / 160.0)).clamp(0.45, 1.0);
        draw_floor_ellipse(
            ctx,
            player.pos.x + player.size.x * 0.5,
            player.pos.y + player.size.y + 1.0,
            16.0 * shadow_scale,
        );
    } else {
        draw_ground_shadow(
            ctx,
            level,
            player.pos.x + player.size.x * 0.5,
            player.pos.y + player.size.y,
            16.0,
        );
    }
    if level.is_belt_scroller && player.jump_z > 0.0 {
        let mut airborne = player.clone();
        airborne.pos.y -= player.jump_z;
        airborne.grounded = false;
        draw_geeko(ctx, &airborne, assets, time);
    } else {
        draw_geeko(ctx, player, assets, time);
    }

    // 10. Particles
    for p in particles {
        let alpha = (p.life / p.max_life).clamp(0.0, 1.0);
        ctx.set_global_alpha(alpha);
        if let Some(p_img) = get_ready_img(assets, "fx_particles") {
            let frame = if p.color == "#38BDF8" {
                3.0
            } else if p.color == "#EF4444" || p.color == "#F59E0B" {
                2.0
            } else if p.color == "#CBD5E1" || p.color == "#E2E8F0" {
                1.0
            } else {
                0.0
            };
            let sz = p.size * 3.2;
            draw_sprite_frame(
                ctx,
                p_img,
                frame * 64.0,
                0.0,
                64.0,
                64.0,
                p.pos.x - sz * 0.5,
                p.pos.y - sz * 0.5,
                sz,
                sz,
                false,
            );
        } else {
            ctx.set_fill_style_str(&p.color);
            ctx.fill_rect(
                p.pos.x - p.size * 0.5,
                p.pos.y - p.size * 0.5,
                p.size,
                p.size,
            );
        }
    }
    ctx.set_global_alpha(1.0);

    // Keep collect_dynamic_solids referenced for any debug overlays
    let _ = collect_dynamic_solids;

    ctx.restore();

    // 11. Screen-space Street Fighter Arcade HUD (HP Bar, 3 Lives, Score, Coins, Boss VS Bar)
    draw_arcade_hud(ctx, level, player, clones, assets, score, coins, time);

    // 12. Final Fight flashing "GO ->" banner after ambush unlock
    if level.go_banner_timer > 0.0 && ((time * 10.0).sin() > -0.2) {
        let gx = CANVAS_W - 145.0;
        let gy = 98.0;
        ctx.save();
        let _ = ctx.translate(gx, gy);
        ctx.set_fill_style_str("rgba(0, 0, 0, 0.45)");
        arrow_path(ctx, 2.0, 2.0);
        ctx.fill();
        ctx.set_fill_style_str("#FACC15");
        arrow_path(ctx, 0.0, 0.0);
        ctx.fill();
        ctx.set_stroke_style_str("#1C1917");
        ctx.set_line_width(3.0);
        ctx.stroke();
        ctx.set_font("bold 16px 'Press Start 2P', 'Courier New', monospace");
        ctx.set_fill_style_str("#0F172A");
        let _ = ctx.fill_text("GO", -22.0, 6.0);
        ctx.restore();
    }
}

fn draw_background(
    ctx: &CanvasRenderingContext2d,
    theme: &str,
    assets: &HashMap<String, HtmlImageElement>,
    cam: Vec2,
    time: f64,
) {
    let bg_key = match theme {
        "control-plane-plaza" => "bg_plaza",
        "pod-springs" => "bg_world1_pod_springs",
        "deployment-speedway" => "bg_world2_deployment_speedway",
        "ingress-highway" => "bg_world3_ingress_highway",
        "persistent-caverns" => "bg_world4_persistent_caverns",
        "rancher-frontier" => "bg_world5_rancher_frontier",
        _ => "bg_world1_pod_springs",
    };

    if let Some(bg_img) = get_ready_img(assets, bg_key) {
        let parallax = if theme == "deployment-speedway" {
            0.85
        } else {
            0.25
        };
        let offset = (cam.x * parallax).rem_euclid(CANVAS_W);
        let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
            bg_img, -offset, 0.0, CANVAS_W, CANVAS_H,
        );
        if offset > 0.5 {
            let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                bg_img,
                CANVAS_W - offset,
                0.0,
                CANVAS_W,
                CANVAS_H,
            );
        }
        return;
    }

    let (top_color, bot_color, accent) = match theme {
        "pod-springs" => ("#071E1B", "#0C322C", "#30BA78"),
        "deployment-speedway" => ("#0A1024", "#111C3D", "#38BDF8"),
        "ingress-highway" => ("#090D1F", "#171433", "#0075A8"),
        "persistent-caverns" => ("#100D1E", "#1E1633", "#A855F7"),
        "rancher-frontier" => ("#0B1628", "#0F293A", "#30BA78"),
        _ => ("#0C2320", "#0F172A", "#30BA78"),
    };

    ctx.set_fill_style_str(top_color);
    ctx.fill_rect(0.0, 0.0, CANVAS_W, CANVAS_H * 0.55);
    ctx.set_fill_style_str(bot_color);
    ctx.fill_rect(0.0, CANVAS_H * 0.55, CANVAS_W, CANVAS_H * 0.45);

    // Parallax subtle grid lines
    ctx.set_stroke_style_str("rgba(255,255,255,0.04)");
    ctx.set_line_width(1.0);
    let grid_offset = -(cam.x * 0.2) % 64.0;
    for i in 0..18 {
        let x = grid_offset + i as f64 * 64.0;
        ctx.begin_path();
        ctx.move_to(x, 0.0);
        ctx.line_to(x, CANVAS_H);
        ctx.stroke();
    }
    for j in 0..10 {
        let y = j as f64 * 64.0;
        ctx.begin_path();
        ctx.move_to(0.0, y);
        ctx.line_to(CANVAS_W, y);
        ctx.stroke();
    }

    // Parallax background silhouettes (nodes / towers / crystals)
    let para_x = -(cam.x * 0.32) % 240.0;
    for i in -1_i32..6 {
        let bx = para_x + i as f64 * 240.0;
        let bh = 110.0 + ((i.abs() * 47) % 90) as f64;
        ctx.set_fill_style_str("rgba(15, 23, 42, 0.55)");
        ctx.fill_rect(bx + 20.0, CANVAS_H - bh, 140.0, bh);
        ctx.set_stroke_style_str(accent);
        ctx.set_global_alpha(0.16);
        ctx.stroke_rect(bx + 20.0, CANVAS_H - bh, 140.0, bh);
        // Blinking status LED
        let pulse = ((time * 2.5 + i as f64).sin() * 0.5 + 0.5) * 0.45;
        ctx.set_global_alpha(pulse);
        ctx.set_fill_style_str(accent);
        ctx.fill_rect(bx + 32.0, CANVAS_H - bh + 12.0, 10.0, 6.0);
        ctx.set_global_alpha(1.0);
    }
}

fn draw_floor_ellipse(ctx: &CanvasRenderingContext2d, cx: f64, bottom_y: f64, rx: f64) {
    ctx.set_fill_style_str("rgba(0, 0, 0, 0.45)");
    ctx.begin_path();
    let _ = ctx.ellipse(cx, bottom_y, rx.max(6.0), 5.5, 0.0, 0.0, std::f64::consts::TAU);
    ctx.fill();
}

fn draw_tiled_rect(
    ctx: &CanvasRenderingContext2d,
    img: &HtmlImageElement,
    tile_idx: f64,
    r: &Rect,
    tile_size: f64,
    src_h: f64,
) {
    let sx = tile_idx * 128.0;
    let mut y = 0.0;
    while y < r.h {
        let dh = (r.h - y).min(tile_size);
        let sh = (dh / tile_size) * src_h;
        let mut x = 0.0;
        while x < r.w {
            let dw = (r.w - x).min(tile_size);
            let sw = (dw / tile_size) * 128.0;
            let _ = ctx
                .draw_image_with_html_image_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
                    img,
                    sx,
                    0.0,
                    sw,
                    sh,
                    r.x + x,
                    r.y + y,
                    dw,
                    dh,
                );
            x += tile_size;
        }
        y += tile_size;
    }
}

fn draw_tile(
    ctx: &CanvasRenderingContext2d,
    r: &Rect,
    kind: TileKind,
    label: Option<&str>,
    assets: &HashMap<String, HtmlImageElement>,
    time: f64,
) {
    let tileset = get_ready_img(assets, "tiles_world");
    if matches!(
        kind,
        TileKind::Solid | TileKind::OneWay | TileKind::V1Platform | TileKind::V2Platform
    ) {
        ctx.set_fill_style_str("rgba(0, 0, 0, 0.22)");
        let sh_h = if kind == TileKind::OneWay && r.h < 30.0 {
            14.0
        } else {
            r.h
        };
        ctx.fill_rect(r.x + 3.0, r.y + 5.0, r.w, sh_h);
    }
    match kind {
        TileKind::Solid => {
            if let Some(ts) = tileset {
                let top_h = r.h.min(36.0);
                draw_tiled_rect(ctx, ts, 0.0, &Rect::new(r.x, r.y, r.w, top_h), 36.0, 128.0);
                if r.h > 36.0 {
                    draw_tiled_rect(
                        ctx,
                        ts,
                        1.0,
                        &Rect::new(r.x, r.y + 36.0, r.w, r.h - 36.0),
                        36.0,
                        128.0,
                    );
                }
                // Crisp lightweight metallic edge trim
                ctx.set_fill_style_str("rgba(110, 231, 183, 0.35)");
                ctx.fill_rect(r.x, r.y, r.w, 2.5);
            } else {
                ctx.set_fill_style_str("#1E293B");
                ctx.fill_rect(r.x, r.y, r.w, r.h);
                ctx.set_fill_style_str("#334155");
                ctx.fill_rect(r.x, r.y, r.w, 6.0);
                ctx.set_stroke_style_str("#475569");
                ctx.set_line_width(1.5);
                ctx.stroke_rect(r.x, r.y, r.w, r.h);
            }
        }
        TileKind::OneWay if r.h >= 30.0 => {
            if let Some(ts) = tileset {
                let top_h = r.h.min(36.0);
                draw_tiled_rect(ctx, ts, 0.0, &Rect::new(r.x, r.y, r.w, top_h), 36.0, 128.0);
                ctx.set_fill_style_str("rgba(110, 231, 183, 0.35)");
                ctx.fill_rect(r.x, r.y, r.w, 2.5);
            } else {
                ctx.set_fill_style_str("#1E293B");
                ctx.fill_rect(r.x, r.y, r.w, r.h);
                ctx.set_fill_style_str("#334155");
                ctx.fill_rect(r.x, r.y, r.w, 6.0);
                ctx.set_stroke_style_str("#475569");
                ctx.set_line_width(1.5);
                ctx.stroke_rect(r.x, r.y, r.w, r.h);
            }
        }
        TileKind::OneWay => {
            if let Some(ts) = tileset {
                draw_tiled_rect(ctx, ts, 2.0, &Rect::new(r.x, r.y, r.w, 18.0), 48.0, 48.0);
            } else {
                ctx.set_fill_style_str("#0075A8");
                ctx.fill_rect(r.x, r.y, r.w, 8.0);
                ctx.set_fill_style_str("#38BDF8");
                ctx.fill_rect(r.x, r.y, r.w, 3.0);
            }
        }
        TileKind::Spring => {
            let bounce = (time * 6.0).sin().abs() * 3.0;
            if let Some(sp_img) = get_ready_img(assets, "spring_jumper") {
                let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                    sp_img,
                    r.x - 4.0,
                    r.y - 16.0 - bounce,
                    r.w + 8.0,
                    r.h + 18.0 + bounce,
                );
            } else {
                ctx.set_fill_style_str("#0F172A");
                ctx.fill_rect(r.x, r.y + 8.0, r.w, r.h - 8.0);
                ctx.set_fill_style_str("#30BA78");
                ctx.fill_rect(r.x + 2.0, r.y - bounce, r.w - 4.0, 10.0);
                ctx.set_fill_style_str("#6EE7B7");
                ctx.fill_rect(r.x + 6.0, r.y - bounce + 2.0, r.w - 12.0, 3.0);
            }
        }
        TileKind::Conveyor(spd) => {
            ctx.set_fill_style_str("#1E293B");
            ctx.fill_rect(r.x, r.y, r.w, r.h);
            ctx.set_fill_style_str("#38BDF8");
            ctx.fill_rect(r.x, r.y, r.w, 6.0);
            let dir = if spd >= 0.0 { 1.0 } else { -1.0 };
            let shift = (time * 60.0 * dir).rem_euclid(24.0);
            ctx.set_fill_style_str("#0F172A");
            let mut x = r.x + shift;
            while x < r.x + r.w - 6.0 {
                ctx.fill_rect(x, r.y + 1.0, 6.0, 4.0);
                x += 24.0;
            }
        }
        TileKind::SpeedPad(_) => {
            ctx.set_fill_style_str("#0F172A");
            ctx.fill_rect(r.x, r.y, r.w, r.h);
            ctx.set_fill_style_str("#F59E0B");
            ctx.fill_rect(r.x, r.y, r.w, 6.0);
        }
        TileKind::V1Platform => {
            if let Some(ts) = tileset {
                draw_tiled_rect(ctx, ts, 3.0, r, 48.0, 128.0);
            } else {
                ctx.set_fill_style_str("#0075A8");
                ctx.fill_rect(r.x, r.y, r.w, r.h);
                ctx.set_stroke_style_str("#38BDF8");
                ctx.set_line_width(2.0);
                ctx.stroke_rect(r.x, r.y, r.w, r.h);
            }
            // Subway railcar windows & steel wheels
            ctx.set_fill_style_str("#BAE6FD");
            let mut wx = r.x + 28.0;
            while wx < r.x + r.w - 22.0 {
                ctx.fill_rect(wx, r.y + 8.0, 16.0, 10.0);
                wx += 24.0;
            }
            ctx.set_fill_style_str("#0F172A");
            for wheel_x in [r.x + 22.0, r.x + r.w - 22.0] {
                ctx.begin_path();
                let _ = ctx.arc(wheel_x, r.y + r.h + 4.0, 7.0, 0.0, std::f64::consts::TAU);
                ctx.fill();
            }
            draw_tag(ctx, r.x + 6.0, r.y + 14.0, "v1", "#E0F2FE");
        }
        TileKind::V2Platform => {
            if let Some(ts) = tileset {
                draw_tiled_rect(ctx, ts, 4.0, r, 48.0, 128.0);
            } else {
                ctx.set_fill_style_str("#166534");
                ctx.fill_rect(r.x, r.y, r.w, r.h);
                ctx.set_stroke_style_str("#30BA78");
                ctx.set_line_width(2.0);
                ctx.stroke_rect(r.x, r.y, r.w, r.h);
            }
            ctx.set_fill_style_str("#A7F3D0");
            let mut wx = r.x + 28.0;
            while wx < r.x + r.w - 22.0 {
                ctx.fill_rect(wx, r.y + 8.0, 16.0, 10.0);
                wx += 24.0;
            }
            ctx.set_fill_style_str("#0F172A");
            for wheel_x in [r.x + 22.0, r.x + r.w - 22.0] {
                ctx.begin_path();
                let _ = ctx.arc(wheel_x, r.y + r.h + 4.0, 7.0, 0.0, std::f64::consts::TAU);
                ctx.fill();
            }
            draw_tag(ctx, r.x + 6.0, r.y + 14.0, "v2", "#DCFCE7");
        }
        TileKind::ToxicGas => {
            if let Some(fog_img) = get_ready_img(assets, "fx_toxic_fog") {
                ctx.save();
                ctx.begin_path();
                ctx.rect(r.x, r.y, r.w, r.h);
                ctx.clip();
                let tile_w = 256.0;
                let shift1 = (time * 28.0).rem_euclid(tile_w);
                let shift2 = (time * 17.0).rem_euclid(tile_w);
                let mut x = r.x - shift1;
                while x < r.x + r.w {
                    ctx.set_global_alpha(0.88);
                    let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                        fog_img, x, r.y, tile_w, r.h,
                    );
                    x += tile_w;
                }
                let mut x2 = r.x - shift2;
                while x2 < r.x + r.w {
                    ctx.set_global_alpha(0.45);
                    let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                        fog_img,
                        x2,
                        r.y + (time * 2.5).sin() * 2.0,
                        tile_w,
                        r.h,
                    );
                    x2 += tile_w;
                }
                ctx.set_global_alpha(1.0);
                ctx.restore();
            } else {
                let pulse = 0.35 + (time * 3.0 + r.x * 0.02).sin() * 0.1;
                ctx.set_fill_style_str(&format!("rgba(168, 85, 247, {pulse:.2})"));
                ctx.fill_rect(r.x, r.y, r.w, r.h);
                ctx.set_stroke_style_str("rgba(192, 132, 252, 0.7)");
                ctx.stroke_rect(r.x, r.y, r.w, r.h);
            }
        }
        TileKind::Hazard => {
            if let Some(spikes) = get_ready_img(assets, "fx_hazard_spikes") {
                let tile_w = (r.h * 2.0).max(48.0).min(128.0);
                let mut x = 0.0;
                while x < r.w {
                    let dw = (r.w - x).min(tile_w);
                    let sw = (dw / tile_w) * 256.0;
                    let _ = ctx
                        .draw_image_with_html_image_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
                            spikes,
                            0.0,
                            0.0,
                            sw,
                            128.0,
                            r.x + x,
                            r.y - 6.0,
                            dw,
                            r.h + 6.0,
                        );
                    x += tile_w;
                }
            } else {
                ctx.set_fill_style_str("#EF4444");
                let count = (r.w / 14.0).max(1.0) as usize;
                let sw = r.w / count as f64;
                for i in 0..count {
                    let sx = r.x + i as f64 * sw;
                    ctx.begin_path();
                    ctx.move_to(sx, r.y + r.h);
                    ctx.line_to(sx + sw * 0.5, r.y);
                    ctx.line_to(sx + sw, r.y + r.h);
                    ctx.close_path();
                    ctx.fill();
                }
            }
        }
    }
    if let Some(txt) = label {
        draw_tag(ctx, r.x + 8.0, r.y + r.h - 6.0, txt, "#CBD5E1");
    }
}

fn draw_ground_shadow(
    ctx: &CanvasRenderingContext2d,
    level: &LevelData,
    cx: f64,
    bottom_y: f64,
    base_rx: f64,
) {
    let mut best_y: Option<f64> = None;
    for tile in &level.tiles {
        let is_surface = matches!(
            tile.kind,
            TileKind::Solid
                | TileKind::OneWay
                | TileKind::V1Platform
                | TileKind::V2Platform
                | TileKind::Spring
                | TileKind::Conveyor(_)
                | TileKind::SpeedPad(_)
        );
        if is_surface
            && cx >= tile.rect.x - 4.0
            && cx <= tile.rect.x + tile.rect.w + 4.0
            && tile.rect.y >= bottom_y - 4.0
        {
            if best_y.map_or(true, |by| tile.rect.y < by) {
                best_y = Some(tile.rect.y);
            }
        }
    }
    let Some(ground_y) = best_y else {
        return;
    };
    let dist = (ground_y - bottom_y).max(0.0);
    if dist > 190.0 {
        return;
    }
    let factor = 1.0 - (dist / 190.0);
    let rx = (base_rx * (0.45 + 0.55 * factor)).max(5.0);
    let alpha = 0.45 * factor;
    ctx.set_fill_style_str(&format!("rgba(0, 0, 0, {alpha:.2})"));
    ctx.begin_path();
    let _ = ctx.ellipse(cx, ground_y + 1.5, rx, 4.5, 0.0, 0.0, std::f64::consts::TAU);
    ctx.fill();
}

fn draw_service_bridge(ctx: &CanvasRenderingContext2d, level: &LevelData, time: f64) {
    let mut pod_rects: Vec<Rect> = level
        .interactables
        .iter()
        .filter_map(|i| match i.kind {
            InteractableKind::ShiftingPod { .. } => Some(i.rect),
            _ => None,
        })
        .collect();
    pod_rects.sort_by(|a, b| a.x.partial_cmp(&b.x).unwrap_or(std::cmp::Ordering::Equal));
    let alpha = 0.65 + (time * 6.0).sin() * 0.15;
    ctx.set_fill_style_str(&format!("rgba(56, 189, 248, {alpha:.2})"));
    ctx.set_stroke_style_str("#38BDF8");
    ctx.set_line_width(2.0);
    for pair in pod_rects.windows(2) {
        let x1 = pair[0].x + pair[0].w - 4.0;
        let x2 = pair[1].x + 4.0;
        let y = (pair[0].y + pair[1].y) * 0.5;
        if x2 > x1 {
            ctx.fill_rect(x1, y, x2 - x1, 10.0);
            ctx.stroke_rect(x1, y, x2 - x1, 10.0);
        }
    }
    if let Some(first) = pod_rects.first() {
        ctx.fill_rect(first.x - 90.0, first.y, 94.0, 10.0);
    }
    if let Some(last) = pod_rects.last() {
        ctx.fill_rect(last.x + last.w - 4.0, last.y, 94.0, 10.0);
    }
}

fn draw_interactable(
    ctx: &CanvasRenderingContext2d,
    item: &crate::types::Interactable,
    player: &Player,
    completed: &HashSet<String>,
    assets: &HashMap<String, HtmlImageElement>,
    time: f64,
) {
    let r = &item.rect;
    match &item.kind {
        InteractableKind::PodStation => {
            if let Some(prop_img) = get_ready_img(assets, "prop_stations") {
                draw_sprite_frame(
                    ctx,
                    prop_img,
                    0.0,
                    0.0,
                    128.0,
                    128.0,
                    r.x - 6.0,
                    r.y + 8.0,
                    56.0,
                    42.0,
                    false,
                );
            } else {
                ctx.set_fill_style_str("#0F172A");
                ctx.fill_rect(r.x, r.y + 32.0, r.w, r.h - 32.0);
                ctx.set_stroke_style_str("#30BA78");
                ctx.set_line_width(2.0);
                ctx.stroke_rect(r.x, r.y + 32.0, r.w, r.h - 32.0);
            }
            if item.active {
                let bob = (time * 3.5).sin() * 3.5;
                if let Some(suit_img) = get_ready_img(assets, "prop_pod_suit") {
                    let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                        suit_img,
                        r.x - 2.0,
                        r.y - 12.0 + bob,
                        48.0,
                        48.0,
                    );
                }
                draw_tag(
                    ctx,
                    r.x - 10.0,
                    r.y - 18.0 + bob,
                    "GECKO SUIT [6s]",
                    "#6EE7B7",
                );
            } else {
                draw_tag(ctx, r.x - 10.0, r.y - 6.0, "SUIT EQUIPPED", "#94A3B8");
            }
        }
        InteractableKind::ContainerBattery => {
            if item.active {
                let bob = (time * 4.0).sin() * 4.0;
                // Golden Secret Key symbol
                ctx.set_fill_style_str("#FBBF24");
                ctx.begin_path();
                let _ = ctx.arc(r.x + 8.0, r.y + 12.0 + bob, 7.0, 0.0, std::f64::consts::TAU);
                ctx.fill();
                ctx.set_fill_style_str("#0F172A");
                ctx.begin_path();
                let _ = ctx.arc(r.x + 8.0, r.y + 12.0 + bob, 2.5, 0.0, std::f64::consts::TAU);
                ctx.fill();
                ctx.set_fill_style_str("#FBBF24");
                ctx.fill_rect(r.x + 14.0, r.y + 10.0 + bob, 14.0, 4.0);
                ctx.fill_rect(r.x + 21.0, r.y + 14.0 + bob, 3.0, 5.0);
                ctx.fill_rect(r.x + 25.0, r.y + 14.0 + bob, 3.0, 4.0);
                draw_tag(ctx, r.x - 16.0, r.y + bob - 6.0, "SECRET KEY", "#FDE047");
            }
        }
        InteractableKind::OomBriefingTrigger
        | InteractableKind::CrashLoopBriefingTrigger { .. } => {}
        InteractableKind::LatestImageOrb { .. } => {
            if item.active {
                let cx = r.x + r.w * 0.5;
                let cy = r.y + r.h * 0.5;
                ctx.set_fill_style_str("rgba(56, 189, 248, 0.24)");
                ctx.begin_path();
                let _ = ctx.arc(cx, cy, 22.0, 0.0, std::f64::consts::TAU);
                ctx.fill();
                if let Some(icon) = get_ready_img(assets, "icon_container_image") {
                    let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                        icon,
                        r.x - 4.0,
                        r.y - 4.0,
                        40.0,
                        40.0,
                    );
                } else {
                    ctx.set_fill_style_str("#0284C7");
                    ctx.fill_rect(r.x + 4.0, r.y + 6.0, r.w - 8.0, r.h - 12.0);
                    ctx.set_stroke_style_str("#6EE7B7");
                    ctx.set_line_width(2.2);
                    ctx.stroke_rect(r.x + 4.0, r.y + 6.0, r.w - 8.0, r.h - 12.0);
                }
                draw_tag(ctx, r.x - 20.0, r.y - 8.0, "app:latest [CATCH]", "#6EE7B7");
            }
        }
        InteractableKind::EnvConfigChip { .. } => {
            if item.active {
                if let Some(icon) = get_ready_img(assets, "icon_env_config") {
                    let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                        icon,
                        r.x - 6.0,
                        r.y - 6.0,
                        40.0,
                        40.0,
                    );
                } else {
                    ctx.set_fill_style_str("#065F46");
                    ctx.fill_rect(r.x, r.y, r.w, r.h);
                    ctx.set_stroke_style_str("#30BA78");
                    ctx.set_line_width(2.2);
                    ctx.stroke_rect(r.x, r.y, r.w, r.h);
                }
                draw_tag(ctx, r.x - 18.0, r.y - 8.0, "ENV: PORT=8080", "#6EE7B7");
            }
        }
        InteractableKind::KubeletGate | InteractableKind::EtcdVaultGate => {
            if item.active {
                if let Some(door_img) = get_ready_img(assets, "door_metal_gate") {
                    let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                        door_img,
                        r.x - 8.0,
                        r.y,
                        r.w + 16.0,
                        r.h,
                    );
                } else {
                    ctx.set_fill_style_str("#334155");
                    ctx.fill_rect(r.x, r.y, r.w, r.h);
                    ctx.set_stroke_style_str("#F59E0B");
                    ctx.set_line_width(2.0);
                    ctx.stroke_rect(r.x, r.y, r.w, r.h);
                }
                let label = if matches!(item.kind, InteractableKind::KubeletGate) {
                    "METAL DOOR [KEY]"
                } else {
                    "etcd VAULT DOOR"
                };
                draw_tag(ctx, r.x - 24.0, r.y - 8.0, label, "#FCD34D");
            } else {
                ctx.set_stroke_style_str("rgba(48, 186, 120, 0.45)");
                ctx.stroke_rect(r.x, r.y, r.w, r.h);
            }
        }
        InteractableKind::ReplicaGate => {
            if item.active {
                if let Some(door_img) = get_ready_img(assets, "door_metal_gate") {
                    let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                        door_img,
                        r.x - 8.0,
                        r.y,
                        r.w + 16.0,
                        r.h,
                    );
                } else {
                    ctx.set_fill_style_str("#334155");
                    ctx.fill_rect(r.x, r.y, r.w, r.h);
                    ctx.set_stroke_style_str("#F59E0B");
                    ctx.set_line_width(2.0);
                    ctx.stroke_rect(r.x, r.y, r.w, r.h);
                }
                draw_tag(ctx, r.x - 26.0, r.y - 8.0, "3/3 PLATES", "#FCD34D");
            }
        }
        InteractableKind::ReplicaSetPad => {
            let color = if item.triggered { "#30BA78" } else { "#38BDF8" };
            if let Some(pad_img) = get_ready_img(assets, "replicaset_pad") {
                let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                    pad_img,
                    r.x - 6.0,
                    r.y - 6.0,
                    r.w + 12.0,
                    r.h + 12.0,
                );
            } else {
                ctx.set_fill_style_str("#0F172A");
                ctx.fill_rect(r.x, r.y, r.w, r.h);
                ctx.set_fill_style_str(color);
                ctx.fill_rect(r.x + 4.0, r.y, r.w - 8.0, 6.0);
            }
            draw_tag(
                ctx,
                r.x - 16.0,
                r.y - 12.0,
                if item.triggered {
                    "ReplicaSet: 3/3"
                } else {
                    "replicas: 3 [STEP]"
                },
                color,
            );
        }
        InteractableKind::SmashCrate { reward } => {
            if item.active {
                let (key, bg, border, label) = match reward {
                    CrateReward::HealthFood => ("crate_heal", "#15803D", "#4ADE80", "+HP"),
                    CrateReward::Coins(_) => ("crate_coin", "#B45309", "#FBBF24", "$$$"),
                };
                if let Some(img) = get_ready_img(assets, key) {
                    let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                        img,
                        r.x - 3.0,
                        r.y - 3.0,
                        r.w + 6.0,
                        r.h + 6.0,
                    );
                } else {
                    ctx.set_fill_style_str(bg);
                    ctx.fill_rect(r.x, r.y, r.w, r.h);
                    ctx.set_stroke_style_str(border);
                    ctx.set_line_width(2.5);
                    ctx.stroke_rect(r.x, r.y, r.w, r.h);
                }
                draw_tag(ctx, r.x - 4.0, r.y - 8.0, label, border);
            }
        }
        InteractableKind::AmbushTrigger { .. } => {}
        InteractableKind::AmbushGate { .. } | InteractableKind::CoreGate => {
            if item.active {
                let label = if matches!(item.kind, InteractableKind::CoreGate) {
                    "OVERLORD LOCK"
                } else {
                    "AMBUSH LOCK"
                };
                if let Some(gate_img) = get_ready_img(assets, "laser_gate_red") {
                    let pulse = 0.8 + (time * 12.0).sin().abs() * 0.2;
                    ctx.set_global_alpha(pulse);
                    let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                        gate_img,
                        r.x - 6.0,
                        r.y,
                        r.w + 12.0,
                        r.h,
                    );
                    ctx.set_global_alpha(1.0);
                } else {
                    let pulse = 0.45 + (time * 9.0).sin().abs() * 0.35;
                    ctx.set_fill_style_str(&format!("rgba(239, 68, 68, {pulse:.2})"));
                    ctx.fill_rect(r.x, r.y, r.w, r.h);
                    ctx.set_stroke_style_str("#FCA5A5");
                    ctx.set_line_width(2.5);
                    ctx.stroke_rect(r.x, r.y, r.w, r.h);
                }
                draw_tag(ctx, r.x - 28.0, r.y - 8.0, label, "#FCA5A5");
            }
        }
        InteractableKind::PressurePlate(idx) => {
            let color = if item.triggered { "#30BA78" } else { "#F59E0B" };
            let key = if item.triggered {
                "pressure_plate_on"
            } else {
                "pressure_plate_idle"
            };
            if let Some(plate_img) = get_ready_img(assets, key) {
                let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                    plate_img,
                    r.x - 4.0,
                    r.y - 4.0,
                    r.w + 8.0,
                    r.h + 8.0,
                );
            } else {
                ctx.set_fill_style_str(color);
                let h = if item.triggered { 5.0 } else { 10.0 };
                ctx.fill_rect(r.x, r.y + (r.h - h), r.w, h);
            }
            draw_tag(ctx, r.x + 6.0, r.y - 8.0, &format!("POD #{}", idx + 1), color);
        }
        InteractableKind::V2Cartridge => {
            if item.active {
                let bob = (time * 4.5).sin() * 4.0;
                if let Some(icon) = get_ready_img(assets, "icon_container_image") {
                    let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                        icon,
                        r.x - 4.0,
                        r.y - 4.0 + bob,
                        38.0,
                        38.0,
                    );
                } else {
                    ctx.set_fill_style_str("#30BA78");
                    ctx.fill_rect(r.x, r.y + bob, r.w, r.h);
                }
                draw_tag(ctx, r.x - 14.0, r.y + bob - 10.0, "app:v2", "#6EE7B7");
            }
        }
        InteractableKind::EngineTemplateSlot => {
            let filled = item.triggered;
            let key = if filled {
                "engine_template_v2"
            } else {
                "engine_template_idle"
            };
            if let Some(img) = get_ready_img(assets, key) {
                let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                    img,
                    r.x - 6.0,
                    r.y - 6.0,
                    r.w + 12.0,
                    r.h + 10.0,
                );
            } else {
                let glow = if filled {
                    "#065F46"
                } else if player.has_v2_image {
                    "#0EA5E9"
                } else {
                    "#1E293B"
                };
                ctx.set_fill_style_str(glow);
                ctx.fill_rect(r.x, r.y, r.w, r.h);
                ctx.set_stroke_style_str(if filled { "#6EE7B7" } else { "#38BDF8" });
                ctx.set_line_width(2.5);
                ctx.stroke_rect(r.x, r.y, r.w, r.h);
            }
            draw_tag(
                ctx,
                r.x - 24.0,
                r.y - 12.0,
                if filled {
                    "v2 ROLLOUT ACTIVE"
                } else {
                    "ENGINE TEMPLATE"
                },
                if filled { "#6EE7B7" } else { "#7DD3FC" },
            );
        }
        InteractableKind::BridgeAxeSwitch => {
            if item.active {
                let c = if player.v2_weapon { "#FBBF24" } else { "#64748B" };
                if let Some(img) = get_ready_img(assets, "bridge_switch") {
                    ctx.set_global_alpha(if player.v2_weapon { 1.0 } else { 0.55 });
                    let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                        img,
                        r.x - 8.0,
                        r.y - 8.0,
                        r.w + 16.0,
                        r.h + 12.0,
                    );
                    ctx.set_global_alpha(1.0);
                } else {
                    ctx.set_fill_style_str("#1E293B");
                    ctx.fill_rect(r.x + 8.0, r.y + 12.0, 8.0, r.h - 12.0);
                    ctx.set_fill_style_str(c);
                    ctx.fill_rect(r.x, r.y, r.w, 16.0);
                    ctx.set_stroke_style_str("#F8FAFC");
                    ctx.set_line_width(1.5);
                    ctx.stroke_rect(r.x, r.y, r.w, 16.0);
                }
                draw_tag(ctx, r.x - 32.0, r.y - 12.0, "EMERGENCY BRAKE [E]", c);
            }
        }
        InteractableKind::ShiftingPod { ip, .. } => {
            let warn = (item.timer > 2.4) && ((time * 16.0).sin() > 0.0);
            if let Some(pod_img) = get_ready_img(assets, "shifting_pod_node") {
                ctx.set_global_alpha(if warn { 0.68 } else { 1.0 });
                let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                    pod_img,
                    r.x - 4.0,
                    r.y - 4.0,
                    r.w + 8.0,
                    r.h + 12.0,
                );
                ctx.set_global_alpha(1.0);
            } else {
                ctx.set_fill_style_str(if warn { "#F59E0B" } else { "#0075A8" });
                ctx.fill_rect(r.x, r.y, r.w, r.h);
                ctx.set_stroke_style_str("#38BDF8");
                ctx.stroke_rect(r.x, r.y, r.w, r.h);
            }
            draw_tag(
                ctx,
                r.x + 4.0,
                r.y - 8.0,
                ip,
                if warn { "#FDE047" } else { "#BAE6FD" },
            );
        }
        InteractableKind::ServiceTotem => {
            let c = if item.triggered { "#30BA78" } else { "#38BDF8" };
            if let Some(prop_img) = get_ready_img(assets, "prop_stations") {
                draw_sprite_frame(
                    ctx,
                    prop_img,
                    256.0,
                    0.0,
                    128.0,
                    128.0,
                    r.x - 8.0,
                    r.y - 8.0,
                    56.0,
                    56.0,
                    false,
                );
            } else {
                ctx.set_fill_style_str("#0F172A");
                ctx.fill_rect(r.x, r.y, r.w, r.h);
                ctx.set_stroke_style_str(c);
                ctx.set_line_width(2.5);
                ctx.stroke_rect(r.x, r.y, r.w, r.h);
            }
            draw_tag(ctx, r.x - 16.0, r.y - 8.0, "ClusterIP [E]", c);
        }
        InteractableKind::RouteBadge(route) => {
            if item.active {
                let (key, c) = if route == "/api" {
                    ("badge_api", "#38BDF8")
                } else {
                    ("badge_web", "#30BA78")
                };
                let bob = (time * 4.5).sin() * 4.0;
                if let Some(img) = get_ready_img(assets, key) {
                    let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                        img,
                        r.x - 5.0,
                        r.y - 5.0 + bob,
                        r.w + 10.0,
                        r.h + 10.0,
                    );
                } else {
                    ctx.set_fill_style_str(c);
                    ctx.fill_rect(r.x, r.y + bob, r.w, r.h);
                }
                draw_tag(ctx, r.x - 2.0, r.y + bob - 8.0, route, c);
            }
        }
        InteractableKind::IngressGate { route } => {
            if item.active {
                let c = if route == "/api" {
                    "#38BDF8"
                } else {
                    "#30BA78"
                };
                if let Some(gate_img) = get_ready_img(assets, "ingress_gate") {
                    let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                        gate_img,
                        r.x - 6.0,
                        r.y,
                        r.w + 12.0,
                        r.h,
                    );
                } else {
                    ctx.set_fill_style_str("rgba(15,23,42,0.75)");
                    ctx.fill_rect(r.x, r.y, r.w, r.h);
                    ctx.set_stroke_style_str(c);
                    ctx.set_line_width(3.0);
                    ctx.stroke_rect(r.x, r.y, r.w, r.h);
                }
                draw_tag(ctx, r.x - 16.0, r.y - 8.0, &format!("Ingress {route}"), c);
            }
        }
        InteractableKind::FiberRailStart { end_x } => {
            ctx.set_stroke_style_str("#0284C7");
            ctx.set_line_width(6.0);
            ctx.begin_path();
            ctx.move_to(r.x + 12.0, r.y + 18.0);
            ctx.line_to(*end_x, r.y + 18.0);
            ctx.stroke();
            ctx.set_stroke_style_str("#6EE7B7");
            ctx.set_line_width(2.0);
            ctx.begin_path();
            ctx.move_to(r.x + 12.0, r.y + 18.0);
            ctx.line_to(*end_x, r.y + 18.0);
            ctx.stroke();
            // Pulsing HTTP data packets racing down the Fiber Rail
            let span = (*end_x - (r.x + 12.0)).max(1.0);
            for k in 0..4 {
                let t = (time * 0.75 + k as f64 * 0.25).fract();
                let px = r.x + 12.0 + t * span;
                ctx.set_fill_style_str("#38BDF8");
                ctx.fill_rect(px - 6.0, r.y + 14.0, 12.0, 8.0);
            }
            draw_tag(ctx, r.x - 16.0, r.y - 10.0, "FIBER RAIL [JUMP]", "#6EE7B7");
        }
        InteractableKind::DataKey(idx) => {
            if item.active {
                let bob = (time * 4.0).sin() * 4.0;
                if let Some(icon) = get_ready_img(assets, "icon_kube_coin") {
                    let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                        icon,
                        r.x - 6.0,
                        r.y - 6.0 + bob,
                        36.0,
                        36.0,
                    );
                } else {
                    ctx.set_fill_style_str("#F59E0B");
                    ctx.fill_rect(r.x, r.y + bob, r.w, r.h);
                }
                draw_tag(
                    ctx,
                    r.x - 8.0,
                    r.y + bob - 8.0,
                    &format!("DATA KEY #{}", idx + 1),
                    "#FCD34D",
                );
            }
        }
        InteractableKind::PvChest(idx) => {
            let c = if item.triggered { "#30BA78" } else { "#94A3B8" };
            if let Some(prop_img) = get_ready_img(assets, "prop_stations") {
                draw_sprite_frame(
                    ctx,
                    prop_img,
                    128.0,
                    0.0,
                    128.0,
                    128.0,
                    r.x - 6.0,
                    r.y - 6.0,
                    54.0,
                    54.0,
                    false,
                );
            } else {
                ctx.set_fill_style_str("#334155");
                ctx.fill_rect(r.x, r.y, r.w, r.h);
                ctx.set_stroke_style_str(c);
                ctx.set_line_width(2.5);
                ctx.stroke_rect(r.x, r.y, r.w, r.h);
                ctx.set_fill_style_str("#475569");
                ctx.fill_rect(r.x + r.w * 0.4, r.y + r.h, 8.0, 18.0);
            }
            let status = if item.triggered { "BOUND" } else { "PV [E]" };
            draw_tag(
                ctx,
                r.x - 6.0,
                r.y - 8.0,
                &format!("PV#{} {status}", idx + 1),
                c,
            );
        }
        InteractableKind::SecretKeycard => {
            if item.active {
                let bob = (time * 4.0).sin() * 4.0;
                ctx.set_fill_style_str("rgba(168, 85, 247, 0.3)");
                ctx.begin_path();
                let _ = ctx.arc(r.x + r.w * 0.5, r.y + r.h * 0.5 + bob, 20.0, 0.0, std::f64::consts::TAU);
                ctx.fill();
                if let Some(icon) = get_ready_img(assets, "icon_env_config") {
                    let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                        icon,
                        r.x - 6.0,
                        r.y - 6.0 + bob,
                        36.0,
                        36.0,
                    );
                } else {
                    ctx.set_fill_style_str("#A855F7");
                    ctx.fill_rect(r.x, r.y + bob, r.w, r.h);
                }
                draw_tag(ctx, r.x - 12.0, r.y + bob - 8.0, "SECRET ******", "#D8B4FE");
            }
        }
        InteractableKind::LaserWall => {
            if item.active {
                if let Some(gate_img) = get_ready_img(assets, "laser_gate_red") {
                    let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                        gate_img,
                        r.x - 6.0,
                        r.y,
                        r.w + 12.0,
                        r.h,
                    );
                } else {
                    ctx.set_fill_style_str("rgba(168, 85, 247, 0.55)");
                    ctx.fill_rect(r.x, r.y, r.w, r.h);
                }
                draw_tag(ctx, r.x - 18.0, r.y - 8.0, "SECRET GATE", "#D8B4FE");
            }
        }
        InteractableKind::AutoScaleButton { cluster_idx } => {
            let c = if item.triggered { "#30BA78" } else { "#F59E0B" };
            let key = if item.triggered {
                "pressure_plate_on"
            } else {
                "pressure_plate_idle"
            };
            if let Some(plate_img) = get_ready_img(assets, key) {
                let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                    plate_img,
                    r.x - 4.0,
                    r.y - 4.0,
                    r.w + 8.0,
                    r.h + 8.0,
                );
            } else {
                ctx.set_fill_style_str("#0F172A");
                ctx.fill_rect(r.x, r.y + 6.0, r.w, r.h - 6.0);
                ctx.set_fill_style_str(c);
                ctx.fill_rect(r.x + 4.0, r.y, r.w - 8.0, 10.0);
            }
            let name = match cluster_idx {
                0 => "On-Prem [E]",
                1 => "Cloud AWS [E]",
                _ => "Edge [E]",
            };
            draw_tag(ctx, r.x - 10.0, r.y - 10.0, name, c);
        }
        InteractableKind::LevelPortal { level_id, title } => {
            let is_finale = level_id == "rancher-frontier";
            let worlds_done = [
                "pod-springs",
                "deployment-speedway",
                "ingress-highway",
                "persistent-caverns",
            ]
            .iter()
            .filter(|w| completed.contains(**w))
            .count();
            let restored = completed.contains(level_id.as_str());
            let locked = is_finale && worlds_done < 4;

            let frame_color = if locked {
                "#475569"
            } else if restored {
                "#30BA78"
            } else if is_finale {
                "#FBBF24"
            } else {
                "#38BDF8"
            };

            let portal_key = match level_id.as_str() {
                "pod-springs" => "portal_pod_springs",
                "deployment-speedway" => "portal_deployment_speedway",
                "ingress-highway" => "portal_ingress_highway",
                "persistent-caverns" => "portal_persistent_caverns",
                _ => "portal_rancher_frontier",
            };

            // Ground shadow
            ctx.set_fill_style_str("rgba(0, 0, 0, 0.48)");
            ctx.begin_path();
            let _ = ctx.ellipse(
                r.x + r.w * 0.5,
                r.y + r.h + 2.0,
                r.w * 0.52,
                10.0,
                0.0,
                0.0,
                std::f64::consts::TAU,
            );
            ctx.fill();

            if let Some(portal_img) = get_ready_img(assets, portal_key) {
                let hover = if locked {
                    0.0
                } else {
                    (time * 3.0).sin() * 2.5
                };
                ctx.set_global_alpha(if locked { 0.45 } else { 1.0 });
                let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                    portal_img,
                    r.x - 10.0,
                    r.y - 16.0 + hover,
                    r.w + 20.0,
                    r.h + 18.0,
                );
                ctx.set_global_alpha(1.0);
                if restored {
                    ctx.set_stroke_style_str("#30BA78");
                    ctx.set_line_width(2.5);
                    ctx.begin_path();
                    let _ = ctx.arc(
                        r.x + r.w * 0.5,
                        r.y + r.h * 0.5 + hover,
                        r.w * 0.56,
                        0.0,
                        std::f64::consts::TAU,
                    );
                    ctx.stroke();
                }
            } else {
                ctx.set_fill_style_str("rgba(15, 23, 42, 0.85)");
                ctx.fill_rect(r.x, r.y, r.w, r.h);
                ctx.set_stroke_style_str(frame_color);
                ctx.set_line_width(3.0);
                ctx.stroke_rect(r.x, r.y, r.w, r.h);
                if !locked {
                    if let Some(vortex) = get_ready_img(assets, "fx_portal_vortex") {
                        let frame = ((time * 8.0) as usize % 4) as f64;
                        draw_sprite_frame(
                            ctx,
                            vortex,
                            frame * 64.0,
                            0.0,
                            64.0,
                            96.0,
                            r.x - 2.0,
                            r.y - 12.0,
                            r.w + 4.0,
                            r.h + 12.0,
                            false,
                        );
                    }
                }
            }

            let status = if locked {
                format!("LOCKED ({worlds_done}/4)")
            } else if restored {
                "RESTORED".to_string()
            } else {
                "ENTER [E]".to_string()
            };
            draw_tag(ctx, r.x - 24.0, r.y - 24.0, title, frame_color);
            draw_tag(ctx, r.x - 4.0, r.y - 8.0, &status, "#F8FAFC");
        }
        InteractableKind::MuseumTerminal => {
            if let Some(img) = get_ready_img(assets, "engine_template_v2") {
                let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                    img, r.x - 4.0, r.y - 4.0, r.w + 8.0, r.h + 8.0,
                );
            } else {
                ctx.set_fill_style_str("#1E293B");
                ctx.fill_rect(r.x, r.y, r.w, r.h);
            }
            draw_tag(ctx, r.x - 16.0, r.y - 10.0, "etcd Museum [E]", "#D8B4FE");
        }
        InteractableKind::ShopTerminal => {
            if let Some(img) = get_ready_img(assets, "engine_template_idle") {
                let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                    img, r.x - 4.0, r.y - 4.0, r.w + 8.0, r.h + 8.0,
                );
            }
            if let Some(coin) = get_ready_img(assets, "icon_kube_coin") {
                let bob = (time * 4.0).sin() * 3.0;
                let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                    coin, r.x + 14.0, r.y - 20.0 + bob, 24.0, 24.0,
                );
            }
            draw_tag(ctx, r.x - 14.0, r.y - 22.0, "Kube Shop [E]", "#FDE047");
        }
        InteractableKind::Checkpoint => {
            let key = if item.triggered { "pod_healthy" } else { "pod_applying" };
            if let Some(img) = get_ready_img(assets, key) {
                let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                    img, r.x - 4.0, r.y + r.h - 36.0, 36.0, 36.0,
                );
            } else {
                let c = if item.triggered { "#30BA78" } else { "#64748B" };
                ctx.set_fill_style_str("#94A3B8");
                ctx.fill_rect(r.x + 4.0, r.y, 4.0, r.h);
                ctx.set_fill_style_str(c);
                ctx.fill_rect(r.x + 8.0, r.y + 2.0, 18.0, 12.0);
            }
        }
        InteractableKind::Npc { name, style, .. } => {
            draw_npc(ctx, r, name, style, assets, time);
        }
        InteractableKind::Artifact { id, name } => {
            if item.active {
                let bob = (time * 3.5).sin() * 5.0;
                let art_key = match id.as_str() {
                    "kube-bot-proto" => "artifact_kube_bot",
                    "borg-cube" => "artifact_borg_cube",
                    "helm-wheel" => "artifact_helm_wheel",
                    _ => "artifact_golden_hat",
                };
                if let Some(art_img) = get_ready_img(assets, art_key) {
                    let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                        art_img,
                        r.x - 4.0,
                        r.y - 4.0 + bob,
                        36.0,
                        36.0,
                    );
                } else {
                    ctx.set_fill_style_str("#FBBF24");
                    ctx.begin_path();
                    let cx = r.x + r.w * 0.5;
                    let cy = r.y + r.h * 0.5 + bob;
                    let _ = ctx.arc(cx, cy, 12.0, 0.0, std::f64::consts::TAU);
                    ctx.fill();
                    ctx.set_stroke_style_str("#FEF08A");
                    ctx.set_line_width(2.0);
                    ctx.stroke();
                }
                draw_tag(ctx, r.x - 24.0, r.y + bob - 10.0, name, "#FDE047");
            }
        }
        InteractableKind::HiddenBonus { .. } => {
            // Truly invisible collectible atop the last Kubelet wall!
        }
        InteractableKind::KubeCoin => {
            if item.active {
                let bob = (time * 5.0 + r.x * 0.05).sin() * 3.5;
                if let Some(coin_img) = get_ready_img(assets, "icon_kube_coin") {
                    let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                        coin_img,
                        r.x - 2.0,
                        r.y - 2.0 + bob,
                        26.0,
                        26.0,
                    );
                } else {
                    ctx.set_fill_style_str("#FBBF24");
                    ctx.begin_path();
                    let _ = ctx.arc(
                        r.x + r.w * 0.5,
                        r.y + r.h * 0.5 + bob,
                        10.0,
                        0.0,
                        std::f64::consts::TAU,
                    );
                    ctx.fill();
                }
            }
        }
        InteractableKind::GoalCore { title, .. } => {
            if let Some(prop_img) = get_ready_img(assets, "prop_stations") {
                let bob = (time * 3.0).sin() * 4.0;
                draw_sprite_frame(
                    ctx,
                    prop_img,
                    384.0,
                    0.0,
                    128.0,
                    128.0,
                    r.x - 10.0,
                    r.y - 10.0 + bob,
                    64.0,
                    64.0,
                    false,
                );
            } else {
                let pulse = (time * 3.0).sin() * 4.0;
                let cx = r.x + r.w * 0.5;
                let cy = r.y + r.h * 0.5;
                ctx.set_fill_style_str("rgba(48, 186, 120, 0.25)");
                ctx.begin_path();
                let _ = ctx.arc(cx, cy, 28.0 + pulse, 0.0, std::f64::consts::TAU);
                ctx.fill();
                ctx.set_fill_style_str("#30BA78");
                ctx.begin_path();
                let _ = ctx.arc(cx, cy, 16.0, 0.0, std::f64::consts::TAU);
                ctx.fill();
                ctx.set_fill_style_str("#FFFFFF");
                ctx.begin_path();
                let _ = ctx.arc(cx, cy, 7.0, 0.0, std::f64::consts::TAU);
                ctx.fill();
            }
            draw_tag(ctx, r.x - 26.0, r.y - 16.0, title, "#6EE7B7");
        }
        InteractableKind::InfoSign { label, color } => {
            ctx.set_fill_style_str("#1E293B");
            ctx.fill_rect(r.x, r.y, r.w, r.h);
            ctx.set_stroke_style_str(color);
            ctx.set_line_width(2.0);
            ctx.stroke_rect(r.x, r.y, r.w, r.h);
            draw_tag(ctx, r.x + 6.0, r.y + 18.0, label, color);
        }
    }

    // Subtle "[E]" hint when player is near an NPC, Portal, or Museum Terminal
    if matches!(
        item.kind,
        InteractableKind::Npc { .. }
            | InteractableKind::LevelPortal { .. }
            | InteractableKind::MuseumTerminal
    ) {
        let p_center = player.rect().center();
        let i_center = r.center();
        if (p_center.x - i_center.x).abs() < 64.0 && (p_center.y - i_center.y).abs() < 74.0 {
            let prompt = match item.kind {
                InteractableKind::Npc { .. } => "[E] Talk",
                InteractableKind::MuseumTerminal => "[E] Open Museum",
                _ => "[E] Enter Portal",
            };
            draw_tag(ctx, r.x - 4.0, r.y - 40.0, prompt, "#FDE047");
        }
    }
}

fn draw_topdown_plaza_floor(
    ctx: &CanvasRenderingContext2d,
    level: &LevelData,
    completed: &HashSet<String>,
    assets: &HashMap<String, HtmlImageElement>,
    time: f64,
) {
    let w1 = completed.contains("pod-springs");
    let w2 = completed.contains("deployment-speedway");
    let w3 = completed.contains("ingress-highway");
    let w4 = completed.contains("persistent-caverns");

    // 1. High-Res Astro-Bot Floating Walkway Plaza (2400x1520 -> 1200x760)
    if let Some(board) = get_ready_img(assets, "bg_plaza_topdown") {
        let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
            board,
            0.0,
            0.0,
            level.width,
            level.height,
        );
    } else {
        ctx.set_fill_style_str("#0B1E1B");
        ctx.fill_rect(32.0, 32.0, level.width - 64.0, level.height - 64.0);
    }

    // 2. Animated Energy Pulses running along each sidewalk when its World is Restored
    let draw_floor_pipe = |x1: f64, y1: f64, x2: f64, y2: f64, active: bool, color: &str| {
        ctx.set_global_alpha(if active { 0.85 } else { 0.16 });
        ctx.set_stroke_style_str(if active { color } else { "#475569" });
        ctx.set_line_width(if active { 3.5 } else { 1.5 });
        ctx.begin_path();
        ctx.move_to(x1, y1);
        ctx.line_to(x2, y2);
        ctx.stroke();
        if active {
            let t = (time * 0.65).fract();
            let px = x1 + (x2 - x1) * t;
            let py = y1 + (y2 - y1) * t;
            ctx.set_fill_style_str(color);
            ctx.begin_path();
            let _ = ctx.arc(px, py, 5.5, 0.0, std::f64::consts::TAU);
            ctx.fill();
        }
        ctx.set_global_alpha(1.0);
    };

    draw_floor_pipe(890.0, 380.0, 640.0, 380.0, w1, "#30BA78");
    draw_floor_pipe(600.0, 175.0, 600.0, 325.0, w2, "#38BDF8");
    draw_floor_pipe(260.0, 380.0, 560.0, 380.0, w3, "#38BDF8");
    draw_floor_pipe(600.0, 590.0, 600.0, 410.0, w4, "#C084FC");

    // Center Rancher CPU Socket Ring
    let all_done = w1 && w2 && w3 && w4;
    ctx.set_stroke_style_str(if all_done { "#FBBF24" } else { "#334155" });
    ctx.set_line_width(if all_done { 3.2 } else { 1.5 });
    ctx.begin_path();
    let _ = ctx.arc(600.0, 362.0, 58.0, 0.0, std::f64::consts::TAU);
    ctx.stroke();
}

fn draw_npc(
    ctx: &CanvasRenderingContext2d,
    r: &Rect,
    name: &str,
    style: &str,
    assets: &HashMap<String, HtmlImageElement>,
    time: f64,
) {
    if let Some(npc_img) = get_ready_img(assets, "npcs_sheet") {
        let frame = if name.contains("Architect") {
            0.0
        } else {
            match style {
                "yaml" => 1.0,
                "coffee" => 2.0,
                "whale" => 3.0,
                "etcd" => 4.0,
                _ => 0.0,
            }
        };
        draw_sprite_frame(
            ctx,
            npc_img,
            frame * 128.0,
            0.0,
            128.0,
            128.0,
            r.x - 16.0,
            r.y + r.h - 58.0,
            58.0,
            58.0,
            false,
        );
        draw_tag(ctx, r.x - 10.0, r.y - 28.0, name, "#E2E8F0");
        return;
    }

    // Fallback procedural robot NPC
    ctx.set_fill_style_str("#475569");
    ctx.fill_rect(r.x + 4.0, r.y + 8.0, 22.0, 22.0);
    ctx.set_fill_style_str("#38BDF8");
    ctx.fill_rect(r.x + 8.0, r.y + 13.0, 5.0, 4.0);
    ctx.fill_rect(r.x + 17.0, r.y + 13.0, 5.0, 4.0);

    match style {
        "coffee" => {
            for i in 0..3 {
                let fx = r.x - 10.0 + i as f64 * 18.0;
                let fh = 6.0 + (time * 9.0 + i as f64).sin().abs() * 6.0;
                ctx.set_fill_style_str("#F97316");
                ctx.fill_rect(fx, r.y + r.h - fh, 6.0, fh);
            }
        }
        "whale" => {
            ctx.set_fill_style_str("#0284C7");
            ctx.fill_rect(r.x + 30.0, r.y - 4.0, 46.0, 30.0);
            ctx.fill_rect(r.x + 40.0, r.y - 14.0, 18.0, 10.0);
            ctx.set_fill_style_str("#BAE6FD");
            ctx.fill_rect(r.x + 36.0, r.y + 6.0, 6.0, 6.0);
        }
        "yaml" => {
            ctx.set_fill_style_str("#1E293B");
            ctx.fill_rect(r.x + 34.0, r.y - 28.0, 42.0, 58.0);
            ctx.set_fill_style_str("#94A3B8");
            for line in 0..5 {
                ctx.fill_rect(r.x + 40.0, r.y - 20.0 + line as f64 * 9.0, 24.0, 3.0);
            }
        }
        _ => {}
    }

    draw_tag(ctx, r.x - 6.0, r.y - 6.0, name, "#E2E8F0");
}

fn draw_enemy(
    ctx: &CanvasRenderingContext2d,
    enemy: &Enemy,
    assets: &HashMap<String, HtmlImageElement>,
    time: f64,
) {
    let r = enemy.rect();

    // Applying patch blinking state (2.0s ContainerCreating transition: green pod <-> blue pod)
    if enemy.applying_timer > 0.0 {
        let blink_green = ((time * 18.0).sin()) > 0.0;
        let key = if blink_green {
            "pod_healthy"
        } else {
            "pod_applying"
        };
        if let Some(pod_img) = get_ready_img(assets, key) {
            let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                pod_img,
                r.x - 6.0,
                r.y + r.h - 48.0,
                48.0,
                48.0,
            );
        } else {
            ctx.set_fill_style_str(if blink_green { "#30BA78" } else { "#0075A8" });
            ctx.fill_rect(r.x, r.y, r.w, r.h);
        }
        draw_tag(
            ctx,
            r.x - 20.0,
            r.y - 12.0,
            &format!("APPLYING {:.1}s...", enemy.applying_timer),
            if blink_green { "#6EE7B7" } else { "#7DD3FC" },
        );
        return;
    }

    // Friendly Running Pod or Pending Pod states
    if enemy.is_running {
        if let Some(pod_img) = get_ready_img(assets, "pod_healthy") {
            let bob = (time * 3.0).sin() * 2.0;
            let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                pod_img,
                r.x - 6.0,
                r.y + r.h - 48.0 + bob,
                48.0,
                48.0,
            );
        } else {
            ctx.set_fill_style_str("#166534");
            ctx.fill_rect(r.x, r.y, r.w, r.h);
            ctx.set_stroke_style_str("#30BA78");
            ctx.set_line_width(2.5);
            ctx.stroke_rect(r.x, r.y, r.w, r.h);
        }
        let tag = if enemy.supports_oom_tune {
            format!("{}: {}Mi OK", enemy.pod_name, enemy.mem_mi)
        } else if enemy.requires_env_config {
            format!("{}: ENV OK", enemy.pod_name)
        } else {
            format!("{}: :latest OK", enemy.pod_name)
        };
        draw_tag(ctx, r.x - 16.0, r.y - 12.0, &tag, "#6EE7B7");
        return;
    }

    if enemy.is_pending {
        ctx.set_fill_style_str("rgba(245, 158, 11, 0.35)");
        ctx.fill_rect(r.x, r.y, r.w, r.h);
        ctx.set_stroke_style_str("#F59E0B");
        ctx.set_line_width(2.5);
        ctx.stroke_rect(r.x, r.y, r.w, r.h);
        draw_tag(
            ctx,
            r.x - 30.0,
            r.y - 8.0,
            &format!("Pending: {}Mi RAM Full!", enemy.mem_mi),
            "#FCD34D",
        );
        return;
    }

    if let Some(enemy_img) = get_ready_img(assets, "enemies_sheet") {
        let (frame, label) = match enemy.kind {
            EnemyKind::OomKilled => {
                let txt = if enemy.aggro && enemy.supports_oom_tune {
                    format!("OOM AGGRO! {}/{}Mi [F]", enemy.mem_mi, enemy.target_mem_mi)
                } else if enemy.supports_oom_tune {
                    format!("OOMKilled {}/{}Mi [F]", enemy.mem_mi, enemy.target_mem_mi)
                } else if enemy.aggro {
                    "OOM AGGRO!".to_string()
                } else {
                    "OOMKilled".to_string()
                };
                (
                    0.0,
                    Some((txt, if enemy.aggro { "#EF4444" } else { "#FCA5A5" })),
                )
            }
            EnemyKind::CrashLoopBackOff => {
                let txt = if enemy.requires_env_config {
                    "CrashLoop (No PORT)"
                } else {
                    "CrashLoop (v1-buggy)"
                };
                (1.0, Some((txt.to_string(), "#FDBA74")))
            }
            EnemyKind::TrafficSpike => (2.0, None),
        };
        let jitter = if enemy.kind == EnemyKind::CrashLoopBackOff {
            ((time * 28.0).sin() * 2.0).round()
        } else {
            0.0
        };
        let flip = enemy.vel.x < -1.0;
        let dw = if enemy.kind == EnemyKind::TrafficSpike {
            28.0
        } else {
            48.0
        };
        let dh = if enemy.kind == EnemyKind::TrafficSpike {
            28.0
        } else {
            48.0
        };
        let dx = r.x + (r.w - dw) * 0.5 + jitter;
        let dy = r.y + (r.h - dh);
        if enemy.aggro {
            let glow = 0.25 + (time * 16.0).sin().abs() * 0.25;
            ctx.set_fill_style_str(&format!("rgba(239, 68, 68, {glow:.2})"));
            ctx.begin_path();
            let _ = ctx.arc(
                r.x + r.w * 0.5,
                r.y + r.h * 0.5,
                28.0,
                0.0,
                std::f64::consts::TAU,
            );
            ctx.fill();
        }
        draw_sprite_frame(
            ctx,
            enemy_img,
            frame * 128.0,
            0.0,
            128.0,
            128.0,
            dx,
            dy,
            dw,
            dh,
            flip,
        );
        if let Some((txt, col)) = label {
            draw_tag(ctx, r.x - 14.0, dy - 6.0, &txt, col);
        }
        if enemy.combat_max_hp > 0 {
            draw_pod_hp(
                ctx,
                r.x - 2.0,
                dy - 14.0,
                enemy.combat_hp as f64 / enemy.combat_max_hp as f64,
            );
        } else if enemy.supports_oom_tune && enemy.target_mem_mi > 384 {
            let mem_frac = (enemy.mem_mi.saturating_sub(384)) as f64
                / (enemy.target_mem_mi - 384) as f64;
            draw_pod_hp(ctx, r.x - 2.0, dy - 14.0, mem_frac);
        }
        return;
    }

    match enemy.kind {
        EnemyKind::OomKilled => {
            ctx.set_fill_style_str("#B91C1C");
            ctx.fill_rect(r.x, r.y, r.w, r.h);
            ctx.set_stroke_style_str("#FCA5A5");
            ctx.set_line_width(2.0);
            ctx.stroke_rect(r.x, r.y, r.w, r.h);
            ctx.set_fill_style_str("#FEF08A");
            ctx.fill_rect(r.x + 6.0, r.y + 10.0, 6.0, 5.0);
            ctx.fill_rect(r.x + r.w - 12.0, r.y + 10.0, 6.0, 5.0);
            draw_tag(ctx, r.x - 4.0, r.y - 6.0, "OOMKilled", "#FCA5A5");
        }
        EnemyKind::CrashLoopBackOff => {
            let jitter = ((time * 28.0).sin() * 2.0).round();
            ctx.set_fill_style_str("#DC2626");
            ctx.fill_rect(r.x + jitter, r.y, r.w, r.h);
            ctx.set_stroke_style_str("#F59E0B");
            ctx.set_line_width(2.0);
            ctx.stroke_rect(r.x + jitter, r.y, r.w, r.h);
            ctx.set_fill_style_str("#FFFFFF");
            ctx.fill_rect(r.x + jitter + 6.0, r.y + 8.0, 5.0, 5.0);
            ctx.fill_rect(r.x + jitter + r.w - 11.0, r.y + 8.0, 5.0, 5.0);
            draw_tag(ctx, r.x - 16.0, r.y - 6.0, "CrashLoop", "#FDBA74");
        }
        EnemyKind::TrafficSpike => {
            ctx.set_fill_style_str("#EF4444");
            ctx.fill_rect(r.x, r.y, r.w, r.h);
            ctx.set_fill_style_str("#FEF08A");
            ctx.fill_rect(r.x + 3.0, r.y + 3.0, r.w - 6.0, r.h - 6.0);
        }
    }
}

fn draw_clone(
    ctx: &CanvasRenderingContext2d,
    clone: &CloneBot,
    is_v2: bool,
    assets: &HashMap<String, HtmlImageElement>,
    time: f64,
) {
    if !clone.alive {
        ctx.set_fill_style_str("#38BDF8");
        ctx.fill_rect(clone.pos.x - 4.0, clone.drone_drop_y, 36.0, 10.0);
        ctx.set_fill_style_str("#0075A8");
        ctx.fill_rect(clone.pos.x + 6.0, clone.drone_drop_y + 10.0, 16.0, 12.0);
        draw_tag(
            ctx,
            clone.pos.x - 14.0,
            clone.drone_drop_y - 6.0,
            "SELF-HEAL",
            "#7DD3FC",
        );
        return;
    }

    if let Some(sheet) = get_ready_img(assets, "pod_sheet") {
        let frame = if ((time * 8.0) as usize) % 2 == 0 {
            1.0
        } else {
            2.0
        };
        draw_sprite_frame(
            ctx,
            sheet,
            frame * 128.0,
            0.0,
            128.0,
            128.0,
            clone.pos.x - 6.0,
            clone.pos.y - 8.0,
            40.0,
            40.0,
            clone.facing < 0.0,
        );
        draw_tag(
            ctx,
            clone.pos.x - 2.0,
            clone.pos.y - 12.0,
            if is_v2 { "pod:v2" } else { "pod:v1" },
            if is_v2 { "#6EE7B7" } else { "#7DD3FC" },
        );
        return;
    }

    ctx.set_global_alpha(0.75);
    let mut temp = Player::new(clone.pos);
    temp.facing = clone.facing;
    temp.anim_time = time;
    temp.grounded = true;
    draw_geeko_body(ctx, &temp, true, assets);
    ctx.set_global_alpha(1.0);
}

fn draw_geeko(
    ctx: &CanvasRenderingContext2d,
    player: &Player,
    assets: &HashMap<String, HtmlImageElement>,
    time: f64,
) {
    if player.invuln_timer > 0.0 && ((time * 20.0).sin() > 0.0) {
        return;
    }

    if player.v2_weapon {
        ctx.set_stroke_style_str("#30BA78");
        ctx.set_line_width(2.0);
        ctx.begin_path();
        let _ = ctx.arc(
            player.pos.x + player.size.x * 0.5,
            player.pos.y + player.size.y * 0.5,
            24.0 + (time * 6.0).sin() * 2.0,
            0.0,
            std::f64::consts::TAU,
        );
        ctx.stroke();
    }

    draw_geeko_body(ctx, player, false, assets);

    // Pod Astronaut Suit countdown timer (World 1)
    if player.in_pod {
        let timer_color = if player.pod_timer < 2.0 {
            "#FCA5A5"
        } else if player.pod_timer < 3.5 {
            "#FDE047"
        } else {
            "#6EE7B7"
        };
        let timer_y = if player.has_latest_image || player.has_env_config || player.has_battery {
            player.pos.y - 38.0
        } else {
            player.pos.y - 24.0
        };
        draw_tag(
            ctx,
            player.pos.x - 18.0,
            timer_y,
            &format!("GECKO SUIT {:.1}s", player.pod_timer),
            timer_color,
        );
    }

    // Visibly held Mario-style carried objects in Geeko's hands + overhead tag
    let carry_bob = (time * 8.0).sin() * 2.0;
    let hand_x = if player.facing >= 0.0 {
        player.pos.x + player.size.x + 2.0
    } else {
        player.pos.x - 24.0
    };
    let hand_y = player.pos.y + 2.0 + carry_bob;

    if player.has_latest_image {
        if let Some(icon) = get_ready_img(assets, "icon_container_image") {
            let _ = ctx
                .draw_image_with_html_image_element_and_dw_and_dh(icon, hand_x, hand_y, 24.0, 24.0);
        } else {
            ctx.set_fill_style_str("#0284C7");
            ctx.fill_rect(hand_x, hand_y, 18.0, 18.0);
            ctx.set_stroke_style_str("#6EE7B7");
            ctx.set_line_width(2.0);
            ctx.stroke_rect(hand_x, hand_y, 18.0, 18.0);
        }
        draw_tag(
            ctx,
            player.pos.x - 16.0,
            player.pos.y - 22.0,
            "[app:latest]",
            "#6EE7B7",
        );
    } else if player.has_env_config {
        if let Some(icon) = get_ready_img(assets, "icon_env_config") {
            let _ = ctx
                .draw_image_with_html_image_element_and_dw_and_dh(icon, hand_x, hand_y, 24.0, 24.0);
        } else {
            ctx.set_fill_style_str("#065F46");
            ctx.fill_rect(hand_x, hand_y, 18.0, 18.0);
            ctx.set_stroke_style_str("#30BA78");
            ctx.set_line_width(2.0);
            ctx.stroke_rect(hand_x, hand_y, 18.0, 18.0);
        }
        draw_tag(
            ctx,
            player.pos.x - 18.0,
            player.pos.y - 22.0,
            "[ENV:8080]",
            "#6EE7B7",
        );
    } else if player.has_v2_image {
        if let Some(icon) = get_ready_img(assets, "icon_container_image") {
            let _ = ctx
                .draw_image_with_html_image_element_and_dw_and_dh(icon, hand_x, hand_y, 22.0, 22.0);
        }
        draw_tag(
            ctx,
            player.pos.x - 8.0,
            player.pos.y - 22.0,
            "app:v2",
            "#6EE7B7",
        );
    } else if player.has_battery {
        ctx.set_fill_style_str("#FBBF24");
        ctx.begin_path();
        let _ = ctx.arc(hand_x + 5.0, hand_y + 9.0, 5.0, 0.0, std::f64::consts::TAU);
        ctx.fill();
        ctx.fill_rect(hand_x + 9.0, hand_y + 7.0, 11.0, 4.0);
        ctx.fill_rect(hand_x + 15.0, hand_y + 11.0, 3.0, 4.0);
        draw_tag(
            ctx,
            player.pos.x - 14.0,
            player.pos.y - 22.0,
            "[SECRET KEY]",
            "#FDE047",
        );
    } else if let Some(route) = &player.route_badge {
        draw_tag(
            ctx,
            player.pos.x - 4.0,
            player.pos.y - 20.0,
            route,
            "#38BDF8",
        );
    } else if let Some(k) = player.carrying_key {
        draw_tag(
            ctx,
            player.pos.x - 4.0,
            player.pos.y - 20.0,
            &format!("KEY#{}", k + 1),
            "#FCD34D",
        );
    } else if player.has_secret {
        draw_tag(
            ctx,
            player.pos.x - 8.0,
            player.pos.y - 20.0,
            "SECRET",
            "#D8B4FE",
        );
    }
}

fn draw_geeko_body(
    ctx: &CanvasRenderingContext2d,
    player: &Player,
    is_clone: bool,
    assets: &HashMap<String, HtmlImageElement>,
) {
    if player.in_pod && !player.in_mech {
        if let Some(astro) = get_ready_img(assets, "geeko_astronaut_sheet") {
            let blink_alpha = if player.pod_timer < 1.8 && ((player.anim_time * 16.0).sin() < 0.0) {
                0.55
            } else {
                1.0
            };
            ctx.set_global_alpha(blink_alpha);
            let frame = if !player.grounded {
                if player.vel.y < 0.0 {
                    3.0
                } else {
                    4.0
                }
            } else if player.vel.x.abs() > 15.0 || player.vel.y.abs() > 15.0 {
                if ((player.anim_time * 9.0) as usize) % 2 == 0 {
                    1.0
                } else {
                    2.0
                }
            } else {
                0.0
            };
            let dw = 50.0;
            let dh = 50.0;
            let dx = player.pos.x + (player.size.x - dw) * 0.5;
            let dy = player.pos.y + player.size.y - dh + 3.0;
            draw_sprite_frame(
                ctx,
                astro,
                frame * 128.0,
                0.0,
                128.0,
                128.0,
                dx,
                dy,
                dw,
                dh,
                player.facing < 0.0,
            );
            ctx.set_global_alpha(1.0);
            return;
        }
    }

    if let Some(sheet) = get_ready_img(assets, "geeko_sheet") {
        let frame = if player.in_mech {
            5.0
        } else if !player.grounded {
            if player.vel.y < 0.0 {
                3.0
            } else {
                4.0
            }
        } else if (player.vel.x.abs() > 15.0 || player.vel.y.abs() > 15.0) || is_clone {
            if ((player.anim_time * 9.0) as usize) % 2 == 0 {
                1.0
            } else {
                2.0
            }
        } else {
            0.0
        };
        let dw = if player.in_mech { 54.0 } else { 46.0 };
        let dh = if player.in_mech { 54.0 } else { 46.0 };
        let dx = player.pos.x + (player.size.x - dw) * 0.5;
        let dy = player.pos.y + player.size.y - dh + 3.0;
        draw_sprite_frame(
            ctx,
            sheet,
            frame * 128.0,
            0.0,
            128.0,
            128.0,
            dx,
            dy,
            dw,
            dh,
            player.facing < 0.0,
        );
        return;
    }

    let px = player.pos.x;
    let py = player.pos.y;
    let w = player.size.x;
    let h = player.size.y;
    let dir = if player.facing >= 0.0 { 1.0 } else { -1.0 };

    if player.in_mech {
        ctx.set_fill_style_str("#0075A8");
        ctx.fill_rect(px - 6.0, py + 8.0, w + 12.0, h - 6.0);
        ctx.set_stroke_style_str("#38BDF8");
        ctx.set_line_width(2.0);
        ctx.stroke_rect(px - 6.0, py + 8.0, w + 12.0, h - 6.0);
    }

    let tail_x = if dir > 0.0 { px - 5.0 } else { px + w + 5.0 };
    let tail_wag = (player.anim_time * 8.0).sin() * 2.0;
    ctx.set_stroke_style_str(if is_clone { "#38BDF8" } else { "#30BA78" });
    ctx.set_line_width(4.0);
    ctx.begin_path();
    let _ = ctx.arc(
        tail_x,
        py + h - 10.0 + tail_wag,
        6.0,
        0.0,
        std::f64::consts::PI * 1.45,
    );
    ctx.stroke();

    ctx.set_fill_style_str(if is_clone { "#0EA5E9" } else { "#30BA78" });
    ctx.fill_rect(px + 2.0, py + 7.0, w - 4.0, h - 11.0);
    let snout_x = if dir > 0.0 { px + w - 8.0 } else { px - 2.0 };
    ctx.fill_rect(snout_x, py + 9.0, 10.0, 11.0);

    ctx.set_fill_style_str("#A7F3D0");
    ctx.fill_rect(px + 6.0, py + 18.0, w - 12.0, 7.0);

    ctx.set_fill_style_str("#0075A8");
    ctx.fill_rect(px + 4.0, py + 15.0, w - 8.0, 4.0);

    let eye_x = if dir > 0.0 { px + w - 10.0 } else { px + 4.0 };
    ctx.set_fill_style_str("#FFFFFF");
    ctx.fill_rect(eye_x, py + 7.0, 7.0, 7.0);
    ctx.set_fill_style_str("#0F172A");
    let pupil_x = if dir > 0.0 { eye_x + 3.0 } else { eye_x + 1.0 };
    ctx.fill_rect(pupil_x, py + 9.0, 3.0, 3.0);

    ctx.set_fill_style_str("#0075A8");
    ctx.fill_rect(px + 5.0, py - 2.0, w - 10.0, 7.0);
    ctx.set_fill_style_str("#38BDF8");
    ctx.fill_rect(px + 5.0, py + 3.0, w - 10.0, 2.0);
    ctx.set_fill_style_str("#0C4A6E");
    ctx.fill_rect(px, py + 5.0, w, 3.0);

    let stride = if player.vel.x.abs() > 15.0 && player.grounded {
        (player.anim_time * 16.0).sin() * 3.0
    } else {
        0.0
    };
    ctx.set_fill_style_str("#15803D");
    ctx.fill_rect(px + 5.0 + stride, py + h - 4.0, 6.0, 4.0);
    ctx.fill_rect(px + w - 11.0 - stride, py + h - 4.0, 6.0, 4.0);
}

fn draw_boss_and_clusters(
    ctx: &CanvasRenderingContext2d,
    boss: &crate::types::BossState,
    assets: &HashMap<String, HtmlImageElement>,
    time: f64,
) {
    if boss.is_subway_boss {
        let bx = boss.pos.x;
        let by = boss.pos.y;
        let blinking = boss.flash_timer > 0.0 && (time * 32.0).sin() > 0.0;
        if let Some(boss_img) = get_ready_img(assets, "boss_traffic_overlord") {
            if blinking {
                ctx.set_global_alpha(0.25);
            } else if boss.defeated {
                ctx.set_global_alpha(0.55);
            }
            let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                boss_img,
                bx - 64.0,
                by - 48.0,
                128.0,
                96.0,
            );
            ctx.set_global_alpha(1.0);
        } else {
            ctx.set_fill_style_str(if boss.defeated {
                "#30BA78"
            } else if blinking {
                "#FFFFFF"
            } else {
                "#7F1D1D"
            });
            ctx.fill_rect(bx - 44.0, by - 28.0, 88.0, 58.0);
            ctx.set_stroke_style_str(if boss.defeated { "#6EE7B7" } else { "#EF4444" });
            ctx.set_line_width(3.0);
            ctx.stroke_rect(bx - 44.0, by - 28.0, 88.0, 58.0);
        }
        if blinking {
            ctx.set_fill_style_str("rgba(255, 255, 255, 0.55)");
            ctx.fill_rect(bx - 48.0, by - 36.0, 96.0, 72.0);
        }
        if boss.defeated {
            ctx.set_fill_style_str("rgba(48, 186, 120, 0.52)");
            ctx.begin_path();
            let _ = ctx.arc(bx, by, 54.0, 0.0, std::f64::consts::TAU);
            ctx.fill();
            ctx.set_stroke_style_str("#6EE7B7");
            ctx.set_line_width(3.5);
            ctx.stroke();
            draw_tag(ctx, bx - 54.0, by - 58.0, "200 OK — NEUTRALIZED!", "#6EE7B7");
        } else if boss.shielded_v1 {
            let pulse = 0.45 + (time * 8.0).sin().abs() * 0.35;
            ctx.set_stroke_style_str(&format!("rgba(56, 189, 248, {pulse:.2})"));
            ctx.set_line_width(3.5);
            ctx.begin_path();
            let _ = ctx.arc(bx, by, 54.0, 0.0, std::f64::consts::TAU);
            ctx.stroke();
            draw_tag(ctx, bx - 54.0, by - 58.0, "426 SHIELD (NEEDS v2)", "#7DD3FC");
        } else {
            draw_tag(ctx, bx - 48.0, by - 52.0, "TRAFFIC OVERLORD", "#FCA5A5");
        }
        return;
    }

    let cluster_xs = [120.0, 480.0, 840.0];
    let names = ["ON-PREM CLUSTER", "CLOUD AWS CLUSTER", "EDGE CLUSTER"];
    for i in 0..3 {
        let cx = cluster_xs[i];
        let hp = boss.cluster_health[i] as f64;
        let is_target = boss.active && !boss.defeated && boss.target_cluster as usize == i;
        if is_target {
            let pulse = 0.25 + (time * 10.0).sin().abs() * 0.25;
            ctx.set_fill_style_str(&format!("rgba(239, 68, 68, {pulse:.2})"));
            ctx.fill_rect(cx - 105.0, 120.0, 210.0, 320.0);
        }
        draw_tag(ctx, cx - 55.0, 456.0, names[i], "#CBD5E1");
        ctx.set_fill_style_str("#0F172A");
        ctx.fill_rect(cx - 50.0, 464.0, 100.0, 8.0);
        ctx.set_fill_style_str(if hp > 50.0 { "#30BA78" } else { "#EF4444" });
        ctx.fill_rect(cx - 50.0, 464.0, hp, 8.0);
    }

    if boss.defeated {
        return;
    }

    let bx = boss.pos.x;
    let by = boss.pos.y + (time * 3.0).sin() * 6.0;

    // SUSE-Green Counter-Beam animation (drawn behind boss)
    if boss.beam_timer > 0.0 {
        if let Some(beam_img) = get_ready_img(assets, "fx_counter_beam") {
            let beam_x = (boss.beam_from_x + bx) * 0.5 - 32.0;
            let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                beam_img,
                beam_x,
                by + 10.0,
                64.0,
                380.0 - by,
            );
        } else {
            ctx.set_stroke_style_str("#30BA78");
            ctx.set_line_width(10.0 * (boss.beam_timer / 0.35).min(1.0));
            ctx.begin_path();
            ctx.move_to(boss.beam_from_x, 380.0);
            ctx.line_to(bx, by + 16.0);
            ctx.stroke();
        }
    }

    let blinking = boss.flash_timer > 0.0 && (time * 32.0).sin() > 0.0;
    if let Some(boss_img) = get_ready_img(assets, "boss_traffic_spike") {
        if blinking {
            ctx.set_global_alpha(0.25);
        } else if boss.defeated {
            ctx.set_global_alpha(0.55);
        }
        let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
            boss_img,
            bx - 96.0,
            by - 48.0,
            192.0,
            96.0,
        );
        ctx.set_global_alpha(1.0);
    } else {
        ctx.set_fill_style_str(if boss.defeated {
            "#30BA78"
        } else if blinking {
            "#FFFFFF"
        } else {
            "#7F1D1D"
        });
        ctx.fill_rect(bx - 56.0, by - 22.0, 112.0, 44.0);
        ctx.set_stroke_style_str(if boss.defeated { "#6EE7B7" } else { "#EF4444" });
        ctx.set_line_width(3.0);
        ctx.stroke_rect(bx - 56.0, by - 22.0, 112.0, 44.0);
        ctx.set_fill_style_str("#FEF08A");
        ctx.fill_rect(bx - 28.0, by - 6.0, 14.0, 8.0);
        ctx.fill_rect(bx + 14.0, by - 6.0, 14.0, 8.0);
    }
    if boss.defeated {
        ctx.set_fill_style_str("rgba(48, 186, 120, 0.5)");
        ctx.begin_path();
        let _ = ctx.arc(bx, by, 72.0, 0.0, std::f64::consts::TAU);
        ctx.fill();
        ctx.set_stroke_style_str("#6EE7B7");
        ctx.set_line_width(3.5);
        ctx.stroke();
        draw_tag(ctx, bx - 48.0, by - 46.0, "AUTOSCALED (200 OK!)", "#6EE7B7");
    } else {
        draw_tag(ctx, bx - 48.0, by - 46.0, "THE TRAFFIC SPIKE", "#FCA5A5");
    }
}

fn draw_arcade_hud(
    ctx: &CanvasRenderingContext2d,
    level: &LevelData,
    player: &Player,
    clones: &[CloneBot],
    assets: &HashMap<String, HtmlImageElement>,
    score: u32,
    coins: u32,
    time: f64,
) {
    // Top-Left Street Fighter Player Frame
    let x0 = 16.0;
    let y0 = 14.0;

    // Portrait bezel
    ctx.set_fill_style_str("rgba(15, 23, 42, 0.92)");
    ctx.fill_rect(x0, y0, 52.0, 52.0);
    ctx.set_stroke_style_str("#FBBF24");
    ctx.set_line_width(2.5);
    ctx.stroke_rect(x0, y0, 52.0, 52.0);
    if let Some(portrait) = get_ready_img(assets, "geeko_portrait") {
        let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
            portrait,
            x0 + 2.0,
            y0 + 2.0,
            48.0,
            48.0,
        );
    }

    // Slanted Street Fighter Health Bar (GEEKO)
    let bx = x0 + 60.0;
    let by = y0 + 18.0;
    let bw = 220.0;
    let bh = 18.0;
    let pct = (player.health as f64 / player.max_health.max(1) as f64).clamp(0.0, 1.0);

    // Nameplate
    ctx.set_font("bold 13px 'Press Start 2P', 'Courier New', monospace");
    ctx.set_fill_style_str("#020617");
    let _ = ctx.fill_text("GEEKO", bx + 2.0, y0 + 13.0);
    ctx.set_fill_style_str("#F8FAFC");
    let _ = ctx.fill_text("GEEKO", bx, y0 + 11.0);

    // Red damage base + golden/green life bar
    ctx.set_fill_style_str("#7F1D1D");
    ctx.fill_rect(bx, by, bw, bh);
    let bar_color = if pct > 0.55 {
        "#FACC15"
    } else if pct > 0.28 {
        "#F59E0B"
    } else {
        "#EF4444"
    };
    ctx.set_fill_style_str(bar_color);
    ctx.fill_rect(bx + 2.0, by + 2.0, (bw - 4.0) * pct, bh - 4.0);
    // Specular shine strip
    ctx.set_fill_style_str("rgba(255,255,255,0.28)");
    ctx.fill_rect(bx + 2.0, by + 2.0, (bw - 4.0) * pct, 4.0);
    ctx.set_stroke_style_str("#F8FAFC");
    ctx.set_line_width(2.2);
    ctx.stroke_rect(bx, by, bw, bh);

    let stats_y = by + 24.0;

    // 3 Lives (K8s-Heart icons + x N) + Score + Coins right underneath
    if !level.is_top_down {
        for i in 0..3_u8 {
            let hx = bx + (i as f64) * 20.0;
            let hy = stats_y;
            let alive = i < player.lives;
            ctx.set_fill_style_str(if alive { "#30BA78" } else { "#334155" });
            ctx.begin_path();
            let _ = ctx.arc(hx + 6.0, hy + 6.0, 6.5, 0.0, std::f64::consts::TAU);
            ctx.fill();
            ctx.set_stroke_style_str(if alive { "#A7F3D0" } else { "#475569" });
            ctx.set_line_width(1.5);
            ctx.stroke();
            if alive {
                // Mini heart/core spark
                ctx.set_fill_style_str("#EF4444");
                ctx.fill_rect(hx + 4.0, hy + 4.0, 4.0, 4.0);
            }
        }
        draw_tag(
            ctx,
            bx + 62.0,
            stats_y + 11.0,
            &format!("x{}", player.lives),
            "#A7F3D0",
        );
    }

    // Score & Kube Coins badge
    let score_x = if level.is_top_down { bx } else { bx + 98.0 };
    let score_y = if level.is_top_down {
        by + 35.0
    } else {
        stats_y + 11.0
    };
    draw_tag(
        ctx,
        score_x,
        score_y,
        &format!("PTS {:05}", score),
        "#FDE047",
    );
    if let Some(coin_img) = get_ready_img(assets, "icon_kube_coin") {
        let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
            coin_img,
            score_x + 76.0,
            score_y - 15.0,
            18.0,
            18.0,
        );
    }
    draw_tag(
        ctx,
        score_x + 97.0,
        score_y,
        &format!("x{:02}", coins),
        "#FDE047",
    );

    // Top-Right Street Fighter Boss VS Bar (World 2 Subway Boss or World 5 Finale)
    if let Some(boss) = &level.boss {
        if !boss.defeated && (!boss.is_subway_boss || (player.pos.x - boss.pos.x).abs() < 850.0) {
            let rx = CANVAS_W - 236.0;
            let bar_y = by;
            let label_y = y0 + 11.0;
            let bpct = (boss.hp as f64 / boss.max_hp.max(1) as f64).clamp(0.0, 1.0);
            ctx.set_font("bold 11px 'Press Start 2P', 'Courier New', monospace");
            ctx.set_fill_style_str("#FCA5A5");
            let b_title = if boss.is_subway_boss {
                if boss.shielded_v1 {
                    "OVERLORD [426]"
                } else {
                    "TRAFFIC OVERLORD"
                }
            } else {
                "TRAFFIC SPIKE"
            };
            let _ = ctx.fill_text(b_title, rx, label_y);
            ctx.set_fill_style_str("#1E1B4B");
            ctx.fill_rect(rx, bar_y, 220.0, bh);
            ctx.set_fill_style_str("#EF4444");
            let fill_w = 216.0 * bpct;
            ctx.fill_rect(rx + 2.0 + (216.0 - fill_w), bar_y + 2.0, fill_w, bh - 4.0);
            ctx.set_stroke_style_str("#F8FAFC");
            ctx.set_line_width(2.2);
            ctx.stroke_rect(rx, bar_y, 220.0, bh);

            let vs_pulse = 0.75 + (time * 6.0).sin() * 0.25;
            ctx.set_global_alpha(vs_pulse);
            draw_tag(ctx, CANVAS_W * 0.5 - 12.0, bar_y + 13.0, "VS", "#FBBF24");
            ctx.set_global_alpha(1.0);
        }
    }

    // Live Kubernetes Deployment Reconciliation HUD in Stage 2!
    if level.id == "deployment-speedway" {
        let desired = if clones.is_empty() { 1 } else { 3 };
        let ready = if clones.is_empty() {
            1
        } else {
            1 + clones.iter().filter(|c| c.alive).count()
        };
        let healing = !clones.is_empty() && ready < desired;
        let img_ver = if player.v2_weapon { "app:v2" } else { "app:v1" };
        let status_txt = if healing {
            format!("DEPLOY: subway-web | desired: {desired} | ready: {ready}/{desired} SELF-HEALING! | {img_ver}")
        } else {
            format!("DEPLOY: subway-web | desired: {desired} | ready: {ready}/{desired} | {img_ver}")
        };
        let col = if healing {
            "#FBBF24"
        } else if player.v2_weapon && ready == 3 {
            "#6EE7B7"
        } else {
            "#7DD3FC"
        };
        draw_tag(ctx, 298.0, 26.0, &status_txt, col);
    }

    // Live Kubernetes Service & Ingress Status HUD in World 3!
    if level.id == "ingress-highway" {
        let svc = if level.service_bridge_active {
            "ClusterIP: 10.96.4.12 READY"
        } else {
            "ClusterIP: Pending [Activate Totem]"
        };
        let route = player.route_badge.as_deref().unwrap_or("none");
        let col = if level.service_bridge_active {
            "#6EE7B7"
        } else {
            "#FBBF24"
        };
        draw_tag(
            ctx,
            298.0,
            26.0,
            &format!("SVC: {svc} | BADGE: {route}"),
            col,
        );
    }
}

fn arrow_path(ctx: &CanvasRenderingContext2d, ox: f64, oy: f64) {
    ctx.begin_path();
    ctx.move_to(-28.0 + ox, -8.0 + oy);
    ctx.line_to(2.0 + ox, -8.0 + oy);
    ctx.line_to(2.0 + ox, -17.0 + oy);
    ctx.line_to(30.0 + ox, 0.0 + oy);
    ctx.line_to(2.0 + ox, 17.0 + oy);
    ctx.line_to(2.0 + ox, 8.0 + oy);
    ctx.line_to(-28.0 + ox, 8.0 + oy);
    ctx.close_path();
}

fn draw_pod_hp(ctx: &CanvasRenderingContext2d, x: f64, y: f64, frac: f64) {
    let w = 36.0;
    let h = 5.0;
    let bx = x + 2.0;
    let by = y - 9.0;
    let pct = frac.clamp(0.0, 1.0);
    ctx.set_fill_style_str("#0F172A");
    ctx.fill_rect(bx, by, w, h);
    if pct > 0.0 {
        let color = if pct > 0.5 {
            "#30BA78"
        } else if pct > 0.25 {
            "#FBBF24"
        } else {
            "#EF4444"
        };
        ctx.set_fill_style_str(color);
        ctx.fill_rect(bx + 1.0, by + 1.0, (w - 2.0) * pct, h - 2.0);
    }
    ctx.set_stroke_style_str("#E2E8F0");
    ctx.set_line_width(1.0);
    ctx.stroke_rect(bx, by, w, h);
}

fn draw_tag(ctx: &CanvasRenderingContext2d, x: f64, y: f64, text: &str, color: &str) {
    ctx.set_font("bold 15px 'VT323', 'Courier New', monospace");
    let measured = ctx
        .measure_text(text)
        .map(|m| m.width())
        .unwrap_or_else(|_| (text.len() as f64) * 7.5);
    ctx.set_fill_style_str("rgba(15, 23, 42, 0.85)");
    ctx.fill_rect(x - 3.0, y - 12.0, measured + 8.0, 15.0);
    ctx.set_fill_style_str("#020617");
    let _ = ctx.fill_text(text, x + 2.0, y + 1.0);
    ctx.set_fill_style_str(color);
    let _ = ctx.fill_text(text, x + 1.0, y);
}

#[allow(clippy::too_many_arguments)]
fn render_enduro_scene(
    ctx: &CanvasRenderingContext2d,
    enduro: &EnduroState,
    player: &Player,
    assets: &HashMap<String, HtmlImageElement>,
    score: u32,
    coins: u32,
    time: f64,
) {
    let horizon_y = 216.0;
    let road_h = CANVAS_H - horizon_y;

    // 1. Top Gear 3000 Sky & Shifting Cyber-City Horizon (Dawn -> Sunset -> Neon TLS Night)
    let (sky_top, sky_bot, ground_a, ground_b) = match enduro.sector {
        1 => ("#071026", "#162A4A", "#07151A", "#0B2026"),
        2 => ("#220D33", "#4F193E", "#120C21", "#1B1230"),
        _ => ("#030612", "#0C152B", "#040914", "#081022"),
    };
    ctx.set_fill_style_str(sky_top);
    ctx.fill_rect(0.0, 0.0, CANVAS_W, horizon_y * 0.55);
    ctx.set_fill_style_str(sky_bot);
    ctx.fill_rect(0.0, horizon_y * 0.55, CANVAS_W, horizon_y * 0.45);

    if let Some(sky_img) = get_ready_img(assets, "tg_horizon_sky") {
        let sx_off = (enduro.curve * 90.0 + enduro.distance * 0.12).rem_euclid(CANVAS_W);
        ctx.set_global_alpha(if enduro.sector >= 3 { 0.78 } else { 0.94 });
        let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
            sky_img,
            -sx_off,
            horizon_y - 180.0,
            CANVAS_W,
            180.0,
        );
        if sx_off > 0.5 {
            let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                sky_img,
                CANVAS_W - sx_off,
                horizon_y - 180.0,
                CANVAS_W,
                180.0,
            );
        }
        ctx.set_global_alpha(1.0);
    }

    // 2. Pseudo-3D Curved Highway Strips (from horizon down to bottom)
    let project = |world_x: f64, rel_z: f64| -> (f64, f64, f64) {
        let p = (1.0 - rel_z).clamp(0.0, 1.25);
        let p_curve = p * p; // perspective foreshortening!
        let sy = horizon_y + p_curve * road_h;
        let rw = 34.0 + p_curve * 370.0;
        let road_cx = CANVAS_W * 0.5 + enduro.curve * (1.0 - p_curve).powi(2) * 185.0
            - enduro.player_x * p_curve * 115.0;
        let sx = road_cx + world_x * rw * 0.78;
        let scale = 0.18 + p_curve * 0.92;
        (sx, sy, scale)
    };

    let strips = 72usize;
    let strip_h = road_h / strips as f64;
    for i in 0..strips {
        let p0 = i as f64 / strips as f64;
        let p1 = (i + 1) as f64 / strips as f64;
        let y0 = horizon_y + p0 * road_h;
        let depth_z = 1.0 - p0.sqrt();
        let seg_d = enduro.distance + depth_z * ENDURO_VIEW_RANGE;
        let band = ((seg_d * 0.055) as i32).rem_euclid(2) == 0;

        // Cyber terrain shoulders
        ctx.set_fill_style_str(if band { ground_a } else { ground_b });
        ctx.fill_rect(0.0, y0, CANVAS_W, strip_h + 1.2);

        let p_road = p0;
        let rw = 34.0 + p_road * 370.0;
        let road_cx = CANVAS_W * 0.5 + enduro.curve * (1.0 - p_road).powi(2) * 185.0
            - enduro.player_x * p_road * 115.0;

        // Neon Curbs (left & right)
        let curb_w = (4.0 + p_road * 16.0).max(3.0);
        let curb_col = if enduro.sector == 1 {
            if band { "#38BDF8" } else { "#F59E0B" }
        } else if band {
            "#30BA78"
        } else {
            "#38BDF8"
        };
        ctx.set_fill_style_str(curb_col);
        ctx.fill_rect(road_cx - rw - curb_w, y0, rw * 2.0 + curb_w * 2.0, strip_h + 1.2);

        // Asphalt surface
        ctx.set_fill_style_str(if band { "#111827" } else { "#1E293B" });
        ctx.fill_rect(road_cx - rw, y0, rw * 2.0, strip_h + 1.2);

        // 3 IP Lane Dividers (dashed in Sector 1, glowing ClusterIP rails in Sector 2+)
        if band || enduro.sector >= 2 {
            let lane_col = if enduro.sector >= 2 {
                "rgba(56, 189, 248, 0.55)"
            } else {
                "rgba(226, 232, 240, 0.55)"
            };
            ctx.set_fill_style_str(lane_col);
            let dash_w = (1.5 + p_road * 4.5).max(1.5);
            for div in [-0.34, 0.34] {
                ctx.fill_rect(road_cx + div * rw * 0.78 - dash_w * 0.5, y0, dash_w, strip_h + 1.0);
            }
        }
        let _ = p1;
    }

    // 3. Roadside Neon Pylons & Finish Arch
    for k in 0..8 {
        let base_d = ((enduro.distance / 75.0).floor() + k as f64) * 75.0;
        let rel_z = (base_d - enduro.distance) / ENDURO_VIEW_RANGE;
        if !(0.02..=0.98).contains(&rel_z) {
            continue;
        }
        for side in [-1.42, 1.42] {
            let (px, py, sc) = project(side, rel_z);
            let pw = 10.0 * sc;
            let ph = 52.0 * sc;
            ctx.set_fill_style_str("#0F172A");
            ctx.fill_rect(px - pw * 0.5, py - ph, pw, ph);
            ctx.set_fill_style_str(if enduro.sector >= 2 { "#30BA78" } else { "#38BDF8" });
            ctx.fill_rect(px - pw * 0.6, py - ph, pw * 1.2, 8.0 * sc);
        }
    }

    if let Some(fd) = enduro.finish_d {
        let rel_z = (fd - enduro.distance) / ENDURO_VIEW_RANGE;
        if (0.0..=0.98).contains(&rel_z) {
            let (lx, ly, sc) = project(-1.15, rel_z);
            let (rx, _, _) = project(1.15, rel_z);
            let arch_w = (rx - lx).max(20.0);
            let arch_h = 95.0 * sc;
            ctx.set_fill_style_str("#065F46");
            ctx.fill_rect(lx, ly - arch_h, 16.0 * sc, arch_h);
            ctx.fill_rect(rx - 16.0 * sc, ly - arch_h, 16.0 * sc, arch_h);
            ctx.fill_rect(lx, ly - arch_h, arch_w, 24.0 * sc);
            draw_tag(ctx, (lx + rx) * 0.5 - 38.0, ly - arch_h + 14.0 * sc, "200 OK FINISH", "#6EE7B7");
        }
    }

    // 4. Depth-Sorted Obstacles & Cars (far-to-near)
    enum DrawItem {
        Obs(usize, f64),
        Car(usize, f64),
    }
    let mut order: Vec<DrawItem> = Vec::new();
    for (i, o) in enduro.obstacles.iter().enumerate() {
        let rz = (o.d - enduro.distance) / ENDURO_VIEW_RANGE;
        if (-0.06..=0.96).contains(&rz) {
            order.push(DrawItem::Obs(i, rz));
        }
    }
    for (i, t) in enduro.targets.iter().enumerate() {
        let rz = (t.d - enduro.distance) / ENDURO_VIEW_RANGE;
        if (-0.06..=0.96).contains(&rz) {
            order.push(DrawItem::Car(i, rz));
        }
    }
    order.sort_by(|a, b| {
        let za = match a {
            DrawItem::Obs(_, z) | DrawItem::Car(_, z) => *z,
        };
        let zb = match b {
            DrawItem::Obs(_, z) | DrawItem::Car(_, z) => *z,
        };
        zb.partial_cmp(&za).unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut active_tether_screen: Option<(f64, f64, f64, String)> = None;

    for item in order {
        match item {
            DrawItem::Obs(idx, rz) => {
                let o = &enduro.obstacles[idx];
                let (sx, sy, sc) = project(o.x, rz);
                match o.kind {
                    HazardKind::NitroStrip => {
                        let w = 64.0 * sc;
                        let h = 24.0 * sc;
                        ctx.set_stroke_style_str("#38BDF8");
                        ctx.set_line_width((3.2 * sc).max(1.8));
                        for off in [-8.0 * sc, 4.0 * sc] {
                            ctx.begin_path();
                            ctx.move_to(sx - w * 0.42, sy + off);
                            ctx.line_to(sx, sy - h * 0.45 + off);
                            ctx.line_to(sx + w * 0.42, sy + off);
                            ctx.stroke();
                        }
                        if sc > 0.45 {
                            draw_tag(ctx, sx - 20.0, sy - h, "NITRO", "#6EE7B7");
                        }
                    }
                    HazardKind::HpOilTank => {
                        let sz = 44.0 * sc;
                        let bob = (time * 5.0 + o.d * 0.08).sin() * 4.0 * sc;
                        if let Some(img) = get_ready_img(assets, "hp_oil_tank") {
                            let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                                img,
                                sx - sz * 0.5,
                                sy - sz - bob,
                                sz,
                                sz,
                            );
                        } else {
                            ctx.set_fill_style_str("#30BA78");
                            ctx.fill_rect(sx - sz * 0.35, sy - sz - bob, sz * 0.7, sz * 0.85);
                        }
                        if sc > 0.42 {
                            draw_tag(ctx, sx - 16.0, sy - sz - 8.0, "+HP", "#6EE7B7");
                        }
                    }
                    HazardKind::ConfigPickup(cfg) => {
                        let sz = 46.0 * sc;
                        let bob = (time * 6.0 + o.d * 0.1).sin() * 5.0 * sc;
                        let (img_key, border) = match cfg {
                            crate::enduro::ConfigKind::Port8080 => ("icon_container_image", "#38BDF8"),
                            crate::enduro::ConfigKind::Tls443 => ("icon_env_config", "#FBBF24"),
                            crate::enduro::ConfigKind::IngressRoute => ("badge_api", "#6EE7B7"),
                        };
                        let cy = sy - sz * 0.5 - bob;
                        let pulse_r = sz * (0.68 + (time * 7.0).sin().abs() * 0.10);
                        // Bright SUSE green pickup circle around the config so it's unmistakable
                        ctx.set_fill_style_str("rgba(48, 186, 120, 0.24)");
                        ctx.begin_path();
                        let _ = ctx.arc(sx, cy, pulse_r, 0.0, std::f64::consts::TAU);
                        ctx.fill();
                        ctx.set_stroke_style_str("#30BA78");
                        ctx.set_line_width((3.6 * sc).max(1.8));
                        ctx.begin_path();
                        let _ = ctx.arc(sx, cy, pulse_r, 0.0, std::f64::consts::TAU);
                        ctx.stroke();
                        ctx.set_stroke_style_str("#6EE7B7");
                        ctx.set_line_width((1.6 * sc).max(1.0));
                        ctx.begin_path();
                        let _ = ctx.arc(sx, cy, pulse_r * 0.84, 0.0, std::f64::consts::TAU);
                        ctx.stroke();

                        if let Some(img) = get_ready_img(assets, img_key) {
                            let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                                img,
                                sx - sz * 0.5,
                                sy - sz - bob,
                                sz,
                                sz,
                            );
                        } else {
                            ctx.set_fill_style_str(border);
                            ctx.fill_rect(sx - sz * 0.4, sy - sz - bob, sz * 0.8, sz * 0.8);
                        }
                        if sc > 0.35 {
                            draw_tag(ctx, sx - 28.0, cy - pulse_r - 6.0, cfg.label(), "#6EE7B7");
                        }
                    }
                    HazardKind::KubeCoin => {
                        let sz = 36.0 * sc;
                        let bob = (time * 6.0 + o.d * 0.1).sin() * 4.0 * sc;
                        if let Some(img) = get_ready_img(assets, "icon_kube_coin") {
                            let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                                img,
                                sx - sz * 0.5,
                                sy - sz - bob,
                                sz,
                                sz,
                            );
                        } else {
                            ctx.set_fill_style_str("#FBBF24");
                            ctx.fill_rect(sx - sz * 0.4, sy - sz - bob, sz * 0.8, sz * 0.8);
                        }
                    }
                    HazardKind::HelmRelic => {
                        let sz = 52.0 * sc;
                        let bob = (time * 4.0).sin() * 6.0 * sc;
                        if let Some(img) = get_ready_img(assets, "artifact_helm_wheel") {
                            let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                                img,
                                sx - sz * 0.5,
                                sy - sz - bob,
                                sz,
                                sz,
                            );
                        }
                        if sc > 0.35 {
                            draw_tag(ctx, sx - 40.0, sy - sz - 12.0, "HELM WHEEL", "#FDE047");
                        }
                    }
                    _ => {
                        let frame = match o.kind {
                            HazardKind::Cone404 => 0.0,
                            HazardKind::HoleDeadIp => 1.0,
                            HazardKind::OilSlick503 => 2.0,
                            _ => 3.0,
                        };
                        if o.kind == HazardKind::HoleDeadIp && o.warning_timer > 0.0 {
                            let pulse = 0.5 + (time * 22.0).sin().abs() * 0.5;
                            ctx.set_stroke_style_str(&format!("rgba(245, 158, 11, {pulse:.2})"));
                            ctx.set_line_width(3.0 * sc);
                            ctx.begin_path();
                            let _ = ctx.ellipse(sx, sy - 6.0 * sc, 28.0 * sc, 12.0 * sc, 0.0, 0.0, std::f64::consts::TAU);
                            ctx.stroke();
                        } else if let Some(h_sheet) = get_ready_img(assets, "tg_hazards_sheet") {
                            let sz = if o.kind == HazardKind::BossBarrel502 {
                                62.0 * sc
                            } else {
                                52.0 * sc
                            };
                            draw_sprite_frame(
                                ctx,
                                h_sheet,
                                frame * 96.0,
                                0.0,
                                96.0,
                                96.0,
                                sx - sz * 0.5,
                                sy - sz * 0.85,
                                sz,
                                sz,
                                false,
                            );
                        } else {
                            let sz = 42.0 * sc;
                            ctx.set_fill_style_str("#EF4444");
                            ctx.fill_rect(sx - sz * 0.5, sy - sz, sz, sz);
                        }
                    }
                }
            }
            DrawItem::Car(idx, rz) => {
                let t = &enduro.targets[idx];
                let (sx, sy, sc) = project(t.x, rz);
                let is_boss = t.kind == TargetKind::BossRig;
                let dw = (if is_boss { 164.0 } else { 104.0 }) * sc;
                let dh = (if is_boss { 148.0 } else { 96.0 }) * sc;
                let dx = sx - dw * 0.5;
                let dy = sy - dh * 0.82;

                // Floor shadow
                draw_floor_ellipse(ctx, sx, sy + 2.0 * sc, dw * 0.44);

                let frame = match t.kind {
                    TargetKind::PodIp if t.fixed => 1.0,
                    TargetKind::PodIp => 0.0,
                    TargetKind::IngressVan => 2.0,
                    TargetKind::BossRig => 3.0,
                };
                let boss_blinking =
                    is_boss && !t.fixed && enduro.boss_hit_flash > 0.0 && (time * 30.0).sin() > 0.0;
                if is_boss && t.fixed {
                    // Happy 200 OK bright SUSE green aura around repaired Proxy Boss!
                    ctx.set_fill_style_str("rgba(48, 186, 120, 0.42)");
                    ctx.begin_path();
                    let _ = ctx.arc(sx, dy + dh * 0.5, dw * 0.64, 0.0, std::f64::consts::TAU);
                    ctx.fill();
                    ctx.set_stroke_style_str("#6EE7B7");
                    ctx.set_line_width(4.0);
                    ctx.stroke();
                }
                if let Some(car_sheet) = get_ready_img(assets, "tg_enemy_cars") {
                    if boss_blinking {
                        ctx.set_global_alpha(0.22);
                    } else if is_boss && t.fixed {
                        ctx.set_global_alpha(0.55);
                    }
                    draw_sprite_frame(
                        ctx,
                        car_sheet,
                        frame * 128.0,
                        0.0,
                        128.0,
                        128.0,
                        dx,
                        dy,
                        dw,
                        dh,
                        false,
                    );
                    ctx.set_global_alpha(1.0);
                } else {
                    ctx.set_fill_style_str(if t.fixed {
                        "#30BA78"
                    } else if boss_blinking {
                        "#FFFFFF"
                    } else {
                        "#0284C7"
                    });
                    ctx.fill_rect(dx, dy, dw, dh);
                }
                if boss_blinking {
                    // Bright hit flash overlay so each config hit clearly blinks the Boss!
                    ctx.set_fill_style_str("rgba(255, 255, 255, 0.65)");
                    ctx.fill_rect(dx + dw * 0.12, dy + dh * 0.14, dw * 0.76, dh * 0.72);
                } else if is_boss && t.fixed {
                    // Turn the defeated Boss clearly SUSE Green with a happy 200 OK badge!
                    ctx.set_fill_style_str("rgba(48, 186, 120, 0.68)");
                    ctx.fill_rect(dx + dw * 0.12, dy + dh * 0.16, dw * 0.76, dh * 0.68);
                    ctx.set_stroke_style_str("#A7F3D0");
                    ctx.set_line_width(3.0);
                    ctx.stroke_rect(dx + dw * 0.12, dy + dh * 0.16, dw * 0.76, dh * 0.68);
                }

                // Target bracket + Label + Loading Bar!
                let is_active = enduro.active_target_idx == Some(idx);
                if is_active {
                    ctx.set_stroke_style_str("#6EE7B7");
                    ctx.set_line_width(2.5);
                    ctx.stroke_rect(dx - 4.0, dy - 4.0, dw + 8.0, dh + 6.0);
                    active_tether_screen = Some((sx, dy + dh * 0.5, t.progress, t.label.clone()));
                }
                if sc > 0.32 {
                    let col = if t.fixed {
                        "#6EE7B7"
                    } else if is_boss {
                        "#FCA5A5"
                    } else {
                        "#7DD3FC"
                    };
                    let tag = if t.fixed && is_boss {
                        "200 OK PROXY (HAPPY!)".to_string()
                    } else if t.fixed {
                        format!("{} OK", t.label)
                    } else if is_boss {
                        let hits = enduro.boss_configs_done.iter().filter(|&&b| b).count();
                        format!("BAD PROXY (502) [{hits}/3 FIXED]")
                    } else {
                        t.label.clone()
                    };
                    draw_tag(ctx, sx - 54.0, dy - 16.0, &tag, col);

                    if !t.fixed && !is_boss && (t.progress > 0.0 || is_active) {
                        let bw = (76.0 * sc).max(56.0);
                        let bh = 8.0;
                        let bx = sx - bw * 0.5;
                        let by = dy - 12.0;
                        ctx.set_fill_style_str("#0F172A");
                        ctx.fill_rect(bx, by, bw, bh);
                        ctx.set_fill_style_str(if is_active { "#30BA78" } else { "#F59E0B" });
                        ctx.fill_rect(bx + 1.0, by + 1.0, (bw - 2.0) * (t.progress / 100.0), bh - 2.0);
                        ctx.set_stroke_style_str("#F8FAFC");
                        ctx.set_line_width(1.2);
                        ctx.stroke_rect(bx, by, bw, bh);
                    }
                }
            }
        }
    }

    // 5. Geeko's Top Gear 3000 Cabriolet + Mechanic Spark Tether!
    let (car_sx, car_sy, _) = project(enduro.player_x, 0.0);
    let rattle = if enduro.speed > 200.0 {
        (time * 36.0).sin() * 1.4
    } else {
        0.0
    };
    let cab_w = 136.0;
    let cab_h = 128.0;
    let cab_x = car_sx - cab_w * 0.5;
    let cab_y = (car_sy - cab_h * 0.78).min(CANVAS_H - cab_h + 6.0) + rattle;

    draw_floor_ellipse(ctx, car_sx, cab_y + cab_h - 14.0, 56.0);

    // Exhaust flames (brighter during Nitro!)
    let flame_len = if enduro.nitro_timer > 0.0 { 22.0 } else { 10.0 } + (time * 40.0).sin().abs() * 6.0;
    for ex_off in [-18.0, 18.0] {
        ctx.set_fill_style_str(if enduro.nitro_timer > 0.0 { "#38BDF8" } else { "#F97316" });
        ctx.begin_path();
        ctx.move_to(car_sx + ex_off - 5.0, cab_y + cab_h - 24.0);
        ctx.line_to(car_sx + ex_off + 5.0, cab_y + cab_h - 24.0);
        ctx.line_to(car_sx + ex_off, cab_y + cab_h - 24.0 + flame_len);
        ctx.close_path();
        ctx.fill();
    }

    let lean_frame = if enduro.wrench_side < 0 || enduro.steer_lean < 0 {
        1.0
    } else if enduro.wrench_side > 0 || enduro.steer_lean > 0 {
        2.0
    } else {
        0.0
    };
    let swing_frame = if enduro.wrench_pulse_timer > 0.0 {
        lean_frame + 3.0
    } else {
        lean_frame
    };
    if let Some(cab_sheet) = get_ready_img(assets, "tg_cabriolet_sheet") {
        if enduro.hit_invuln > 0.0 && ((time * 18.0).sin() > 0.0) {
            ctx.set_global_alpha(0.45);
        }
        draw_sprite_frame(
            ctx,
            cab_sheet,
            swing_frame * 128.0,
            0.0,
            128.0,
            128.0,
            cab_x,
            cab_y,
            cab_w,
            cab_h,
            false,
        );
        ctx.set_global_alpha(1.0);
    } else {
        ctx.set_fill_style_str("#30BA78");
        ctx.fill_rect(cab_x + 20.0, cab_y + 30.0, cab_w - 40.0, cab_h - 40.0);
    }

    // Active wrench flash arc whenever [F]/[Space] is pulsed!
    if enduro.wrench_pulse_timer > 0.0 {
        let dir = if enduro.wrench_side != 0 {
            enduro.wrench_side as f64
        } else if enduro.steer_lean != 0 {
            enduro.steer_lean as f64
        } else {
            1.0
        };
        let sx = car_sx + dir * 36.0;
        let sy = cab_y + 34.0;
        ctx.set_stroke_style_str("#6EE7B7");
        ctx.set_line_width(3.0);
        ctx.begin_path();
        let _ = ctx.arc(sx, sy, 14.0, -0.8, 1.4);
        ctx.stroke();
    }

    // Mechanic Geeko's Sparking Wrench Tether!
    if let Some((tx, ty, prog, lbl)) = active_tether_screen {
        let wx = car_sx + (enduro.wrench_side as f64) * 28.0;
        let wy = cab_y + 38.0;
        let pulsing = enduro.wrench_pulse_timer > 0.0;
        ctx.set_stroke_style_str(if pulsing { "#6EE7B7" } else { "#38BDF8" });
        ctx.set_line_width(if pulsing { 5.0 } else { 2.8 });
        ctx.begin_path();
        ctx.move_to(wx, wy);
        let mid_x = (wx + tx) * 0.5;
        let mid_y = (wy + ty) * 0.5 - 14.0 + (time * 38.0).sin() * 6.0;
        ctx.line_to(mid_x, mid_y);
        ctx.line_to(tx, ty);
        ctx.stroke();

        draw_tag(
            ctx,
            car_sx - 56.0,
            cab_y - 10.0,
            &format!("PULSE [F/SPACE]! {lbl}: {:.0}%", prog),
            if pulsing { "#6EE7B7" } else { "#FDE047" },
        );
    } else if let Some(cfg) = enduro.held_config {
        draw_tag(
            ctx,
            car_sx - 76.0,
            cab_y - 12.0,
            &format!("THROW [F/SPACE]: {} ->", cfg.label()),
            "#6EE7B7",
        );
    }

    // Thrown Config Projectiles bouncing down the highway toward the Boss (reusing Stage 1/3 icons)!
    for shot in &enduro.shots {
        let rz = (shot.d - enduro.distance) / ENDURO_VIEW_RANGE;
        if !(0.0..=0.98).contains(&rz) {
            continue;
        }
        let (sx, sy, sc) = project(shot.x, rz);
        let sz = 40.0 * sc;
        let hop_y = shot.z * sc * 0.9;
        let (img_key, col) = match shot.kind {
            crate::enduro::ConfigKind::Port8080 => ("icon_container_image", "#38BDF8"),
            crate::enduro::ConfigKind::Tls443 => ("icon_env_config", "#FBBF24"),
            crate::enduro::ConfigKind::IngressRoute => ("badge_api", "#6EE7B7"),
        };

        // Ground shadow on asphalt shrinks & fades as config bounces upward
        let shadow_scale = (1.0 - (shot.z / 75.0)).clamp(0.45, 1.0);
        ctx.set_fill_style_str("rgba(2, 6, 23, 0.52)");
        ctx.begin_path();
        let _ = ctx.ellipse(
            sx,
            sy - 2.0 * sc,
            sz * 0.42 * shadow_scale,
            sz * 0.14 * shadow_scale,
            0.0,
            0.0,
            std::f64::consts::TAU,
        );
        ctx.fill();

        // Impact ripple ring right on asphalt bounce
        if shot.bounces > 0 && shot.z < 7.0 {
            ctx.set_stroke_style_str(col);
            ctx.set_line_width((2.5 * sc).max(1.0));
            ctx.begin_path();
            let _ = ctx.ellipse(
                sx,
                sy - 2.0 * sc,
                sz * 0.62,
                sz * 0.22,
                0.0,
                0.0,
                std::f64::consts::TAU,
            );
            ctx.stroke();
        }

        let draw_y = sy - sz - hop_y;
        if let Some(img) = get_ready_img(assets, img_key) {
            let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                img,
                sx - sz * 0.5,
                draw_y,
                sz,
                sz,
            );
        } else {
            ctx.set_fill_style_str(col);
            ctx.fill_rect(sx - sz * 0.5, draw_y, sz, sz * 0.72);
        }
        if sc > 0.32 {
            draw_tag(ctx, sx - 24.0, draw_y - 4.0, shot.kind.label(), col);
        }
    }

    // 6. Top Gear 3000 HUD (Portrait, Lives, Score, Coins, 504 TTL, Speedometer!)
    draw_arcade_hud(
        ctx,
        &LevelData {
            id: "ingress-3000".into(),
            name: String::new(),
            subtitle: String::new(),
            theme: String::new(),
            is_top_down: false,
            is_belt_scroller: false,
            width: CANVAS_W,
            height: CANVAS_H,
            spawn: Vec2::default(),
            tiles: vec![],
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
        },
        player,
        &[],
        assets,
        score,
        coins,
        time,
    );

    // Top-Center TTL (504 Timeout) & Sector Status
    let sec_lbl = match enduro.sector {
        1 => {
            let done = enduro.targets.iter().filter(|t| t.fixed).count();
            format!("SECTOR 1/3: ClusterIP ({done}/3 Pods)")
        }
        2 => {
            let done = enduro.targets.iter().filter(|t| t.fixed).count();
            format!("SECTOR 2/3: Ingress ({done}/2 Routes)")
        }
        3 => {
            let st = enduro.targets.first().map(|t| t.boss_stage + 1).unwrap_or(1);
            let bug = match st {
                1 => "PORT 80->8080",
                2 => "TLS 443 CERT",
                _ => "INGRESS ROUTE",
            };
            format!("SECTOR 3/3: FIX 502 PROXY ({st}/3: {bug})")
        }
        _ => "FINAL SPRINT: CROSS 200 OK ARCH!".to_string(),
    };
    let ttl_col = if enduro.ttl < 12.0 {
        "#EF4444"
    } else if enduro.ttl < 25.0 {
        "#FBBF24"
    } else {
        "#6EE7B7"
    };
    draw_tag(ctx, 305.0, 24.0, &format!("TTL (504): {:.1}s | {sec_lbl}", enduro.ttl), ttl_col);
    if enduro.sector == 3 {
        let mark = |done: bool| if done { "✓" } else { "·" };
        let chk = format!(
            "[{}] PORT 8080   [{}] TLS 443   [{}] ROUTE /api",
            mark(enduro.boss_configs_done[0]),
            mark(enduro.boss_configs_done[1]),
            mark(enduro.boss_configs_done[2]),
        );
        draw_tag(ctx, 305.0, 44.0, &chk, "#E2E8F0");
    }

    // Bottom-Right Drawn Analog + Digital Car Speedometer Dial!
    draw_enduro_speedometer(ctx, enduro.speed, enduro.nitro_timer > 0.0);
}

fn draw_enduro_speedometer(ctx: &CanvasRenderingContext2d, speed: f64, nitro: bool) {
    let cx = CANVAS_W - 96.0;
    let cy = CANVAS_H - 28.0;
    let r = 68.0;
    let kmh = (speed * 0.92).round() as u32;
    let frac = ((speed - 90.0) / 255.0).clamp(0.0, 1.0);

    // Outer metallic gauge housing
    ctx.set_fill_style_str("rgba(10, 17, 34, 0.90)");
    ctx.begin_path();
    let _ = ctx.arc(cx, cy, r + 6.0, std::f64::consts::PI, std::f64::consts::TAU);
    ctx.line_to(cx + r + 6.0, cy + 16.0);
    ctx.line_to(cx - r - 6.0, cy + 16.0);
    ctx.close_path();
    ctx.fill();

    ctx.set_stroke_style_str(if nitro { "#38BDF8" } else { "#475569" });
    ctx.set_line_width(3.0);
    ctx.begin_path();
    let _ = ctx.arc(cx, cy, r + 4.0, std::f64::consts::PI, std::f64::consts::TAU);
    ctx.stroke();

    // Colored RPM/Speed arc bands (green -> cyan -> redline)
    let bands = [
        (std::f64::consts::PI, std::f64::consts::PI * 1.45, "#30BA78"),
        (std::f64::consts::PI * 1.45, std::f64::consts::PI * 1.78, "#38BDF8"),
        (std::f64::consts::PI * 1.78, std::f64::consts::TAU, "#EF4444"),
    ];
    ctx.set_line_width(6.0);
    for (a0, a1, col) in bands {
        ctx.set_stroke_style_str(col);
        ctx.begin_path();
        let _ = ctx.arc(cx, cy, r - 6.0, a0, a1);
        ctx.stroke();
    }

    // Tick marks around the dial
    for i in 0..=10 {
        let ang = std::f64::consts::PI + (i as f64 / 10.0) * std::f64::consts::PI;
        let x1 = cx + ang.cos() * (r - 14.0);
        let y1 = cy + ang.sin() * (r - 14.0);
        let x2 = cx + ang.cos() * (r - 3.0);
        let y2 = cy + ang.sin() * (r - 3.0);
        ctx.set_stroke_style_str("#E2E8F0");
        ctx.set_line_width(if i % 2 == 0 { 2.2 } else { 1.2 });
        ctx.begin_path();
        ctx.move_to(x1, y1);
        ctx.line_to(x2, y2);
        ctx.stroke();
    }

    // Sweeping speedometer needle
    let needle_ang = std::f64::consts::PI + frac * std::f64::consts::PI;
    let nx = cx + needle_ang.cos() * (r - 12.0);
    let ny = cy + needle_ang.sin() * (r - 12.0);
    ctx.set_stroke_style_str(if nitro { "#7DD3FC" } else { "#FACC15" });
    ctx.set_line_width(3.2);
    ctx.begin_path();
    ctx.move_to(cx, cy);
    ctx.line_to(nx, ny);
    ctx.stroke();

    // Center pivot cap
    ctx.set_fill_style_str("#F8FAFC");
    ctx.begin_path();
    let _ = ctx.arc(cx, cy, 5.5, 0.0, std::f64::consts::TAU);
    ctx.fill();

    // Digital readout & Nitro indicator inside bottom bar
    draw_tag(
        ctx,
        cx - 32.0,
        cy + 14.0,
        &format!("{kmh:03} KM/H"),
        if nitro { "#7DD3FC" } else { "#6EE7B7" },
    );
    if nitro {
        draw_tag(ctx, cx - 22.0, cy - 26.0, "NITRO!", "#38BDF8");
    }
}
