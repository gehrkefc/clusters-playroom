use crate::types::{Interactable, InteractableKind, LevelData, Rect, Tile, Vec2};

pub fn build() -> LevelData {
    LevelData {
        id: "control-plane-plaza".to_string(),
        name: "Control Plane Plaza".to_string(),
        subtitle: "Top-Down Hub — Walk to any District Portal & press [E]".to_string(),
        theme: "control-plane-plaza".to_string(),
        is_top_down: true,
        width: 1200.0,
        height: 760.0,
        spawn: Vec2::new(586.0, 444.0),
        tiles: vec![
            // Outer Server Chassis Guard Walls
            Tile::solid(0.0, 0.0, 1200.0, 26.0),
            Tile::solid(0.0, 734.0, 1200.0, 26.0),
            Tile::solid(0.0, 26.0, 26.0, 708.0),
            Tile::solid(1174.0, 26.0, 26.0, 708.0),
        ],
        enemies: vec![],
        interactables: vec![
            // Center Courtyard NPC & Museum Kiosk
            Interactable {
                id: 1,
                rect: Rect::new(485.0, 430.0, 32.0, 32.0),
                kind: InteractableKind::Npc {
                    name: "Cluster Architect".to_string(),
                    line: "Welcome inside the Cluster Server Motherboard! Walk across the PCB bus lanes to each Socket Bay (East: Worker Nodes, North: Control Plane, West: Ingress, South: etcd Storage) and press [E] at the portals to restore the architecture!".to_string(),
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
                    title: "W2: Deployment Speedway".to_string(),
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
                    title: "W3: Ingress Highway".to_string(),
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
        boss: None,
    }
}
