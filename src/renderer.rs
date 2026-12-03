use std::collections::{HashMap, HashSet};
use web_sys::{CanvasRenderingContext2d, HtmlImageElement};

use crate::deployment::{DeployPhase, DeploymentCrate};
use crate::physics::{collect_dynamic_solids, deploy_door_open, DEPLOY_DOOR_H};
use crate::types::{
    CloneBot, Enemy, EnemyKind, InteractableKind, LevelData, Particle, Player, Projectile, Rect,
    TileKind, Vec2, CANVAS_H, CANVAS_W,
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
    completed: &HashSet<String>,
    assets: &HashMap<String, HtmlImageElement>,
    cam: Vec2,
    scale_x: f64,
    scale_y: f64,
    score: u32,
    coins: u32,
    time: f64,
    deploy: &DeploymentCrate,
) {
    let _ = ctx.set_transform(scale_x, 0.0, 0.0, scale_y, 0.0, 0.0);
    ctx.set_image_smoothing_enabled(true);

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

    // 3. Tiles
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
    }

    // 5. Boss Arena Cluster Islands & Beams (World 5)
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
            ) {
                draw_ground_shadow(
                    ctx,
                    level,
                    item.rect.x + item.rect.w * 0.5,
                    item.rect.y + item.rect.h,
                    item.rect.w * 0.55,
                );
            }
        }
        draw_interactable(ctx, item, player, completed, assets, time);
    }

    draw_deployment_crate(ctx, level, deploy, assets, time);
    for item in &level.interactables {
        if item.active && matches!(item.kind, InteractableKind::DeployKey) {
            draw_deploy_key(ctx, &item.rect, time);
        }
    }

    // 7. Enemies & ground shadows
    for enemy in &level.enemies {
        if !enemy.active {
            continue;
        }
        if !level.is_top_down {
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

    // 7b. RAM Patch Projectiles (+32Mi)
    for proj in projectiles {
        if !proj.active {
            continue;
        }
        ctx.set_fill_style_str("#38BDF8");
        ctx.fill_rect(proj.pos.x, proj.pos.y, proj.size.x, proj.size.y);
        ctx.set_fill_style_str("#A7F3D0");
        ctx.fill_rect(
            proj.pos.x + 2.0,
            proj.pos.y + 2.0,
            proj.size.x - 4.0,
            proj.size.y - 4.0,
        );
        draw_tag(ctx, proj.pos.x - 6.0, proj.pos.y - 4.0, "+32Mi", "#6EE7B7");
    }

    // 8. ReplicaSet Clones (World 2)
    for clone in clones {
        if clone.alive && !level.is_top_down {
            draw_ground_shadow(ctx, level, clone.pos.x + 14.0, clone.pos.y + 30.0, 14.0);
        }
        draw_clone(ctx, clone, assets, time);
    }

    // 9. Player (Geeko + Cowboy Hat / Pod / Mech) & ground shadow
    if level.is_top_down {
        ctx.set_fill_style_str("rgba(0, 0, 0, 0.46)");
        ctx.begin_path();
        let _ = ctx.ellipse(
            player.pos.x + player.size.x * 0.5,
            player.pos.y + player.size.y + 1.0,
            16.0,
            6.5,
            0.0,
            0.0,
            std::f64::consts::TAU,
        );
        ctx.fill();
    } else {
        draw_ground_shadow(
            ctx,
            level,
            player.pos.x + player.size.x * 0.5,
            player.pos.y + player.size.y,
            16.0,
        );
    }
    draw_geeko(ctx, player, assets, time);
    if level.id == "deployment-speedway" {
        draw_deploy_arrow(ctx, level, player, deploy, time);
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
    draw_arcade_hud(ctx, level, player, assets, score, coins, time);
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
        let offset = (cam.x * 0.25).rem_euclid(CANVAS_W);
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
            ctx.set_fill_style_str("#0F172A");
            ctx.fill_rect(r.x, r.y + 8.0, r.w, r.h - 8.0);
            let bounce = (time * 6.0).sin().abs() * 2.0;
            ctx.set_fill_style_str("#30BA78");
            ctx.fill_rect(r.x + 2.0, r.y - bounce, r.w - 4.0, 10.0);
            ctx.set_fill_style_str("#6EE7B7");
            ctx.fill_rect(r.x + 6.0, r.y - bounce + 2.0, r.w - 12.0, 3.0);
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

fn draw_deployment_crate(
    ctx: &CanvasRenderingContext2d,
    level: &LevelData,
    deploy: &DeploymentCrate,
    assets: &HashMap<String, HtmlImageElement>,
    time: f64,
) {
    let mut bays: Vec<(u8, Rect)> = level
        .interactables
        .iter()
        .filter_map(|item| match item.kind {
            InteractableKind::DeployBay(idx) => Some((idx, item.rect)),
            _ => None,
        })
        .collect();
    if bays.is_empty() {
        return;
    }
    bays.sort_by_key(|(idx, _)| *idx);

    let first = bays[0].1;
    let last = bays[bays.len() - 1].1;
    let frame = Rect::new(
        first.x - 10.0,
        first.y - 28.0,
        last.x + last.w - first.x + 20.0,
        first.h + 36.0,
    );
    // Socket centers measured on deploy_idle.png / deploy_active.png.
    // The three bay rects are lined up on those docks.
    const DOCK_X: [f64; 3] = [0.3112, 0.5001, 0.6865];
    const DOCK_Y: f64 = 0.546;
    let powered = deploy.phase == DeployPhase::Healed;
    let housing_key = if powered {
        "deploy_active"
    } else {
        "deploy_idle"
    };
    let housing = get_ready_img(assets, housing_key).and_then(|img| {
        let img_w = img.width() as f64;
        let img_h = img.height() as f64;
        if bays.len() < 3 || img_w < 1.0 || img_h < 1.0 {
            return None;
        }
        let left = bays[0].1.center();
        let right = bays[2].1.center();
        let frac = DOCK_X[2] - DOCK_X[0];
        if frac < 0.05 {
            return None;
        }
        let dw = (right.x - left.x) / frac;
        let dh = dw * img_h / img_w;
        let dx = left.x - DOCK_X[0] * dw;
        let dy = left.y - DOCK_Y * dh;
        let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(img, dx, dy, dw, dh);
        Some(Rect::new(dx, dy, dw, dh))
    });
    let housed = housing.is_some();
    if !housed {
        ctx.set_fill_style_str("rgba(15, 23, 42, 0.72)");
        ctx.fill_rect(frame.x, frame.y, frame.w, frame.h);
        ctx.set_stroke_style_str("#38BDF8");
        ctx.set_line_width(2.0);
        ctx.stroke_rect(frame.x, frame.y, frame.w, frame.h);
    }

    let count = deploy.count();
    let counter_color = if count == 3 && powered {
        "#6EE7B7"
    } else if deploy.phase == DeployPhase::Draining {
        "#FCA5A5"
    } else {
        "#7DD3FC"
    };
    let title_y = housing.map(|r| r.y + r.h + 18.0).unwrap_or(frame.y);
    draw_tag(
        ctx,
        frame.x + 4.0,
        title_y - 16.0,
        "Deployment speedway-web",
        "#7DD3FC",
    );
    draw_tag(
        ctx,
        frame.x + 4.0,
        title_y,
        &format!("desired 3   current {count}/3"),
        counter_color,
    );

    for (idx, r) in &bays {
        let slot = *idx as usize;
        let filled = deploy.filled.get(slot).copied().unwrap_or(false);
        let terminating = deploy.phase == DeployPhase::Draining && slot == 1;
        if terminating {
            ctx.set_fill_style_str("rgba(239, 68, 68, 0.35)");
            ctx.fill_rect(r.x, r.y, r.w, r.h);
            ctx.set_stroke_style_str("#EF4444");
            ctx.set_line_width(2.0);
            ctx.stroke_rect(r.x, r.y, r.w, r.h);
            draw_tag(ctx, r.x - 18.0, r.y + r.h + 4.0, "Terminating", "#FCA5A5");
        } else if filled {
            let img_key = if deploy.v2.get(slot).copied().unwrap_or(false) {
                "pod_healthy"
            } else if ((time * 6.0 + slot as f64).sin() > 0.0)
                && deploy.phase == DeployPhase::Sealing
            {
                "pod_applying"
            } else {
                "pod_healthy"
            };
            if let Some(pod_img) = get_ready_img(assets, img_key) {
                let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                    pod_img,
                    r.x + 4.0,
                    r.y + 4.0,
                    r.w - 8.0,
                    r.h - 10.0,
                );
            } else {
                ctx.set_fill_style_str("#166534");
                ctx.fill_rect(r.x + 6.0, r.y + 8.0, r.w - 12.0, r.h - 16.0);
            }
            let label = if deploy.v2.get(slot).copied().unwrap_or(false) {
                "app:v2"
            } else {
                "app:v1"
            };
            draw_tag(ctx, r.x - 2.0, r.y + r.h + 2.0, label, "#6EE7B7");
        } else if !housed {
            ctx.set_stroke_style_str("#64748B");
            ctx.set_line_width(2.0);
            ctx.stroke_rect(r.x + 4.0, r.y + 8.0, r.w - 8.0, r.h - 14.0);
            draw_tag(ctx, r.x + 6.0, r.y + r.h + 2.0, "empty", "#94A3B8");
        }
    }

    if deploy.phase == DeployPhase::Draining {
        if let Some((_, r)) = bays.iter().find(|(idx, _)| *idx == 1) {
            let y = r.y - 180.0 + deploy.drone_fall() * 180.0;
            ctx.set_fill_style_str("#38BDF8");
            ctx.fill_rect(r.x + 4.0, y, r.w - 8.0, 8.0);
            ctx.set_fill_style_str("#0075A8");
            ctx.fill_rect(r.x + 16.0, y + 8.0, 18.0, 10.0);
            if let Some(pod_img) = get_ready_img(assets, "pod_applying") {
                let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                    pod_img,
                    r.x + 6.0,
                    y + 16.0,
                    r.w - 12.0,
                    28.0,
                );
            }
            draw_tag(ctx, r.x - 16.0, y - 14.0, "SELF-HEAL", "#7DD3FC");
        }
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
                let open = deploy_door_open(item.triggered, item.timer);
                draw_deploy_wall(ctx, r, assets, open);
            }
        }
        InteractableKind::ReplicaSetPad => {
            let color = if item.triggered { "#30BA78" } else { "#38BDF8" };
            ctx.set_fill_style_str("#0F172A");
            ctx.fill_rect(r.x, r.y, r.w, r.h);
            ctx.set_fill_style_str(color);
            ctx.fill_rect(r.x + 4.0, r.y, r.w - 8.0, 6.0);
            draw_tag(ctx, r.x - 10.0, r.y - 8.0, "replicas: 3", color);
        }
        InteractableKind::DeployBay(_) | InteractableKind::DeployKey => {}
        InteractableKind::Rocket => {
            if item.active {
                draw_rocket_sprite(ctx, r.x + r.w * 0.5, r.y, r.h, time, true);
                draw_tag(ctx, r.x - 16.0, r.y - 14.0, "ROCKET", "#7DD3FC");
            }
        }
        InteractableKind::PressurePlate(idx) => {
            let color = if item.triggered { "#30BA78" } else { "#F59E0B" };
            ctx.set_fill_style_str(color);
            let h = if item.triggered { 5.0 } else { 10.0 };
            ctx.fill_rect(r.x, r.y + (r.h - h), r.w, h);
            draw_tag(ctx, r.x + 8.0, r.y - 6.0, &format!("P{}", idx + 1), color);
        }
        InteractableKind::RollingUpdateTrigger => {
            if !item.triggered {
                ctx.set_fill_style_str("#38BDF8");
                ctx.fill_rect(r.x, r.y, r.w, r.h);
                draw_tag(ctx, r.x - 24.0, r.y - 8.0, "ROLLING UPDATE", "#38BDF8");
            }
        }
        InteractableKind::ShiftingPod { ip, .. } => {
            let warn = (item.timer > 2.4) && ((time * 16.0).sin() > 0.0);
            ctx.set_fill_style_str(if warn { "#F59E0B" } else { "#0075A8" });
            ctx.fill_rect(r.x, r.y, r.w, r.h);
            ctx.set_stroke_style_str("#38BDF8");
            ctx.stroke_rect(r.x, r.y, r.w, r.h);
            draw_tag(ctx, r.x + 4.0, r.y - 6.0, ip, "#BAE6FD");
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
                let c = if route == "/api" {
                    "#38BDF8"
                } else {
                    "#30BA78"
                };
                let bob = (time * 4.5).sin() * 4.0;
                ctx.set_fill_style_str(c);
                ctx.fill_rect(r.x, r.y + bob, r.w, r.h);
                draw_tag(ctx, r.x - 2.0, r.y + bob - 6.0, route, c);
            }
        }
        InteractableKind::IngressGate { route } => {
            if item.active {
                let c = if route == "/api" {
                    "#38BDF8"
                } else {
                    "#30BA78"
                };
                ctx.set_fill_style_str("rgba(15,23,42,0.75)");
                ctx.fill_rect(r.x, r.y, r.w, r.h);
                ctx.set_stroke_style_str(c);
                ctx.set_line_width(3.0);
                ctx.stroke_rect(r.x, r.y, r.w, r.h);
                draw_tag(ctx, r.x - 10.0, r.y - 8.0, &format!("Ingress {route}"), c);
            }
        }
        InteractableKind::FiberRailStart { end_x } => {
            ctx.set_stroke_style_str("#38BDF8");
            ctx.set_line_width(4.0);
            ctx.begin_path();
            ctx.move_to(r.x + 12.0, r.y + 18.0);
            ctx.line_to(*end_x, r.y + 18.0);
            ctx.stroke();
            draw_tag(ctx, r.x - 12.0, r.y - 8.0, "FIBER RAIL", "#38BDF8");
        }
        InteractableKind::DataKey(idx) => {
            if item.active {
                let bob = (time * 4.0).sin() * 4.0;
                ctx.set_fill_style_str("#F59E0B");
                ctx.fill_rect(r.x, r.y + bob, r.w, r.h);
                draw_tag(
                    ctx,
                    r.x - 8.0,
                    r.y + bob - 6.0,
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
                ctx.set_fill_style_str("#A855F7");
                ctx.fill_rect(r.x, r.y + bob, r.w, r.h);
                draw_tag(ctx, r.x - 12.0, r.y + bob - 6.0, "SECRET ******", "#D8B4FE");
            }
        }
        InteractableKind::LaserWall => {
            if item.active {
                ctx.set_fill_style_str("rgba(168, 85, 247, 0.55)");
                ctx.fill_rect(r.x, r.y, r.w, r.h);
                ctx.set_stroke_style_str("#C084FC");
                ctx.stroke_rect(r.x, r.y, r.w, r.h);
                draw_tag(ctx, r.x - 18.0, r.y - 8.0, "SECRET GATE", "#D8B4FE");
            }
        }
        InteractableKind::AutoScaleButton { cluster_idx } => {
            let c = if item.triggered { "#30BA78" } else { "#F59E0B" };
            ctx.set_fill_style_str("#0F172A");
            ctx.fill_rect(r.x, r.y + 6.0, r.w, r.h - 6.0);
            ctx.set_fill_style_str(c);
            ctx.fill_rect(r.x + 4.0, r.y, r.w - 8.0, 10.0);
            let name = match cluster_idx {
                0 => "On-Prem [E]",
                1 => "Cloud AWS [E]",
                _ => "Edge [E]",
            };
            draw_tag(ctx, r.x - 10.0, r.y - 8.0, name, c);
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
            ctx.set_fill_style_str("#1E293B");
            ctx.fill_rect(r.x, r.y, r.w, r.h);
            ctx.set_stroke_style_str("#C084FC");
            ctx.set_line_width(2.5);
            ctx.stroke_rect(r.x, r.y, r.w, r.h);
            let bob = (time * 3.5).sin() * 3.0;
            ctx.set_fill_style_str("#A855F7");
            ctx.fill_rect(r.x + 14.0, r.y + 14.0 + bob, 20.0, 20.0);
            draw_tag(ctx, r.x - 16.0, r.y - 8.0, "etcd Museum [E]", "#D8B4FE");
        }
        InteractableKind::Checkpoint => {
            let c = if item.triggered { "#30BA78" } else { "#64748B" };
            ctx.set_fill_style_str("#94A3B8");
            ctx.fill_rect(r.x + 4.0, r.y, 4.0, r.h);
            ctx.set_fill_style_str(c);
            ctx.fill_rect(r.x + 8.0, r.y + 2.0, 18.0, 12.0);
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

    // 1. High-Res Inside-a-Server Motherboard Map (2400x1520 -> 1200x760)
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

    // 2. Animated PCB Bus Traces & Power-Up Illumination over Server Socket Bays
    let draw_floor_zone =
        |x: f64, y: f64, w: f64, h: f64, title: &str, sub: &str, online: bool, color: &str| {
            ctx.set_global_alpha(if online { 0.88 } else { 0.55 });
            ctx.set_fill_style_str(if online {
                "rgba(12, 50, 44, 0.38)"
            } else {
                "rgba(2, 6, 23, 0.45)"
            });
            ctx.fill_rect(x, y, w, h);
            ctx.set_stroke_style_str(if online { color } else { "#334155" });
            ctx.set_line_width(if online { 2.6 } else { 1.2 });
            ctx.stroke_rect(x, y, w, h);
            ctx.set_font("bold 15px 'VT323', 'Courier New', monospace");
            ctx.set_fill_style_str(if online { color } else { "#94A3B8" });
            let _ = ctx.fill_text(title, x + 12.0, y + 22.0);
            ctx.set_font("bold 13px 'VT323', 'Courier New', monospace");
            let _ = ctx.fill_text(
                if online { sub } else { "BAY POWER: OFFLINE" },
                x + 12.0,
                y + 40.0,
            );
            ctx.set_global_alpha(1.0);
        };

    let draw_floor_pipe = |x1: f64, y1: f64, x2: f64, y2: f64, active: bool, color: &str| {
        ctx.set_global_alpha(if active { 0.92 } else { 0.22 });
        ctx.set_stroke_style_str(if active { color } else { "#475569" });
        ctx.set_line_width(if active { 3.0 } else { 1.2 });
        ctx.begin_path();
        ctx.move_to(x1, y1);
        ctx.line_to(x2, y2);
        ctx.stroke();
        if active {
            let t = (time * 0.55).fract();
            let px = x1 + (x2 - x1) * t;
            let py = y1 + (y2 - y1) * t;
            ctx.set_fill_style_str(color);
            ctx.begin_path();
            let _ = ctx.arc(px, py, 5.0, 0.0, std::f64::consts::TAU);
            ctx.fill();
        }
        ctx.set_global_alpha(1.0);
    };

    // Animated traces matching the server motherboard fiber channels
    draw_floor_pipe(335.0, 380.0, 845.0, 380.0, w3, "#38BDF8");
    draw_floor_pipe(790.0, 138.0, 995.0, 138.0, w2, "#30BA78");
    draw_floor_pipe(995.0, 138.0, 995.0, 240.0, w2, "#30BA78");
    draw_floor_pipe(600.0, 213.0, 600.0, 545.0, w4, "#C084FC");

    // 4 Server Socket Bay Architectural Overlays
    draw_floor_zone(
        70.0,
        240.0,
        265.0,
        280.0,
        "INGRESS + SERVICE BUS",
        "Ingress & ClusterIP ONLINE",
        w3,
        "#38BDF8",
    );
    draw_floor_zone(
        410.0,
        58.0,
        380.0,
        155.0,
        "CONTROL PLANE SOCKET",
        "API Server + Scheduler + Controller ONLINE",
        w2,
        "#30BA78",
    );
    draw_floor_zone(
        845.0,
        240.0,
        285.0,
        280.0,
        "WORKER NODE BLADES",
        "Kubelet + Pods Running ONLINE",
        w1,
        "#30BA78",
    );
    draw_floor_zone(
        410.0,
        545.0,
        380.0,
        155.0,
        "ETCD & PERSISTENT ARRAY",
        "etcd + PersistentVolumes BOUND",
        w4,
        "#C084FC",
    );

    // Center Rancher CPU Socket Ring
    let all_done = w1 && w2 && w3 && w4;
    ctx.set_stroke_style_str(if all_done { "#FBBF24" } else { "#334155" });
    ctx.set_line_width(if all_done { 3.2 } else { 1.5 });
    ctx.begin_path();
    let _ = ctx.arc(600.0, 362.0, 62.0, 0.0, std::f64::consts::TAU);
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

    if player.has_rocket {
        draw_rocket_pack(ctx, player, time);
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
    } else if player.carrying_pod_id.is_some() {
        if let Some(pod_img) = get_ready_img(assets, "pod_healthy") {
            let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                pod_img,
                hand_x - 4.0,
                hand_y - 8.0,
                32.0,
                32.0,
            );
        } else {
            ctx.set_fill_style_str("#166534");
            ctx.fill_rect(hand_x, hand_y, 22.0, 22.0);
            ctx.set_stroke_style_str("#30BA78");
            ctx.stroke_rect(hand_x, hand_y, 22.0, 22.0);
        }
        draw_tag(
            ctx,
            player.pos.x - 18.0,
            player.pos.y - 22.0,
            "HOLDING POD",
            "#6EE7B7",
        );
    } else if player.has_deploy_key {
        draw_deploy_key(ctx, &Rect::new(hand_x, hand_y, 18.0, 32.0), time);
        draw_tag(
            ctx,
            player.pos.x - 8.0,
            player.pos.y - 22.0,
            "KEY",
            "#FDE047",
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

fn draw_rocket_sprite(
    ctx: &CanvasRenderingContext2d,
    cx: f64,
    top: f64,
    body_h: f64,
    time: f64,
    lit: bool,
) {
    let body_w = 12.0;
    ctx.set_fill_style_str("#E0F2FE");
    ctx.begin_path();
    let _ = ctx.move_to(cx, top);
    let _ = ctx.line_to(cx - body_w * 0.55, top + 10.0);
    let _ = ctx.line_to(cx + body_w * 0.55, top + 10.0);
    ctx.fill();
    ctx.set_fill_style_str("#0369A1");
    ctx.fill_rect(cx - body_w * 0.5, top + 8.0, body_w, body_h - 14.0);
    ctx.set_fill_style_str("#7DD3FC");
    ctx.fill_rect(cx - body_w * 0.5, top + 12.0, body_w, 4.0);
    ctx.set_fill_style_str("#0284C7");
    ctx.begin_path();
    let _ = ctx.move_to(cx - body_w * 0.5, top + body_h - 10.0);
    let _ = ctx.line_to(cx - body_w, top + body_h);
    let _ = ctx.line_to(cx - body_w * 0.15, top + body_h - 4.0);
    ctx.fill();
    ctx.begin_path();
    let _ = ctx.move_to(cx + body_w * 0.5, top + body_h - 10.0);
    let _ = ctx.line_to(cx + body_w, top + body_h);
    let _ = ctx.line_to(cx + body_w * 0.15, top + body_h - 4.0);
    ctx.fill();
    if lit {
        let flick = (time * 24.0).sin().abs();
        let flame = 8.0 + flick * 10.0;
        ctx.set_fill_style_str("#F97316");
        ctx.begin_path();
        let _ = ctx.move_to(cx - 4.0, top + body_h - 2.0);
        let _ = ctx.line_to(cx + 4.0, top + body_h - 2.0);
        let _ = ctx.line_to(cx, top + body_h + flame);
        ctx.fill();
        ctx.set_fill_style_str("#FDE047");
        ctx.begin_path();
        let _ = ctx.move_to(cx - 2.0, top + body_h - 1.0);
        let _ = ctx.line_to(cx + 2.0, top + body_h - 1.0);
        let _ = ctx.line_to(cx, top + body_h + flame * 0.55);
        ctx.fill();
    }
}

fn draw_rocket_pack(ctx: &CanvasRenderingContext2d, player: &Player, time: f64) {
    let dir = if player.facing >= 0.0 { 1.0 } else { -1.0 };
    let flying = player.rocket_flight && !player.grounded;
    let cx = player.pos.x + player.size.x * 0.5 - dir * 10.0;
    let top = player.pos.y + 4.0;
    draw_rocket_sprite(ctx, cx, top, player.size.y - 4.0, time, flying);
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

    if let Some(boss_img) = get_ready_img(assets, "boss_traffic_spike") {
        let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
            boss_img,
            bx - 96.0,
            by - 48.0,
            192.0,
            96.0,
        );
    } else {
        ctx.set_fill_style_str("#7F1D1D");
        ctx.fill_rect(bx - 56.0, by - 22.0, 112.0, 44.0);
        ctx.set_stroke_style_str("#EF4444");
        ctx.set_line_width(3.0);
        ctx.stroke_rect(bx - 56.0, by - 22.0, 112.0, 44.0);
        ctx.set_fill_style_str("#FEF08A");
        ctx.fill_rect(bx - 28.0, by - 6.0, 14.0, 8.0);
        ctx.fill_rect(bx + 14.0, by - 6.0, 14.0, 8.0);
    }
    draw_tag(ctx, bx - 48.0, by - 46.0, "THE TRAFFIC SPIKE", "#FCA5A5");
}

fn draw_arcade_hud(
    ctx: &CanvasRenderingContext2d,
    level: &LevelData,
    player: &Player,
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

    // Compact GAS tank on the right. Appears once the rocket is equipped.
    let stats_y = by + 24.0;
    if player.has_rocket {
        let gw = 120.0;
        let gh = 11.0;
        let gx = CANVAS_W - 16.0 - gw;
        let gy = y0 + 16.0;
        let gpct = player.gas.clamp(0.0, 1.0);
        ctx.set_font("bold 9px 'Press Start 2P', 'Courier New', monospace");
        ctx.set_fill_style_str("#020617");
        let _ = ctx.fill_text("GAS", gx + 1.5, gy - 3.0);
        ctx.set_fill_style_str("#7DD3FC");
        let _ = ctx.fill_text("GAS", gx, gy - 4.5);
        ctx.set_fill_style_str("#082F49");
        ctx.fill_rect(gx, gy, gw, gh);
        ctx.set_fill_style_str(if gpct > 0.2 { "#38BDF8" } else { "#0284C7" });
        ctx.fill_rect(gx + 1.5, gy + 1.5, (gw - 3.0) * gpct, gh - 3.0);
        ctx.set_fill_style_str("rgba(255,255,255,0.35)");
        ctx.fill_rect(gx + 1.5, gy + 1.5, (gw - 3.0) * gpct, 2.5);
        ctx.set_stroke_style_str("#F8FAFC");
        ctx.set_line_width(1.5);
        ctx.stroke_rect(gx, gy, gw, gh);
    }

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

    // Top-Right Street Fighter Boss VS Bar (World 5)
    if let Some(boss) = &level.boss {
        if !boss.defeated {
            let rx = CANVAS_W - 236.0;
            let bpct = (boss.hp as f64 / boss.max_hp.max(1) as f64).clamp(0.0, 1.0);
            ctx.set_font("bold 11px 'Press Start 2P', 'Courier New', monospace");
            ctx.set_fill_style_str("#FCA5A5");
            let _ = ctx.fill_text("TRAFFIC SPIKE", rx, y0 + 11.0);
            ctx.set_fill_style_str("#1E1B4B");
            ctx.fill_rect(rx, by, 220.0, bh);
            ctx.set_fill_style_str("#EF4444");
            let fill_w = 216.0 * bpct;
            ctx.fill_rect(rx + 2.0 + (216.0 - fill_w), by + 2.0, fill_w, bh - 4.0);
            ctx.set_stroke_style_str("#F8FAFC");
            ctx.set_line_width(2.2);
            ctx.stroke_rect(rx, by, 220.0, bh);

            // Center VS flash
            let vs_pulse = 0.75 + (time * 6.0).sin() * 0.25;
            ctx.set_global_alpha(vs_pulse);
            draw_tag(ctx, CANVAS_W * 0.5 - 12.0, by + 13.0, "VS", "#FBBF24");
            ctx.set_global_alpha(1.0);
        }
    }
}

fn draw_deploy_wall(
    ctx: &CanvasRenderingContext2d,
    r: &Rect,
    assets: &HashMap<String, HtmlImageElement>,
    open: f64,
) {
    let door_h = DEPLOY_DOOR_H.min(r.h);
    let door_y = r.y + r.h - door_h;
    let wall_h = (door_y - r.y).max(0.0);
    let slide = door_h * open.clamp(0.0, 1.0);
    if wall_h > 0.0 {
        ctx.set_fill_style_str("#0F172A");
        ctx.fill_rect(r.x, r.y, r.w, wall_h);
        ctx.set_fill_style_str("#334155");
        ctx.fill_rect(r.x + 5.0, r.y, (r.w - 10.0).max(0.0), wall_h);
        ctx.set_fill_style_str("#F59E0B");
        ctx.fill_rect(r.x, r.y, 5.0, wall_h);
        ctx.fill_rect(r.x + r.w - 5.0, r.y, 5.0, wall_h);
        ctx.set_stroke_style_str("#F59E0B");
        ctx.set_line_width(2.0);
        let mut y = r.y - r.w;
        while y < door_y {
            ctx.begin_path();
            ctx.move_to(r.x + 6.0, y);
            ctx.line_to(r.x + r.w - 6.0, y + r.w * 0.8);
            ctx.stroke();
            y += 22.0;
        }
    }
    let drawn_y = door_y - slide;
    if let Some(door_img) = get_ready_img(assets, "door_metal_gate") {
        let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
            door_img,
            r.x - 8.0,
            drawn_y,
            r.w + 16.0,
            door_h,
        );
    } else {
        ctx.set_fill_style_str("#334155");
        ctx.fill_rect(r.x, drawn_y, r.w, door_h);
        ctx.set_stroke_style_str("#F59E0B");
        ctx.stroke_rect(r.x, drawn_y, r.w, door_h);
    }
    if open < 0.08 {
        let kx = r.x + r.w * 0.5;
        let ky = drawn_y + door_h * 0.55;
        ctx.set_fill_style_str("#FBBF24");
        ctx.begin_path();
        let _ = ctx.arc(kx, ky, 5.0, 0.0, std::f64::consts::TAU);
        ctx.fill();
        ctx.set_fill_style_str("#0F172A");
        ctx.begin_path();
        let _ = ctx.arc(kx, ky, 2.0, 0.0, std::f64::consts::TAU);
        ctx.fill();
        ctx.fill_rect(kx - 1.2, ky, 2.4, 7.0);
    }
    let label = if open > 0.95 { "OPEN" } else { "DEPLOY GATE" };
    draw_tag(ctx, r.x - 24.0, door_y - 8.0, label, "#FCD34D");
}

fn draw_deploy_key(ctx: &CanvasRenderingContext2d, r: &Rect, time: f64) {
    let bob = (time * 4.0).sin() * 3.0;
    let x = r.x;
    let y = r.y + bob;
    ctx.set_fill_style_str("#FBBF24");
    ctx.begin_path();
    let _ = ctx.arc(x + 7.0, y + 8.0, 6.5, 0.0, std::f64::consts::TAU);
    ctx.fill();
    ctx.set_fill_style_str("#0F172A");
    ctx.begin_path();
    let _ = ctx.arc(x + 7.0, y + 8.0, 2.4, 0.0, std::f64::consts::TAU);
    ctx.fill();
    ctx.set_fill_style_str("#FBBF24");
    ctx.fill_rect(x + 12.0, y + 6.0, 12.0, 3.5);
    ctx.fill_rect(x + 18.0, y + 9.5, 2.5, 4.5);
    ctx.fill_rect(x + 21.5, y + 9.5, 2.5, 3.5);
}

/// Big bouncing arrow, Final Fight style, aimed at the next empty dock.
fn draw_deploy_arrow(
    ctx: &CanvasRenderingContext2d,
    level: &LevelData,
    player: &Player,
    deploy: &DeploymentCrate,
    time: f64,
) {
    if player.carrying_pod_id.is_none() || deploy.phase != DeployPhase::Filling {
        return;
    }
    let target = level
        .interactables
        .iter()
        .find_map(|item| match item.kind {
            InteractableKind::DeployBay(idx)
                if !deploy.filled.get(idx as usize).copied().unwrap_or(true) =>
            {
                Some(item.rect.center())
            }
            _ => None,
        })
        .unwrap_or_else(|| Vec2::new(1893.0, 100.0));
    let from = Vec2::new(
        player.pos.x + player.size.x * 0.5,
        player.pos.y + player.size.y * 0.35,
    );
    let dx = target.x - from.x;
    let dy = target.y - from.y;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 70.0 {
        return;
    }
    let bob = (time * 7.5).sin() * 8.0;
    let pulse = 1.0 + (time * 7.5).sin() * 0.05;
    let dist = 46.0 + bob;
    let ox = from.x + dx / len * dist;
    let oy = from.y + dy / len * dist;
    ctx.save();
    let _ = ctx.translate(ox, oy);
    let _ = ctx.rotate(dy.atan2(dx));
    let _ = ctx.scale(pulse, pulse);
    ctx.set_fill_style_str("rgba(0, 0, 0, 0.4)");
    arrow_path(ctx, 2.0, 2.0);
    ctx.fill();
    ctx.set_fill_style_str("#FACC15");
    arrow_path(ctx, 0.0, 0.0);
    ctx.fill();
    ctx.set_stroke_style_str("#1C1917");
    ctx.set_line_width(3.5);
    ctx.stroke();
    ctx.set_fill_style_str("rgba(255, 255, 255, 0.7)");
    ctx.fill_rect(-24.0, -7.0, 24.0, 3.0);
    ctx.restore();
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
