use crate::types::{Interactable, InteractableKind, LevelData, Rect, Tile, Vec2};

pub fn build() -> LevelData {
    LevelData {
        id: "control-plane-plaza".to_string(),
        name: "Control Plane Plaza".to_string(),
        subtitle: "Top-Down Hub — Walk to any District Portal & press [E]".to_string(),
        theme: "control-plane-plaza".to_string(),
        is_top_down: true,
        is_belt_scroller: false,
        width: 1200.0,
        height: 760.0,
        spawn: Vec2::new(586.0, 444.0),
        tiles: vec![
            // Astro-Bot Walkway ("Calçadas") Collision Boundaries (1200x760)
            // Outer limits
            Tile::solid(0.0, 0.0, 1200.0, 90.0),
            Tile::solid(0.0, 670.0, 1200.0, 90.0),
            Tile::solid(0.0, 90.0, 180.0, 580.0),
            Tile::solid(1020.0, 90.0, 180.0, 580.0),
            // North-West void corners (around Plaza 420..780 x 270..490 and N/W walkways)
            Tile::solid(180.0, 90.0, 350.0, 180.0),
            Tile::solid(180.0, 270.0, 240.0, 50.0),
            // North-East void corners
            Tile::solid(670.0, 90.0, 350.0, 180.0),
            Tile::solid(780.0, 270.0, 240.0, 50.0),
            // South-West void corners
            Tile::solid(180.0, 440.0, 240.0, 50.0),
            Tile::solid(180.0, 490.0, 350.0, 180.0),
            // South-East void corners
            Tile::solid(780.0, 440.0, 240.0, 50.0),
            Tile::solid(670.0, 490.0, 350.0, 180.0),
        ],
        enemies: vec![],
        interactables: vec![
            // Center Courtyard NPC & Museum Kiosk
            Interactable {
                id: 1,
                rect: Rect::new(485.0, 430.0, 32.0, 32.0),
                kind: InteractableKind::Npc {
                    name: "Cluster Architect".to_string(),
                    line: "Welcome to Control Plane Plaza! After the intern's kubectl delete, walk the raised walkways to each Portal [E]: 1) East: Pod Springs, 2) North: Subway of Replicas, 3) West: Ingress 3000, 4) South: Persistent Caverns, then Center: Rancher Frontier!".to_string(),
                    style: "yaml".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 2,
                rect: Rect::new(685.0, 416.0, 48.0, 56.0),
                kind: InteractableKind::MuseumTerminal,
                active: true,
                triggered: false,
                timer: 0.0,
            },
            Interactable {
                id: 8,
                rect: Rect::new(442.0, 288.0, 52.0, 56.0),
                kind: InteractableKind::ShopTerminal,
                active: true,
                triggered: false,
                timer: 0.0,
            },
            // East Socket Bay: World 1 (Worker Nodes & Pods)
            Interactable {
                id: 3,
                rect: Rect::new(905.0, 336.0, 74.0, 86.0),
                kind: InteractableKind::LevelPortal {
                    level_id: "pod-springs".to_string(),
                    title: "W1: Pod Springs".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            // North Socket Bay: World 2 (Control Plane & ReplicaSets)
            Interactable {
                id: 4,
                rect: Rect::new(563.0, 118.0, 74.0, 86.0),
                kind: InteractableKind::LevelPortal {
                    level_id: "deployment-speedway".to_string(),
                    title: "W2: Subway of Replicas".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            // West Socket Bay: World 3 (Ingress & Services)
            Interactable {
                id: 5,
                rect: Rect::new(205.0, 336.0, 74.0, 86.0),
                kind: InteractableKind::LevelPortal {
                    level_id: "ingress-highway".to_string(),
                    title: "W3: Ingress 3000".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            // South Socket Bay: World 4 (PersistentVolumes & etcd)
            Interactable {
                id: 6,
                rect: Rect::new(563.0, 562.0, 74.0, 86.0),
                kind: InteractableKind::LevelPortal {
                    level_id: "persistent-caverns".to_string(),
                    title: "W4: Persistent Caverns".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
            // Center Rancher CPU Socket: Finale (Rancher Frontier)
            Interactable {
                id: 7,
                rect: Rect::new(562.0, 318.0, 76.0, 88.0),
                kind: InteractableKind::LevelPortal {
                    level_id: "rancher-frontier".to_string(),
                    title: "FINALE: Rancher Frontier".to_string(),
                },
                active: true,
                triggered: false,
                timer: 0.0,
            },
        ],
        intro_tooltip: Some(
            "Control Plane Plaza (Top-Down) — Walk with WASD/Arrows & press [E] at any Portal!"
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
