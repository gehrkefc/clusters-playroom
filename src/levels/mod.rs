pub mod hub_plaza;
pub mod level1_pod_springs;
pub mod level2_deployment_speedway;
pub mod level3_ingress_highway;
pub mod level4_persistent_caverns;
pub mod level5_rancher_frontier;

use crate::types::{
    Enemy, EnemyKind, Interactable, InteractableKind, LevelData, Rect, Tile, TileKind, Vec2,
};

pub fn load_level_by_id(id: &str) -> Result<LevelData, String> {
    match id {
        "control-plane-plaza" => Ok(hub_plaza::build()),
        "test-room" => Ok(build_test_room()),
        "pod-springs" => Ok(level1_pod_springs::build()),
        "deployment-speedway" => Ok(level2_deployment_speedway::build()),
        "ingress-highway" => Ok(level3_ingress_highway::build()),
        "persistent-caverns" => Ok(level4_persistent_caverns::build()),
        "rancher-frontier" => Ok(level5_rancher_frontier::build()),
        _ => Err(format!("Unknown level_id: {id}")),
    }
}

fn build_test_room() -> LevelData {
    LevelData {
        id: "test-room".to_string(),
        name: "Sandbox Node".to_string(),
        subtitle: "Phase 1 Physics & Geeko Playground".to_string(),
        theme: "pod-springs".to_string(),
        is_top_down: false,
        is_belt_scroller: false,
        width: 1600.0,
        height: 540.0,
        spawn: Vec2::new(70.0, 380.0),
        tiles: vec![
            Tile::labeled(0.0, 460.0, 720.0, 80.0, TileKind::Solid, "Worker Node 01"),
            Tile::solid(260.0, 380.0, 120.0, 20.0),
            Tile::solid(460.0, 310.0, 130.0, 20.0),
            Tile::solid(640.0, 430.0, 56.0, 30.0), // step
            Tile {
                rect: Rect::new(648.0, 418.0, 40.0, 14.0),
                kind: TileKind::Spring,
                label: None,
            },
            Tile::labeled(780.0, 320.0, 260.0, 22.0, TileKind::Solid, "Pod Deck"),
            Tile::labeled(
                1080.0,
                460.0,
                520.0,
                80.0,
                TileKind::Solid,
                "Worker Node 02",
            ),
            Tile {
                rect: Rect::new(720.0, 490.0, 360.0, 50.0),
                kind: TileKind::Hazard,
                label: None,
            },
        ],
        enemies: vec![Enemy::basic(
            1,
            EnemyKind::OomKilled,
            Vec2::new(1180.0, 424.0),
            Vec2::new(65.0, 0.0),
            Vec2::new(34.0, 36.0),
            1110.0,
            1360.0,
            424.0,
            0.0,
        )],
        interactables: vec![
            Interactable {
                id: 1,
                rect: Rect::new(160.0, 412.0, 44.0, 48.0),
                kind: InteractableKind::PodStation,
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 2,
                rect: Rect::new(1460.0, 400.0, 44.0, 44.0),
                kind: InteractableKind::GoalCore {
                    title: "SANDBOX CORE".to_string(),
                    takeaway: "Geeko physics, coyote time, springs & Web Audio verified!"
                        .to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
        ],
        intro_tooltip: Some(
            "Move: A/D or Arrows | Jump: Space/W/Up | Action: E | Restart: R".to_string(),
        ),
        service_bridge_active: false,
        rolling_wave_x: None,
        rolling_done: false,
        pv_keys_stored: [false, false],
        ambush_bounds: None,
        go_banner_timer: 0.0,
        boss: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_levels_load_with_expected_objectives() {
        let worlds = [
            ("pod-springs", "kube-bot-proto"),
            ("deployment-speedway", "borg-cube"),
            ("ingress-highway", "helm-wheel"),
            ("persistent-caverns", "golden-hat"),
        ];
        for (world_id, expected_art) in worlds {
            let lvl = load_level_by_id(world_id).expect("level loads");
            assert!(lvl
                .interactables
                .iter()
                .any(|i| matches!(i.kind, InteractableKind::GoalCore { .. })));
            assert!(lvl.interactables.iter().any(|i| matches!(
                &i.kind,
                InteractableKind::Artifact { id, .. } if id == expected_art
            )));
        }

        let finale = load_level_by_id("rancher-frontier").expect("finale loads");
        assert!(finale.boss.is_some());

        let plaza = load_level_by_id("control-plane-plaza").expect("plaza loads");
        let portal_count = plaza
            .interactables
            .iter()
            .filter(|i| matches!(i.kind, InteractableKind::LevelPortal { .. }))
            .count();
        assert_eq!(portal_count, 5);
        assert!(plaza.tiles.len() >= 12, "plaza should have Astro-Bot sidewalk boundaries");
        let spawn_rect = crate::types::Rect::new(plaza.spawn.x, plaza.spawn.y, 28.0, 30.0);
        assert!(
            !plaza.tiles.iter().any(|t| t.rect.intersects(&spawn_rect)),
            "plaza spawn must sit cleanly inside the sidewalk"
        );

        let w1 = load_level_by_id("pod-springs").expect("w1 loads");
        let oom_count = w1.enemies.iter().filter(|e| e.supports_oom_tune).count();
        assert_eq!(oom_count, 2);
        assert!(w1
            .interactables
            .iter()
            .any(|i| matches!(i.kind, InteractableKind::LatestImageOrb { .. })));
        assert!(w1
            .interactables
            .iter()
            .any(|i| matches!(i.kind, InteractableKind::OomBriefingTrigger)));
        assert!(w1
            .interactables
            .iter()
            .any(|i| matches!(i.kind, InteractableKind::CrashLoopBriefingTrigger { .. })));
        assert!(w1
            .interactables
            .iter()
            .any(|i| matches!(i.kind, InteractableKind::EnvConfigChip { .. })));

        let w2 = load_level_by_id("deployment-speedway").expect("w2 loads");
        assert!(w2.boss.as_ref().is_some_and(|b| b.is_subway_boss && b.shielded_v1));
        assert!(w2
            .interactables
            .iter()
            .any(|i| matches!(i.kind, InteractableKind::ReplicaSetPad)));
        assert!(w2
            .interactables
            .iter()
            .any(|i| matches!(i.kind, InteractableKind::AmbushTrigger { .. })));
        assert!(w2
            .interactables
            .iter()
            .any(|i| matches!(i.kind, InteractableKind::EngineTemplateSlot)));
        assert!(w2
            .interactables
            .iter()
            .any(|i| matches!(i.kind, InteractableKind::BridgeAxeSwitch)));
        assert!(w2
            .interactables
            .iter()
            .any(|i| matches!(i.kind, InteractableKind::CoreGate)));
        let s2_ooms = w2.enemies.iter().filter(|e| e.supports_oom_tune).count();
        assert!(s2_ooms >= 6);
        let s2_modals = w2
            .interactables
            .iter()
            .filter(|i| matches!(i.kind, InteractableKind::CrashLoopBriefingTrigger { .. }))
            .count();
        assert_eq!(s2_modals, 4);
        assert!(w2.enemies.len() >= 5);
    }

    #[test]
    fn subway_overlord_requires_v2_rollout() {
        let w2 = load_level_by_id("deployment-speedway").expect("w2 loads");
        let boss = w2.boss.expect("subway boss present");
        assert!(boss.is_subway_boss);
        assert!(boss.shielded_v1);
        assert_eq!(boss.hp, boss.max_hp);
    }
}
