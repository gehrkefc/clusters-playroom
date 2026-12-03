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
        let bays = w2
            .interactables
            .iter()
            .filter(|i| matches!(i.kind, InteractableKind::DeployBay(_)))
            .count();
        assert_eq!(bays, 3);
        assert_eq!(w2.enemies.iter().filter(|e| e.supports_oom_tune).count(), 2);
        assert!(w2.enemies.iter().any(|e| {
            e.kind == crate::types::EnemyKind::CrashLoopBackOff && e.pod_name == "speedway-api"
        }));
        let gate = w2
            .interactables
            .iter()
            .find(|i| matches!(i.kind, InteractableKind::ReplicaGate))
            .expect("deploy gate");
        assert!(
            gate.rect.y < 128.0 && gate.rect.y + gate.rect.h >= 440.0,
            "the deploy gate closes the fly-out from the sky pad to the floor"
        );
        let key = w2
            .interactables
            .iter()
            .find(|i| matches!(i.kind, InteractableKind::DeployKey))
            .expect("deploy key");
        assert!(
            !key.active,
            "the key stays hidden until the deployment is healed"
        );
        let bay0 = w2
            .interactables
            .iter()
            .find(|i| matches!(i.kind, InteractableKind::DeployBay(0)))
            .expect("bay 0");
        assert!(
            key.rect.x + key.rect.w < bay0.rect.x,
            "the key does not sit in a pod dock"
        );
        assert!(w2
            .interactables
            .iter()
            .any(|i| { matches!(i.kind, InteractableKind::Rocket) && i.rect.x < 200.0 }));
    }

    #[test]
    fn sky_deployment_is_a_cape_flight_away() {
        use crate::audio::AudioSynth;
        use crate::input::InputState;
        use crate::physics::step_player;
        use crate::types::Player;

        let w2 = load_level_by_id("deployment-speedway").expect("w2 loads");
        let pad = w2
            .tiles
            .iter()
            .find(|t| t.kind == TileKind::OneWay)
            .expect("one sky pad");
        assert!(pad.rect.y < 360.0, "the Deployment pad sits in the sky");
        assert_eq!(
            w2.tiles
                .iter()
                .filter(|t| t.kind == TileKind::OneWay)
                .count(),
            1,
            "the stair ledges are gone"
        );
        assert!(
            !w2.tiles
                .iter()
                .any(|t| { t.kind == TileKind::Solid && t.rect.y < 400.0 && t.rect.x > 1600.0 }),
            "no wall blocks the climb"
        );
        let rocket = w2
            .interactables
            .iter()
            .find(|i| matches!(i.kind, InteractableKind::Rocket))
            .expect("rocket");
        assert!(
            rocket.rect.x < 200.0 && rocket.rect.y > 400.0,
            "the rocket waits on the ground at the start of the stage"
        );
        for bay in w2
            .interactables
            .iter()
            .filter(|i| matches!(i.kind, InteractableKind::DeployBay(_)))
        {
            assert!(
                bay.rect.y + bay.rect.h < pad.rect.y,
                "each bay sits above the sky pad"
            );
            assert!(bay.rect.x >= pad.rect.x && bay.rect.x + bay.rect.w <= pad.rect.x + pad.rect.w);
        }

        let mut player = Player::new(Vec2::new(pad.rect.x + 80.0, 410.0));
        player.grounded = true;
        player.has_rocket = true;
        player.rocket_flight = true;
        player.gas = 1.0;
        let mut input = InputState::new();
        input.on_key_down("Space");
        let mut audio = AudioSynth::new();
        audio.set_muted(true);
        let mut particles = Vec::new();
        for _ in 0..102 {
            step_player(&mut player, &w2, &mut input, &mut audio, &mut particles);
            input.end_frame();
        }
        assert!(
            player.pos.y + player.size.y < pad.rect.y,
            "holding Jump climbs through the pad, bottom {}",
            player.pos.y + player.size.y
        );
        input.on_key_up("Space");
        let mut landed = false;
        for _ in 0..120 {
            step_player(&mut player, &w2, &mut input, &mut audio, &mut particles);
            input.end_frame();
            if player.grounded && (player.pos.y + player.size.y - pad.rect.y).abs() < 2.0 {
                landed = true;
                break;
            }
        }
        assert!(landed, "releasing Jump drops Geeko onto the sky crate");

        player.rocket_flight = false;
        player.grounded = false;
        player.vel = Vec2::default();
        player.pos.x = pad.rect.x - 40.0;
        player.pos.y -= 30.0;
        let y_before = player.pos.y;
        for _ in 0..40 {
            step_player(&mut player, &w2, &mut input, &mut audio, &mut particles);
            input.end_frame();
        }
        assert!(
            player.pos.y > y_before + 40.0,
            "with the tank dry, Geeko falls, y {} -> {}",
            y_before,
            player.pos.y
        );
    }

    #[test]
    fn deploy_gate_stops_a_flyover() {
        use crate::audio::AudioSynth;
        use crate::input::InputState;
        use crate::physics::step_player;
        use crate::types::Player;

        let w2 = load_level_by_id("deployment-speedway").expect("w2 loads");
        let gate = w2
            .interactables
            .iter()
            .find(|i| matches!(i.kind, InteractableKind::ReplicaGate))
            .expect("gate");
        let mut player = Player::new(Vec2::new(gate.rect.x - 80.0, 70.0));
        player.has_rocket = true;
        player.rocket_flight = true;
        player.gas = 1.0;
        let mut input = InputState::new();
        input.on_key_down("KeyD");
        input.on_key_down("Space");
        let mut audio = AudioSynth::new();
        audio.set_muted(true);
        let mut particles = Vec::new();
        for _ in 0..180 {
            step_player(&mut player, &w2, &mut input, &mut audio, &mut particles);
            input.end_frame();
        }
        assert!(
            player.pos.x + player.size.x <= gate.rect.x + 1.0,
            "Geeko flew through the deploy gate to x {}",
            player.pos.x
        );
    }
}
