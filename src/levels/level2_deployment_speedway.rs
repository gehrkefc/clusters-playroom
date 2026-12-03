use crate::types::{
    Enemy, EnemyKind, Interactable, InteractableKind, LevelData, Rect, Tile, TileKind, Vec2,
};

pub fn build() -> LevelData {
    LevelData {
        id: "deployment-speedway".to_string(),
        name: "Deployment Speedway".to_string(),
        subtitle: "World 2 — ReplicaSets, Self-Healing & Rolling Updates".to_string(),
        theme: "deployment-speedway".to_string(),
        is_top_down: false,
        width: 3160.0,
        height: 540.0,
        spawn: Vec2::new(60.0, 410.0),
        tiles: vec![
            Tile::labeled(0.0, 460.0, 460.0, 80.0, TileKind::Solid, "Speedway Entry"),
            Tile::labeled(550.0, 420.0, 330.0, 120.0, TileKind::Solid, "Status Deck"),
            Tile::labeled(950.0, 440.0, 610.0, 100.0, TileKind::Solid, "ReplicaSet Lane"),
            Tile {
                rect: Rect::new(1560.0, 485.0, 85.0, 55.0),
                kind: TileKind::Hazard,
                label: None,
            },
            Tile::labeled(1645.0, 440.0, 675.0, 100.0, TileKind::Solid, "Desired State Arena"),
            // One tile of floating ground under the dock base. OneWay so a climb still passes up through it.
            Tile {
                rect: Rect::new(1414.0, 216.0, 726.0, 36.0),
                kind: TileKind::OneWay,
                label: None,
            },
            Tile::labeled(2390.0, 440.0, 140.0, 32.0, TileKind::V1Platform, "Deploy Pod A"),
            Tile::labeled(2565.0, 415.0, 140.0, 32.0, TileKind::V1Platform, "Deploy Pod B"),
            Tile::labeled(2740.0, 390.0, 140.0, 32.0, TileKind::V1Platform, "Deploy Pod C"),
            Tile::labeled(2915.0, 370.0, 245.0, 170.0, TileKind::V1Platform, "Control Plane"),
        ],
        enemies: vec![
            {
                let mut e = Enemy::basic(
                    1,
                    EnemyKind::OomKilled,
                    Vec2::new(680.0, 384.0),
                    Vec2::new(75.0, 0.0),
                    Vec2::new(34.0, 36.0),
                    640.0,
                    860.0,
                    384.0,
                    0.0,
                );
                e.pod_name = "metrics-worker".to_string();
                e.mem_mi = 384;
                e.target_mem_mi = 512;
                e.supports_oom_tune = true;
                e
            },
            {
                let mut e = Enemy::basic(
                    2,
                    EnemyKind::CrashLoopBackOff,
                    Vec2::new(1310.0, 406.0),
                    Vec2::default(),
                    Vec2::new(32.0, 34.0),
                    0.0,
                    0.0,
                    406.0,
                    0.4,
                );
                e.pod_name = "speedway-api".to_string();
                e
            },
            {
                let mut e = Enemy::basic(
                    3,
                    EnemyKind::OomKilled,
                    Vec2::new(1430.0, 404.0),
                    Vec2::new(70.0, 0.0),
                    Vec2::new(34.0, 36.0),
                    1380.0,
                    1545.0,
                    404.0,
                    0.0,
                );
                e.pod_name = "checkout-worker".to_string();
                e.mem_mi = 384;
                e.target_mem_mi = 512;
                e.supports_oom_tune = true;
                e
            },
        ],
        interactables: vec![
            Interactable {
                id: 1,
                rect: Rect::new(575.0, 390.0, 30.0, 30.0),
                kind: InteractableKind::Npc {
                    name: "Coffee Pod Bot".to_string(),
                    line: "Everything's on fire, yet Pod status: Running. Sipping coffee calmly.".to_string(),
                    style: "coffee".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 2,
                rect: Rect::new(975.0, 396.0, 28.0, 44.0),
                kind: InteractableKind::Checkpoint,
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 11,
                rect: Rect::new(120.0, 424.0, 20.0, 36.0),
                kind: InteractableKind::Rocket,
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 5,
                rect: Rect::new(1701.0, 96.0, 50.0, 56.0),
                kind: InteractableKind::DeployBay(0),
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 6,
                rect: Rect::new(1781.0, 96.0, 50.0, 56.0),
                kind: InteractableKind::DeployBay(1),
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 7,
                rect: Rect::new(1861.0, 96.0, 50.0, 56.0),
                kind: InteractableKind::DeployBay(2),
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 101,
                rect: Rect::new(1240.0, 348.0, 30.0, 30.0),
                kind: InteractableKind::LatestImageOrb {
                    min_x: 1160.0,
                    max_x: 1390.0,
                    speed: 215.0,
                    base_y: 340.0,
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 4,
                rect: Rect::new(2052.0, 188.0, 28.0, 28.0),
                kind: InteractableKind::Artifact {
                    id: "borg-cube".to_string(),
                    name: "The Borg Cube".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 12,
                rect: Rect::new(1488.0, 184.0, 18.0, 32.0),
                kind: InteractableKind::DeployKey,
                active: false,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 8,
                // From above a full rocket climb down to the arena floor, so the sky path cannot skip the gate.
                rect: Rect::new(2148.0, -640.0, 52.0, 1080.0),
                kind: InteractableKind::ReplicaGate,
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 9,
                rect: Rect::new(2260.0, 404.0, 36.0, 36.0),
                kind: InteractableKind::RollingUpdateTrigger,
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable { id: 201, rect: Rect::new(190.0, 415.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 202, rect: Rect::new(230.0, 415.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 203, rect: Rect::new(270.0, 415.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 204, rect: Rect::new(385.0, 415.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 205, rect: Rect::new(500.0, 360.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 206, rect: Rect::new(1140.0, 395.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 207, rect: Rect::new(1190.0, 395.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 208, rect: Rect::new(1440.0, 194.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 209, rect: Rect::new(1536.0, 194.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 210, rect: Rect::new(2100.0, 194.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 211, rect: Rect::new(2445.0, 400.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 212, rect: Rect::new(2620.0, 375.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 213, rect: Rect::new(2795.0, 350.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 214, rect: Rect::new(2950.0, 330.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable {
                id: 10,
                rect: Rect::new(3040.0, 314.0, 44.0, 44.0),
                kind: InteractableKind::GoalCore {
                    title: "Control Plane Restored!".to_string(),
                    takeaway: "Deployments and ReplicaSets constantly watch your Pods. If one dies, the Control Plane automatically replaces it to match your desired state!".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
        ],
        intro_tooltip: Some(
            "World 2: Grab the Rocket at the start. Hold Jump to fly — when GAS runs out you fall, then the bar refills!"
                .to_string(),
        ),
        service_bridge_active: false,
        rolling_wave_x: None,
        rolling_done: false,
        pv_keys_stored: [false, false],
        boss: None,
    }
}
