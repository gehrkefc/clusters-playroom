use crate::types::{
    BossState, CrateReward, Enemy, EnemyKind, Interactable, InteractableKind, LevelData, Rect,
    Tile, TileKind, Vec2,
};

pub fn build() -> LevelData {
    let mut boss = BossState::default();
    boss.active = true;
    boss.is_subway_boss = true;
    boss.shielded_v1 = true;
    boss.hp = 26;
    boss.max_hp = 26;
    boss.pos = Vec2::new(4450.0, 385.0);
    boss.min_x = 4120.0;
    boss.max_x = 4700.0;
    boss.vel_x = 225.0;
    boss.attack_timer = 0.90;

    LevelData {
        id: "deployment-speedway".to_string(),
        name: "Subway of Replicas".to_string(),
        subtitle: "World 2 — Deployments, Self-Healing & Rolling Updates".to_string(),
        theme: "deployment-speedway".to_string(),
        is_top_down: false,
        is_belt_scroller: true,
        width: 5150.0,
        height: 540.0,
        spawn: Vec2::new(70.0, 385.0),
        tiles: vec![
            // Bulkhead arches separating the coupled subway train cars (above aisle y=0..278)
            Tile::solid(1222.0, 0.0, 36.0, 278.0),
            Tile::solid(2460.0, 0.0, 36.0, 278.0),
            Tile::solid(3652.0, 0.0, 36.0, 278.0),
            Tile::solid(4806.0, 0.0, 36.0, 278.0),
            // Subtle floor car markers (V1Platform turns V2Platform during Rolling Update!)
            Tile::labeled(4100.0, 520.0, 660.0, 20.0, TileKind::V1Platform, "Boss Car"),
        ],
        enemies: vec![
            // Car 1: OOMKilled Traffic Gang (384 -> 512Mi, weaves up/down like Final Fight!)
            {
                let mut e = Enemy::basic(
                    1,
                    EnemyKind::OomKilled,
                    Vec2::new(560.0, 380.0),
                    Vec2::new(115.0, 55.0),
                    Vec2::new(36.0, 36.0),
                    420.0,
                    730.0,
                    380.0,
                    0.0,
                );
                e.pod_name = "gang-brute".to_string();
                e.supports_oom_tune = true;
                e.mem_mi = 384;
                e.target_mem_mi = 512;
                e.max_node_mem_mi = 1024;
                e.ambush_group = Some(1);
                e
            },
            {
                let mut e = Enemy::basic(
                    2,
                    EnemyKind::OomKilled,
                    Vec2::new(1080.0, 330.0),
                    Vec2::new(-125.0, 65.0),
                    Vec2::new(36.0, 36.0),
                    830.0,
                    1205.0,
                    330.0,
                    0.5,
                );
                e.pod_name = "surge-guard".to_string();
                e.supports_oom_tune = true;
                e.mem_mi = 384;
                e.target_mem_mi = 512;
                e.max_node_mem_mi = 1024;
                e.ambush_group = Some(1);
                e
            },
            {
                let mut e = Enemy::basic(
                    3,
                    EnemyKind::CrashLoopBackOff,
                    Vec2::new(970.0, 395.0),
                    Vec2::new(75.0, 95.0),
                    Vec2::new(34.0, 36.0),
                    840.0,
                    1190.0,
                    395.0,
                    0.3,
                );
                e.pod_name = "loop-hopper".to_string();
                e.combat_hp = 3;
                e.combat_max_hp = 3;
                e.ambush_group = Some(1);
                e
            },
            {
                let mut e = Enemy::basic(
                    4,
                    EnemyKind::OomKilled,
                    Vec2::new(1150.0, 445.0),
                    Vec2::new(-135.0, -70.0),
                    Vec2::new(36.0, 36.0),
                    830.0,
                    1205.0,
                    445.0,
                    1.2,
                );
                e.pod_name = "spike-gunner".to_string();
                e.supports_oom_tune = true;
                e.mem_mi = 384;
                e.target_mem_mi = 512;
                e.max_node_mem_mi = 1024;
                e.ambush_group = Some(1);
                e
            },
            // Car 2A (ReplicaSet Squad Gauntlet): Multi-lane CrashLoop brawlers & heavy OOMs
            {
                let mut e = Enemy::basic(
                    6,
                    EnemyKind::CrashLoopBackOff,
                    Vec2::new(1690.0, 330.0),
                    Vec2::new(125.0, 125.0),
                    Vec2::new(34.0, 36.0),
                    1540.0,
                    2060.0,
                    330.0,
                    0.4,
                );
                e.pod_name = "aisle-hopper".to_string();
                e.combat_hp = 5;
                e.combat_max_hp = 5;
                e
            },
            {
                let mut e = Enemy::basic(
                    7,
                    EnemyKind::CrashLoopBackOff,
                    Vec2::new(2080.0, 435.0),
                    Vec2::new(-130.0, -115.0),
                    Vec2::new(34.0, 36.0),
                    1720.0,
                    2360.0,
                    435.0,
                    1.1,
                );
                e.pod_name = "lane-brawler".to_string();
                e.combat_hp = 6;
                e.combat_max_hp = 6;
                e
            },
            {
                let mut e = Enemy::basic(
                    5,
                    EnemyKind::OomKilled,
                    Vec2::new(1930.0, 375.0),
                    Vec2::new(135.0, 85.0),
                    Vec2::new(36.0, 36.0),
                    1680.0,
                    2280.0,
                    375.0,
                    0.4,
                );
                e.pod_name = "surge-enforcer".to_string();
                e.supports_oom_tune = true;
                e.mem_mi = 256;
                e.target_mem_mi = 512;
                e.max_node_mem_mi = 1024;
                e
            },
            {
                let mut e = Enemy::basic(
                    8,
                    EnemyKind::OomKilled,
                    Vec2::new(2310.0, 420.0),
                    Vec2::new(-140.0, 95.0),
                    Vec2::new(36.0, 36.0),
                    1960.0,
                    2440.0,
                    420.0,
                    1.6,
                );
                e.pod_name = "oom-heavy".to_string();
                e.supports_oom_tune = true;
                e.mem_mi = 320;
                e.target_mem_mi = 512;
                e.max_node_mem_mi = 1024;
                e
            },
            // Car 2B Ambush Arena (Group 2 — requires 3-Pod ReplicaSet teamwork!)
            {
                let mut e = Enemy::basic(
                    9,
                    EnemyKind::CrashLoopBackOff,
                    Vec2::new(2860.0, 325.0),
                    Vec2::new(135.0, 120.0),
                    Vec2::new(34.0, 36.0),
                    2640.0,
                    3220.0,
                    325.0,
                    0.2,
                );
                e.pod_name = "gang-captain".to_string();
                e.combat_hp = 7;
                e.combat_max_hp = 7;
                e.ambush_group = Some(2);
                e
            },
            {
                let mut e = Enemy::basic(
                    10,
                    EnemyKind::CrashLoopBackOff,
                    Vec2::new(3140.0, 445.0),
                    Vec2::new(-140.0, -125.0),
                    Vec2::new(34.0, 36.0),
                    2660.0,
                    3240.0,
                    445.0,
                    0.9,
                );
                e.pod_name = "spike-hopper".to_string();
                e.combat_hp = 6;
                e.combat_max_hp = 6;
                e.ambush_group = Some(2);
                e
            },
            {
                let mut e = Enemy::basic(
                    11,
                    EnemyKind::CrashLoopBackOff,
                    Vec2::new(2990.0, 385.0),
                    Vec2::new(115.0, -105.0),
                    Vec2::new(34.0, 36.0),
                    2650.0,
                    3230.0,
                    385.0,
                    1.4,
                );
                e.pod_name = "gang-runner".to_string();
                e.combat_hp = 5;
                e.combat_max_hp = 5;
                e.ambush_group = Some(2);
                e
            },
            {
                let mut e = Enemy::basic(
                    12,
                    EnemyKind::OomKilled,
                    Vec2::new(3060.0, 350.0),
                    Vec2::new(-145.0, 85.0),
                    Vec2::new(36.0, 36.0),
                    2680.0,
                    3240.0,
                    350.0,
                    0.5,
                );
                e.pod_name = "tunnel-enforcer".to_string();
                e.supports_oom_tune = true;
                e.mem_mi = 256;
                e.target_mem_mi = 512;
                e.max_node_mem_mi = 1024;
                e.ambush_group = Some(2);
                e
            },
            {
                let mut e = Enemy::basic(
                    13,
                    EnemyKind::OomKilled,
                    Vec2::new(3190.0, 430.0),
                    Vec2::new(-155.0, -90.0),
                    Vec2::new(36.0, 36.0),
                    2680.0,
                    3240.0,
                    430.0,
                    1.8,
                );
                e.pod_name = "overload-brute".to_string();
                e.supports_oom_tune = true;
                e.mem_mi = 256;
                e.target_mem_mi = 512;
                e.max_node_mem_mi = 1024;
                e.ambush_group = Some(2);
                e
            },
        ],
        interactables: vec![
            // Pre-Enemy / Pre-Concept Modals (Strictly sequential!)
            Interactable {
                id: 101,
                rect: Rect::new(55.0, 278.0, 56.0, 250.0),
                kind: InteractableKind::CrashLoopBriefingTrigger {
                    modal_kind: "subway_oom".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 102,
                rect: Rect::new(1330.0, 278.0, 36.0, 250.0),
                kind: InteractableKind::CrashLoopBriefingTrigger {
                    modal_kind: "subway_replicaset".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 104,
                rect: Rect::new(3290.0, 278.0, 36.0, 250.0),
                kind: InteractableKind::CrashLoopBriefingTrigger {
                    modal_kind: "subway_plates".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 103,
                rect: Rect::new(3672.0, 278.0, 48.0, 250.0),
                kind: InteractableKind::CrashLoopBriefingTrigger {
                    modal_kind: "subway_rolling".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            // Smashable Subway Crates (Coins & Health Food)
            Interactable {
                id: 1,
                rect: Rect::new(240.0, 340.0, 38.0, 42.0),
                kind: InteractableKind::SmashCrate {
                    reward: CrateReward::Coins(4),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 2,
                rect: Rect::new(385.0, 425.0, 38.0, 42.0),
                kind: InteractableKind::SmashCrate {
                    reward: CrateReward::HealthFood,
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 3,
                rect: Rect::new(1010.0, 315.0, 38.0, 42.0),
                kind: InteractableKind::SmashCrate {
                    reward: CrateReward::HealthFood,
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 4,
                rect: Rect::new(1615.0, 435.0, 38.0, 42.0),
                kind: InteractableKind::SmashCrate {
                    reward: CrateReward::HealthFood,
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 22,
                rect: Rect::new(2535.0, 435.0, 38.0, 42.0),
                kind: InteractableKind::SmashCrate {
                    reward: CrateReward::HealthFood,
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 23,
                rect: Rect::new(3185.0, 310.0, 38.0, 42.0),
                kind: InteractableKind::SmashCrate {
                    reward: CrateReward::Coins(5),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 5,
                rect: Rect::new(3810.0, 430.0, 38.0, 42.0),
                kind: InteractableKind::SmashCrate {
                    reward: CrateReward::HealthFood,
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            // Educational K8s NPCs across the 3 train cars
            Interactable {
                id: 105,
                rect: Rect::new(455.0, 298.0, 30.0, 30.0),
                kind: InteractableKind::Npc {
                    name: "YAML Engineer".to_string(),
                    line: "OOMKilled (Exit 137) happens when a Pod exceeds resources.limits.memory! Blast +32Mi [F] to raise limits to 512Mi!".to_string(),
                    style: "yaml".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 6,
                rect: Rect::new(805.0, 305.0, 30.0, 30.0),
                kind: InteractableKind::Npc {
                    name: "Coffee Pod Bot".to_string(),
                    line: "In Kubernetes, Deployments treat Pods as replaceable crew—not pets. Clear the Car 1 ambush by stabilizing OOM Pods to 512Mi and clearing the CrashLoop hopper!".to_string(),
                    style: "coffee".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 106,
                rect: Rect::new(1365.0, 305.0, 30.0, 30.0),
                kind: InteractableKind::Npc {
                    name: "Deployment Architect".to_string(),
                    line: "A Deployment manages a ReplicaSet, and the ReplicaSet keeps desired=3 Pods Running! Step on the ReplicaSet Pad below!".to_string(),
                    style: "architect".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 107,
                rect: Rect::new(3785.0, 305.0, 30.0, 30.0),
                kind: InteractableKind::Npc {
                    name: "Rollout Engineer".to_string(),
                    line: "RollingUpdate (maxSurge: 1, maxUnavailable: 0) upgrades app:v1 -> app:v2 with ZERO downtime! Grab app:v2 above & plug it in!".to_string(),
                    style: "yaml".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            // Car 1 Ambush Lock & Bulkhead Gate
            Interactable {
                id: 7,
                rect: Rect::new(850.0, 278.0, 40.0, 250.0),
                kind: InteractableKind::AmbushTrigger {
                    group: 1,
                    min_x: 790.0,
                    max_x: 1226.0,
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 8,
                rect: Rect::new(1226.0, 278.0, 28.0, 248.0),
                kind: InteractableKind::AmbushGate { group: 1 },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            // Car 2 Checkpoint & Deployment Console
            Interactable {
                id: 9,
                rect: Rect::new(1290.0, 370.0, 28.0, 44.0),
                kind: InteractableKind::Checkpoint,
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 10,
                rect: Rect::new(1405.0, 378.0, 74.0, 24.0),
                kind: InteractableKind::ReplicaSetPad,
                active: true,
                triggered: false,
                timer: 0.0,
            },
            // Borg Cube on upper bench lane in Car 2A
            Interactable {
                id: 11,
                rect: Rect::new(2050.0, 302.0, 28.0, 28.0),
                kind: InteractableKind::Artifact {
                    id: "borg-cube".to_string(),
                    name: "The Borg Cube".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            // Mid-Car 2 Checkpoint & Car 2B Ambush Arena (Group 2)
            Interactable {
                id: 24,
                rect: Rect::new(2505.0, 370.0, 28.0, 44.0),
                kind: InteractableKind::Checkpoint,
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 25,
                rect: Rect::new(2660.0, 278.0, 40.0, 250.0),
                kind: InteractableKind::AmbushTrigger {
                    group: 2,
                    min_x: 2600.0,
                    max_x: 3258.0,
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 26,
                rect: Rect::new(3258.0, 278.0, 26.0, 248.0),
                kind: InteractableKind::AmbushGate { group: 2 },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            // 3-Lane Pressure Plates across the train aisle!
            Interactable {
                id: 12,
                rect: Rect::new(3370.0, 315.0, 48.0, 24.0),
                kind: InteractableKind::PressurePlate(0),
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 13,
                rect: Rect::new(3450.0, 385.0, 48.0, 24.0),
                kind: InteractableKind::PressurePlate(1),
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 14,
                rect: Rect::new(3530.0, 452.0, 48.0, 24.0),
                kind: InteractableKind::PressurePlate(2),
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 15,
                rect: Rect::new(3656.0, 278.0, 28.0, 248.0),
                kind: InteractableKind::ReplicaGate,
                active: true,
                triggered: false,
                timer: 0.0,
            },
            // Car 3 Logical Sequence: Checkpoint -> v2 Cartridge -> Engine Template -> Boss Modal -> Boss Arena
            Interactable {
                id: 16,
                rect: Rect::new(3735.0, 370.0, 28.0, 44.0),
                kind: InteractableKind::Checkpoint,
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 18,
                rect: Rect::new(3880.0, 305.0, 32.0, 32.0),
                kind: InteractableKind::V2Cartridge,
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 17,
                rect: Rect::new(4015.0, 372.0, 44.0, 44.0),
                kind: InteractableKind::EngineTemplateSlot,
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 19,
                rect: Rect::new(4715.0, 315.0, 34.0, 44.0),
                kind: InteractableKind::BridgeAxeSwitch,
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 21,
                rect: Rect::new(4810.0, 278.0, 28.0, 248.0),
                kind: InteractableKind::CoreGate,
                active: true,
                triggered: false,
                timer: 0.0,
            },
            // Collectible Kube Coins
            Interactable { id: 201, rect: Rect::new(320.0, 315.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 202, rect: Rect::new(365.0, 315.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 203, rect: Rect::new(1520.0, 315.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 204, rect: Rect::new(1570.0, 315.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 205, rect: Rect::new(2250.0, 340.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 206, rect: Rect::new(3940.0, 445.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 207, rect: Rect::new(4885.0, 385.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            Interactable { id: 208, rect: Rect::new(4935.0, 385.0, 22.0, 22.0), kind: InteractableKind::KubeCoin, active: true, triggered: false, timer: 0.0 },
            // Control Plane Driver Cab Goal Core
            Interactable {
                id: 20,
                rect: Rect::new(5015.0, 368.0, 44.0, 44.0),
                kind: InteractableKind::GoalCore {
                    title: "Act II Complete: Control Plane & 3 v2 Replicas Online!".to_string(),
                    takeaway: "Your ReplicaSet keeps 3 app:v2 Pods self-healed! Next in Chapter 3 (Ingress 3000): drive the Cabriolet to bind their changing Pod IPs into ClusterIP, wire /api & /web, and heal the 502 Edge Proxy!".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
        ],
        intro_tooltip: Some(
            "Subway of Replicas: Move 4-ways [WASD/Arrows], Jump [Space], & Blast +32Mi [F]!"
                .to_string(),
        ),
        service_bridge_active: false,
        rolling_wave_x: None,
        rolling_done: false,
        pv_keys_stored: [false, false],
        ambush_bounds: None,
        go_banner_timer: 0.0,
        boss: Some(boss),
    }
}
