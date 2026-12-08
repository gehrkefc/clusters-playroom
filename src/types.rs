use serde::Serialize;

pub const CANVAS_W: f64 = 960.0;
pub const CANVAS_H: f64 = 540.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Vec2 {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub const fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self { x, y, w, h }
    }

    pub fn intersects(&self, other: &Rect) -> bool {
        self.x < other.x + other.w
            && self.x + self.w > other.x
            && self.y < other.y + other.h
            && self.y + self.h > other.y
    }

    pub fn center(&self) -> Vec2 {
        Vec2::new(self.x + self.w * 0.5, self.y + self.h * 0.5)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TileKind {
    Solid,
    OneWay,
    Spring,
    #[allow(dead_code)]
    Conveyor(f64),
    #[allow(dead_code)]
    SpeedPad(f64),
    V1Platform,
    V2Platform,
    ToxicGas,
    Hazard,
}

#[derive(Clone, Debug)]
pub struct Tile {
    pub rect: Rect,
    pub kind: TileKind,
    pub label: Option<String>,
}

impl Tile {
    pub fn solid(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self {
            rect: Rect::new(x, y, w, h),
            kind: TileKind::Solid,
            label: None,
        }
    }

    pub fn labeled(x: f64, y: f64, w: f64, h: f64, kind: TileKind, label: &str) -> Self {
        Self {
            rect: Rect::new(x, y, w, h),
            kind,
            label: Some(label.to_string()),
        }
    }

    pub fn is_solid_collision(&self) -> bool {
        matches!(
            self.kind,
            TileKind::Solid
                | TileKind::Spring
                | TileKind::Conveyor(_)
                | TileKind::SpeedPad(_)
                | TileKind::V1Platform
                | TileKind::V2Platform
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EnemyKind {
    OomKilled,
    CrashLoopBackOff,
    TrafficSpike,
}

#[derive(Clone, Debug)]
pub struct Enemy {
    #[allow(dead_code)]
    pub id: usize,
    pub kind: EnemyKind,
    pub pos: Vec2,
    pub vel: Vec2,
    pub size: Vec2,
    pub patrol_min_x: f64,
    pub patrol_max_x: f64,
    pub base_y: f64,
    pub phase: f64,
    pub active: bool,
    pub target_cluster: Option<u8>,
    pub pod_name: String,
    pub mem_mi: u16,
    pub target_mem_mi: u16,
    pub max_node_mem_mi: u16,
    pub supports_oom_tune: bool,
    pub supports_overalloc: bool,
    pub requires_env_config: bool,
    pub is_crashloop_shot: bool,
    pub applying_timer: f64,
    pub is_running: bool,
    pub flew_away: bool,
    pub is_pending: bool,
    pub pending_timer: f64,
    pub grace_timer: f64,
    pub aggro: bool,
    pub lunge_timer: f64,
    pub shoot_timer: f64,
    /// Arcade gang enemy HP (0 = uses standard K8s puzzle resolution).
    pub combat_hp: u8,
    pub combat_max_hp: u8,
    pub ambush_group: Option<u8>,
}

impl Enemy {
    pub fn basic(
        id: usize,
        kind: EnemyKind,
        pos: Vec2,
        vel: Vec2,
        size: Vec2,
        patrol_min_x: f64,
        patrol_max_x: f64,
        base_y: f64,
        phase: f64,
    ) -> Self {
        Self {
            id,
            kind,
            pos,
            vel,
            size,
            patrol_min_x,
            patrol_max_x,
            base_y,
            phase,
            active: true,
            target_cluster: None,
            pod_name: "pod".to_string(),
            mem_mi: 128,
            target_mem_mi: 512,
            max_node_mem_mi: 608,
            supports_oom_tune: false,
            supports_overalloc: false,
            requires_env_config: false,
            is_crashloop_shot: false,
            applying_timer: 0.0,
            is_running: false,
            flew_away: false,
            is_pending: false,
            pending_timer: 0.0,
            grace_timer: 0.0,
            aggro: false,
            lunge_timer: 0.6,
            shoot_timer: 1.0,
            combat_hp: 0,
            combat_max_hp: 0,
            ambush_group: None,
        }
    }

    pub fn rect(&self) -> Rect {
        Rect::new(self.pos.x, self.pos.y, self.size.x, self.size.y)
    }
}

#[derive(Clone, Debug)]
pub struct Projectile {
    pub pos: Vec2,
    pub vel: Vec2,
    pub size: Vec2,
    pub life: f64,
    pub active: bool,
    pub is_v2: bool,
    pub is_ally: bool,
}

impl Projectile {
    pub fn rect(&self) -> Rect {
        Rect::new(self.pos.x, self.pos.y, self.size.x, self.size.y)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CrateReward {
    HealthFood,
    Coins(u32),
}

#[derive(Clone, Debug, PartialEq)]
pub enum InteractableKind {
    PodStation,
    ContainerBattery,
    KubeletGate,
    OomBriefingTrigger,
    CrashLoopBriefingTrigger {
        modal_kind: String,
    },
    LatestImageOrb {
        min_x: f64,
        max_x: f64,
        speed: f64,
        base_y: f64,
    },
    EnvConfigChip {
        min_x: f64,
        max_x: f64,
        speed: f64,
        base_y: f64,
    },
    ReplicaSetPad,
    PressurePlate(u8),
    ReplicaGate,
    SmashCrate {
        reward: CrateReward,
    },
    AmbushTrigger {
        group: u8,
        min_x: f64,
        max_x: f64,
    },
    AmbushGate {
        group: u8,
    },
    V2Cartridge,
    EngineTemplateSlot,
    BridgeAxeSwitch,
    CoreGate,
    ShiftingPod {
        ip: String,
        base_pos: Vec2,
        alt_pos: Vec2,
        period: f64,
    },
    ServiceTotem,
    RouteBadge(String),
    IngressGate {
        route: String,
    },
    FiberRailStart {
        end_x: f64,
    },
    DataKey(u8),
    PvChest(u8),
    SecretKeycard,
    LaserWall,
    EtcdVaultGate,
    AutoScaleButton {
        cluster_idx: u8,
    },
    LevelPortal {
        level_id: String,
        title: String,
    },
    MuseumTerminal,
    ShopTerminal,
    Checkpoint,
    Npc {
        name: String,
        line: String,
        style: String,
    },
    Artifact {
        id: String,
        name: String,
    },
    HiddenBonus {
        id: String,
        name: String,
    },
    KubeCoin,
    GoalCore {
        title: String,
        takeaway: String,
    },
    InfoSign {
        label: String,
        color: String,
    },
}

#[derive(Clone, Debug)]
pub struct Interactable {
    #[allow(dead_code)]
    pub id: usize,
    pub rect: Rect,
    pub kind: InteractableKind,
    pub active: bool,
    pub triggered: bool,
    pub timer: f64,
}

#[derive(Clone, Debug)]
pub struct CloneBot {
    pub delay_frames: usize,
    pub pos: Vec2,
    pub facing: f64,
    pub alive: bool,
    pub drone_respawn_timer: f64,
    pub drone_drop_y: f64,
    pub shoot_timer: f64,
}

#[derive(Clone, Debug)]
pub struct Player {
    pub pos: Vec2,
    pub vel: Vec2,
    pub size: Vec2,
    pub facing: f64,
    pub grounded: bool,
    pub coyote_timer: f64,
    pub in_pod: bool,
    pub pod_timer: f64,
    pub active_pod_station_id: Option<usize>,
    pub has_battery: bool,
    pub has_latest_image: bool,
    pub has_env_config: bool,
    pub carried_source_id: Option<usize>,
    pub shoot_cooldown: f64,
    pub jump_z: f64,
    pub vel_z: f64,
    pub has_v2_image: bool,
    pub v2_weapon: bool,
    pub route_badge: Option<String>,
    pub carrying_key: Option<u8>,
    pub has_secret: bool,
    pub in_mech: bool,
    pub on_rail: bool,
    pub rail_end_x: f64,
    pub anim_time: f64,
    pub invuln_timer: f64,
    pub health: u8,
    pub max_health: u8,
    pub lives: u8,
    pub golden_aura: bool,
    pub checkpoint: Vec2,
    pub pod_spawn: Vec2,
    pub history: Vec<(Vec2, f64)>,
}

impl Player {
    pub fn new(spawn: Vec2) -> Self {
        Self {
            pos: spawn,
            vel: Vec2::new(0.0, 0.0),
            size: Vec2::new(28.0, 30.0),
            facing: 1.0,
            grounded: false,
            coyote_timer: 0.0,
            in_pod: false,
            pod_timer: 0.0,
            active_pod_station_id: None,
            has_battery: false,
            has_latest_image: false,
            has_env_config: false,
            carried_source_id: None,
            shoot_cooldown: 0.0,
            jump_z: 0.0,
            vel_z: 0.0,
            has_v2_image: false,
            v2_weapon: false,
            route_badge: None,
            carrying_key: None,
            has_secret: false,
            in_mech: false,
            on_rail: false,
            rail_end_x: 0.0,
            anim_time: 0.0,
            invuln_timer: 0.0,
            health: 100,
            max_health: 100,
            lives: 3,
            golden_aura: false,
            checkpoint: spawn,
            pod_spawn: spawn,
            history: Vec::with_capacity(128),
        }
    }

    pub fn rect(&self) -> Rect {
        Rect::new(self.pos.x, self.pos.y, self.size.x, self.size.y)
    }
}

#[derive(Clone, Debug)]
pub struct Particle {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f64,
    pub max_life: f64,
    pub color: String,
    pub size: f64,
}

#[derive(Clone, Debug)]
pub struct BossState {
    pub active: bool,
    pub hp: u8,
    pub max_hp: u8,
    pub pos: Vec2,
    pub attack_timer: f64,
    pub target_cluster: u8,
    pub cluster_health: [u8; 3],
    pub cluster_pods: [u8; 3],
    pub beam_timer: f64,
    pub beam_from_x: f64,
    pub defeated: bool,
    pub is_subway_boss: bool,
    pub shielded_v1: bool,
    pub min_x: f64,
    pub max_x: f64,
    pub vel_x: f64,
    pub flash_timer: f64,
}

impl Default for BossState {
    fn default() -> Self {
        Self {
            active: false,
            hp: 5,
            max_hp: 5,
            pos: Vec2::new(CANVAS_W * 0.5, 76.0),
            attack_timer: 1.6,
            target_cluster: 1,
            cluster_health: [100, 100, 100],
            cluster_pods: [1, 1, 1],
            beam_timer: 0.0,
            beam_from_x: CANVAS_W * 0.5,
            defeated: false,
            is_subway_boss: false,
            shielded_v1: false,
            min_x: 0.0,
            max_x: CANVAS_W,
            vel_x: 130.0,
            flash_timer: 0.0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct LevelData {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub theme: String,
    pub is_top_down: bool,
    pub is_belt_scroller: bool,
    pub width: f64,
    pub height: f64,
    pub spawn: Vec2,
    pub tiles: Vec<Tile>,
    pub enemies: Vec<Enemy>,
    pub interactables: Vec<Interactable>,
    pub intro_tooltip: Option<String>,
    pub service_bridge_active: bool,
    pub rolling_wave_x: Option<f64>,
    pub rolling_done: bool,
    pub pv_keys_stored: [bool; 2],
    pub ambush_bounds: Option<(f64, f64)>,
    pub go_banner_timer: f64,
    pub boss: Option<BossState>,
}

#[derive(Serialize, Clone, Debug)]
pub struct DialogueData {
    pub speaker: String,
    pub text: String,
    pub kind: String,
}

#[derive(Serialize, Debug)]
pub struct FrameEvent {
    pub level_id: String,
    pub level_name: String,
    pub health: u8,
    pub max_health: u8,
    pub lives: u8,
    pub score: u32,
    pub coins: u32,
    pub active_ability: String,
    pub tooltip: Option<String>,
    pub dialogue: Option<DialogueData>,
    pub artifact_collected: Option<String>,
    pub level_completed: bool,
    pub boss_hp: Option<u8>,
    pub boss_max_hp: Option<u8>,
    pub cluster_health: Option<[u8; 3]>,
    pub is_victory: bool,
    pub enter_level: Option<String>,
    pub open_museum: bool,
    pub open_shop: bool,
    pub yaml_modal: Option<String>,
    pub secret_found: Option<String>,
}
