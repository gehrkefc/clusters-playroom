use crate::types::{
    Enemy, EnemyKind, Interactable, InteractableKind, LevelData, Rect, Tile, TileKind, Vec2,
};

pub fn build() -> LevelData {
    LevelData {
        id: "pod-springs".to_string(),
        name: "Pod Springs".to_string(),
        subtitle: "World 1 — Containers, Pods & Worker Nodes".to_string(),
        theme: "pod-springs".to_string(),
        is_top_down: false,
        is_belt_scroller: false,
        width: 3080.0,
        height: 540.0,
        spawn: Vec2::new(60.0, 410.0),
        tiles: vec![
            Tile::labeled(0.0, 460.0, 760.0, 80.0, TileKind::Solid, "Worker Node 01"),
            Tile::solid(260.0, 405.0, 90.0, 18.0),
            Tile::labeled(760.0, 440.0, 200.0, 100.0, TileKind::Solid, "Pod Deck"),
            Tile::solid(960.0, 480.0, 480.0, 60.0),
            Tile {
                rect: Rect::new(960.0, 440.0, 480.0, 40.0),
                kind: TileKind::ToxicGas,
                label: Some("Toxic Dependency Gas".to_string()),
            },
            Tile::solid(1150.0, 440.0, 90.0, 40.0),
            Tile::labeled(1440.0, 440.0, 260.0, 100.0, TileKind::Solid, "Node Island"),
            Tile::solid(1700.0, 480.0, 380.0, 60.0),
            Tile {
                rect: Rect::new(1700.0, 440.0, 380.0, 40.0),
                kind: TileKind::ToxicGas,
                label: None,
            },
            Tile {
                rect: Rect::new(1790.0, 360.0, 165.0, 12.0),
                kind: TileKind::OneWay,
                label: None,
            },
            Tile::labeled(2080.0, 440.0, 660.0, 100.0, TileKind::Solid, "Worker Node 02"),
            Tile::solid(2520.0, 188.0, 68.0, 162.0),
            Tile {
                rect: Rect::new(2665.0, 426.0, 44.0, 14.0),
                kind: TileKind::Spring,
                label: None,
            },
            Tile {
                rect: Rect::new(2650.0, 262.0, 160.0, 12.0),
                kind: TileKind::OneWay,
                label: Some("Node Gantry Loft".to_string()),
            },
            Tile {
                rect: Rect::new(2740.0, 465.0, 110.0, 75.0),
                kind: TileKind::Hazard,
                label: None,
            },
            Tile::labeled(2850.0, 420.0, 230.0, 120.0, TileKind::Solid, "Node Core"),
        ],
        enemies: vec![
            {
                let mut e = Enemy::basic(
                    1,
                    EnemyKind::OomKilled,
                    Vec2::new(560.0, 424.0),
                    Vec2::new(68.0, 0.0),
                    Vec2::new(38.0, 36.0),
                    500.0,
                    735.0,
                    424.0,
                    0.0,
                );
                e.pod_name = "api-worker".to_string();
                e.mem_mi = 384;
                e.target_mem_mi = 512;
                e.supports_oom_tune = true;
                e.supports_overalloc = false;
                e
            },
            {
                let mut e = Enemy::basic(
                    2,
                    EnemyKind::CrashLoopBackOff,
                    Vec2::new(1280.0, 444.0),
                    Vec2::default(),
                    Vec2::new(34.0, 36.0),
                    0.0,
                    0.0,
                    444.0,
                    0.0,
                );
                e.pod_name = "checkout-api".to_string();
                e
            },
            {
                let mut e = Enemy::basic(
                    3,
                    EnemyKind::CrashLoopBackOff,
                    Vec2::new(1900.0, 444.0),
                    Vec2::default(),
                    Vec2::new(34.0, 36.0),
                    0.0,
                    0.0,
                    444.0,
                    1.5,
                );
                e.pod_name = "auth-worker".to_string();
                e.requires_env_config = true;
                e
            },
            {
                let mut e = Enemy::basic(
                    4,
                    EnemyKind::OomKilled,
                    Vec2::new(2380.0, 404.0),
                    Vec2::new(62.0, 0.0),
                    Vec2::new(38.0, 36.0),
                    2290.0,
                    2510.0,
                    404.0,
                    0.0,
                );
                e.pod_name = "cache-heavy".to_string();
                e.mem_mi = 384;
                e.target_mem_mi = 512;
                e.max_node_mem_mi = 608;
                e.supports_oom_tune = true;
                e.supports_overalloc = true;
                e
            },
        ],
        interactables: vec![
            Interactable {
                id: 100,
                rect: Rect::new(385.0, 0.0, 48.0, 540.0),
                kind: InteractableKind::OomBriefingTrigger,
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 104,
                rect: Rect::new(760.0, 0.0, 80.0, 540.0),
                kind: InteractableKind::CrashLoopBriefingTrigger {
                    modal_kind: "crashloop".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 105,
                rect: Rect::new(1440.0, 0.0, 75.0, 540.0),
                kind: InteractableKind::CrashLoopBriefingTrigger {
                    modal_kind: "crashloop_env".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 101,
                rect: Rect::new(1170.0, 365.0, 32.0, 32.0),
                kind: InteractableKind::LatestImageOrb {
                    min_x: 1030.0,
                    max_x: 1380.0,
                    speed: 205.0,
                    base_y: 350.0,
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 102,
                rect: Rect::new(1735.0, 388.0, 28.0, 28.0),
                kind: InteractableKind::EnvConfigChip {
                    min_x: 1715.0,
                    max_x: 1995.0,
                    speed: 190.0,
                    base_y: 376.0,
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 1,
                rect: Rect::new(875.0, 392.0, 44.0, 48.0),
                kind: InteractableKind::PodStation,
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 2,
                rect: Rect::new(2715.0, 224.0, 28.0, 28.0),
                kind: InteractableKind::Artifact {
                    id: "kube-bot-proto".to_string(),
                    name: "The Kube-Bot Prototype".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 3,
                rect: Rect::new(1470.0, 396.0, 28.0, 44.0),
                kind: InteractableKind::Checkpoint,
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 4,
                rect: Rect::new(1555.0, 392.0, 44.0, 48.0),
                kind: InteractableKind::PodStation,
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 5,
                rect: Rect::new(1858.0, 324.0, 26.0, 28.0),
                kind: InteractableKind::ContainerBattery,
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 6,
                rect: Rect::new(2120.0, 410.0, 30.0, 30.0),
                kind: InteractableKind::Npc {
                    name: "YAML Engineer".to_string(),
                    line: "I missed ONE space on line 42 of my YAML... and the whole manifest exploded!".to_string(),
                    style: "yaml".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 7,
                rect: Rect::new(2540.0, 350.0, 28.0, 90.0),
                kind: InteractableKind::KubeletGate,
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 103,
                rect: Rect::new(2540.0, 152.0, 28.0, 28.0),
                kind: InteractableKind::HiddenBonus {
                    id: "golden-yaml-linter".to_string(),
                    name: "Golden YAML Linter".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            // Collectible Kube Coins across World 1
            Interactable { id: 201, rect: Rect::new(300.0, 368.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 202, rect: Rect::new(605.0, 345.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 203, rect: Rect::new(1185.0, 395.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 204, rect: Rect::new(1555.0, 398.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 205, rect: Rect::new(1820.0, 322.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 206, rect: Rect::new(2390.0, 350.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 207, rect: Rect::new(2675.0, 315.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 208, rect: Rect::new(2765.0, 224.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable {
                id: 8,
                rect: Rect::new(2940.0, 364.0, 44.0, 44.0),
                kind: InteractableKind::GoalCore {
                    title: "Act I Complete: Worker Nodes & Pods Restored!".to_string(),
                    takeaway: "Pods wrap your containers safely on a Worker Node. Next in Chapter 2 (Subway of Replicas): Friday traffic hits these healthy Pods—use ReplicaSets & Rolling Updates to survive!".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
        ],
        intro_tooltip: Some(
            "World 1: Pod Springs — Put on the Gecko Suit (6s TTL) to cross Toxic Fog!".to_string(),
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
