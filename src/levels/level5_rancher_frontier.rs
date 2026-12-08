use crate::types::{
    BossState, Interactable, InteractableKind, LevelData, Rect, Tile, TileKind, Vec2,
};

pub fn build() -> LevelData {
    let mut boss = BossState::default();
    boss.active = true;

    LevelData {
        id: "rancher-frontier".to_string(),
        name: "Rancher Frontier".to_string(),
        subtitle: "Finale — Multi-Cluster Boss Encounter".to_string(),
        theme: "rancher-frontier".to_string(),
        is_top_down: false,
        is_belt_scroller: false,
        width: 960.0,
        height: 540.0,
        spawn: Vec2::new(465.0, 350.0),
        tiles: vec![
            Tile::labeled(20.0, 410.0, 200.0, 32.0, TileKind::Solid, "On-Prem"),
            Tile {
                rect: Rect::new(265.0, 396.0, 70.0, 12.0),
                kind: TileKind::OneWay,
                label: None,
            },
            Tile::labeled(380.0, 410.0, 200.0, 32.0, TileKind::Solid, "Cloud AWS"),
            Tile {
                rect: Rect::new(625.0, 396.0, 70.0, 12.0),
                kind: TileKind::OneWay,
                label: None,
            },
            Tile::labeled(740.0, 410.0, 200.0, 32.0, TileKind::Solid, "Edge"),
        ],
        enemies: vec![],
        interactables: vec![
            Interactable {
                id: 501,
                rect: Rect::new(455.0, 340.0, 40.0, 70.0),
                kind: InteractableKind::CrashLoopBriefingTrigger {
                    modal_kind: "rancher_hpa".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 1,
                rect: Rect::new(95.0, 386.0, 50.0, 24.0),
                kind: InteractableKind::AutoScaleButton { cluster_idx: 0 },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 2,
                rect: Rect::new(455.0, 386.0, 50.0, 24.0),
                kind: InteractableKind::AutoScaleButton { cluster_idx: 1 },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 3,
                rect: Rect::new(815.0, 386.0, 50.0, 24.0),
                kind: InteractableKind::AutoScaleButton { cluster_idx: 2 },
                active: true,
                triggered: false,
                timer: 0.0,
            },
        ],
        intro_tooltip: Some(
            "Rancher Frontier! Jump to the red-targeted cluster & stomp/press [E] on Auto-Scale!"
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
