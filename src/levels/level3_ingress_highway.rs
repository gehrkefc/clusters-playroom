use crate::types::{
    Enemy, EnemyKind, Interactable, InteractableKind, LevelData, Rect, Tile, TileKind, Vec2,
};

pub fn build() -> LevelData {
    LevelData {
        id: "ingress-highway".to_string(),
        name: "Ingress 3000".to_string(),
        subtitle: "World 3 — Services, kube-proxy & Ingress Routing".to_string(),
        theme: "ingress-highway".to_string(),
        is_top_down: false,
        is_belt_scroller: false,
        width: 3250.0,
        height: 540.0,
        spawn: Vec2::new(60.0, 390.0),
        tiles: vec![
            Tile::labeled(0.0, 440.0, 420.0, 100.0, TileKind::Solid, "Ingress Overpass"),
            Tile::labeled(1140.0, 430.0, 560.0, 110.0, TileKind::Solid, "Service Plaza"),
            Tile {
                rect: Rect::new(1330.0, 355.0, 125.0, 12.0),
                kind: TileKind::OneWay,
                label: None,
            },
            Tile::solid(1550.0, 150.0, 90.0, 180.0),
            Tile::labeled(1760.0, 430.0, 720.0, 110.0, TileKind::Solid, "Route Sector"),
            Tile {
                rect: Rect::new(1790.0, 350.0, 120.0, 12.0),
                kind: TileKind::OneWay,
                label: None,
            },
            Tile {
                rect: Rect::new(1940.0, 275.0, 120.0, 12.0),
                kind: TileKind::OneWay,
                label: None,
            },
            Tile {
                rect: Rect::new(2095.0, 205.0, 130.0, 12.0),
                kind: TileKind::OneWay,
                label: Some("/admin Ledge".to_string()),
            },
            Tile::solid(2220.0, 150.0, 90.0, 180.0),
            Tile {
                rect: Rect::new(2480.0, 500.0, 490.0, 40.0),
                kind: TileKind::Hazard,
                label: None,
            },
            Tile::labeled(2970.0, 410.0, 280.0, 130.0, TileKind::Solid, "Gateway Core"),
        ],
        enemies: vec![
            {
                let mut e = Enemy::basic(
                    1,
                    EnemyKind::OomKilled,
                    Vec2::new(1860.0, 394.0),
                    Vec2::new(95.0, 0.0),
                    Vec2::new(36.0, 36.0),
                    1790.0,
                    2130.0,
                    394.0,
                    0.0,
                );
                e.pod_name = "api-router".to_string();
                e.supports_oom_tune = true;
                e.mem_mi = 384;
                e.target_mem_mi = 512;
                e.max_node_mem_mi = 1024;
                e
            },
            {
                let mut e = Enemy::basic(
                    2,
                    EnemyKind::CrashLoopBackOff,
                    Vec2::new(1465.0, 396.0),
                    Vec2::default(),
                    Vec2::new(32.0, 34.0),
                    0.0,
                    0.0,
                    396.0,
                    0.2,
                );
                e.pod_name = "ingress-auth".to_string();
                e.requires_env_config = true;
                e
            },
            // Rogue 404 spike patrolling the IP bridge gap until ClusterIP locks it
            {
                let mut e = Enemy::basic(
                    3,
                    EnemyKind::TrafficSpike,
                    Vec2::new(660.0, 305.0),
                    Vec2::new(115.0, 0.0),
                    Vec2::new(24.0, 24.0),
                    480.0,
                    1030.0,
                    305.0,
                    0.0,
                );
                e.pod_name = "404-storm".to_string();
                e.is_crashloop_shot = true;
                e
            },
        ],
        interactables: vec![
            Interactable {
                id: 301,
                rect: Rect::new(210.0, 0.0, 36.0, 540.0),
                kind: InteractableKind::CrashLoopBriefingTrigger {
                    modal_kind: "ingress_service".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 302,
                rect: Rect::new(1210.0, 0.0, 36.0, 540.0),
                kind: InteractableKind::CrashLoopBriefingTrigger {
                    modal_kind: "ingress_routing".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 303,
                rect: Rect::new(2305.0, 0.0, 36.0, 540.0),
                kind: InteractableKind::CrashLoopBriefingTrigger {
                    modal_kind: "ingress_fiber".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 1,
                rect: Rect::new(330.0, 394.0, 38.0, 46.0),
                kind: InteractableKind::ServiceTotem,
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 2,
                rect: Rect::new(490.0, 405.0, 110.0, 22.0),
                kind: InteractableKind::ShiftingPod {
                    ip: "10.244.1.4".to_string(),
                    base_pos: Vec2::new(490.0, 405.0),
                    alt_pos: Vec2::new(530.0, 345.0),
                    period: 3.0,
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 3,
                rect: Rect::new(700.0, 395.0, 110.0, 22.0),
                kind: InteractableKind::ShiftingPod {
                    ip: "10.244.1.9".to_string(),
                    base_pos: Vec2::new(700.0, 395.0),
                    alt_pos: Vec2::new(740.0, 330.0),
                    period: 3.0,
                },
                active: true,
                triggered: false,
                timer: 0.8,
            },
            Interactable {
                id: 4,
                rect: Rect::new(920.0, 405.0, 110.0, 22.0),
                kind: InteractableKind::ShiftingPod {
                    ip: "10.244.2.7".to_string(),
                    base_pos: Vec2::new(920.0, 405.0),
                    alt_pos: Vec2::new(960.0, 340.0),
                    period: 3.0,
                },
                active: true,
                triggered: false,
                timer: 1.6,
            },
            Interactable {
                id: 5,
                rect: Rect::new(1170.0, 386.0, 28.0, 44.0),
                kind: InteractableKind::Checkpoint,
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 6,
                rect: Rect::new(1235.0, 400.0, 30.0, 30.0),
                kind: InteractableKind::Npc {
                    name: "Container Mover".to_string(),
                    line: "Just trying to push this giant blue container whale up the ramp!".to_string(),
                    style: "whale".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 102,
                rect: Rect::new(1380.0, 388.0, 28.0, 28.0),
                kind: InteractableKind::EnvConfigChip {
                    min_x: 1290.0,
                    max_x: 1520.0,
                    speed: 195.0,
                    base_y: 365.0,
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 7,
                rect: Rect::new(1380.0, 320.0, 26.0, 26.0),
                kind: InteractableKind::RouteBadge("/api".to_string()),
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 8,
                rect: Rect::new(1580.0, 330.0, 28.0, 100.0),
                kind: InteractableKind::IngressGate {
                    route: "/api".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 9,
                rect: Rect::new(2145.0, 168.0, 28.0, 28.0),
                kind: InteractableKind::Artifact {
                    id: "helm-wheel".to_string(),
                    name: "The Helm Ship's Wheel".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 10,
                rect: Rect::new(1960.0, 392.0, 26.0, 26.0),
                kind: InteractableKind::RouteBadge("/web".to_string()),
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 11,
                rect: Rect::new(2250.0, 330.0, 28.0, 100.0),
                kind: InteractableKind::IngressGate {
                    route: "/web".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 12,
                rect: Rect::new(2395.0, 398.0, 42.0, 32.0),
                kind: InteractableKind::FiberRailStart { end_x: 2990.0 },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable { id: 201, rect: Rect::new(180.0, 400.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 202, rect: Rect::new(225.0, 400.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 203, rect: Rect::new(540.0, 305.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 204, rect: Rect::new(750.0, 295.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 205, rect: Rect::new(970.0, 305.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 206, rect: Rect::new(1375.0, 315.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 207, rect: Rect::new(1840.0, 305.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 208, rect: Rect::new(1985.0, 235.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 209, rect: Rect::new(2195.0, 165.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 210, rect: Rect::new(2550.0, 370.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 211, rect: Rect::new(2680.0, 370.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 212, rect: Rect::new(2810.0, 370.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 213, rect: Rect::new(2940.0, 370.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable {
                id: 13,
                rect: Rect::new(3110.0, 354.0, 44.0, 44.0),
                kind: InteractableKind::GoalCore {
                    title: "Networking & Ingress Restored!".to_string(),
                    takeaway: "Pods change IPs constantly. Services give them a stable address, and Ingress acts as the smart front door routing external traffic!".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
        ],
        intro_tooltip: Some(
            "Ingress 3000: Steer [A/D], Speed [W/S], pull beside Pods & PULSE [F/Space] to bind!"
                .to_string(),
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
