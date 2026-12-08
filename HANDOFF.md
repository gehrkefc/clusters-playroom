# Cluster’s Playroom — AI Agent Handoff & Architecture Summary

## 1. Project Overview
**Cluster’s Playroom** is a browser-based 2D Kubernetes educational platformer (inspired by *Astro’s Playroom*) built for a **SUSE / Rancher Hackweek** using **Rust + WebAssembly (`wasm-bindgen` / `web-sys`)** and a lightweight **HTML5 / CSS / SVG / Vanilla ES Module** shell.

* **Protagonist:** **Geeko** (SUSE green chameleon wearing a Rancher cowboy hat; wears a white/emerald Astronaut **Gecko Suit** inside Pod zones and pilots a **Rancher Mech** in the Finale).
* **Premise:** An intern ran `kubectl delete --all --all-namespaces` on Friday at 4:59 PM. Geeko traverses 4 Cloud Native worlds from a top-down **Control Plane Plaza** hub, restoring a Living Kubernetes Architecture Diagram before facing **The Traffic Spike** in **Rancher Frontier**.
* **Languages Supported (`web/i18n.js`):** English (`en`), Português (`pt`), Français (`fr`), Español (`es`), Deutsch (`de`), and हिन्दी (`hi`) — keeping official Kubernetes terms (`Pod`, `Deployment`, `ReplicaSet`, `Service`, `ClusterIP`, `Ingress`, `PersistentVolume`, `ConfigMap`, `Secret`, `etcd`, `Kubelet`, `kube-proxy`, `OOMKilled`, `CrashLoopBackOff`, `kubectl`) in English.

---

## 2. Build, Test & Run Commands
* **Run Rust unit tests:**
  ```bash
  cargo test
  ```
* **Build WebAssembly bundle (`web/pkg/`):**
  ```bash
  wasm-pack build --target web --out-dir web/pkg
  # or ./build.sh / make build
  ```
* **Syntax-check JS modules:**
  ```bash
  node --check web/main.js && node --check web/i18n.js && node --check web/diagram.js
  ```
* **Serve locally:**
  ```bash
  python3 -m http.server -d web 8080
  # Open http://localhost:8080 (hard-refresh Ctrl+Shift+R after rebuilding Wasm)
  ```
* **Environment note:** `rustc 1.94.0`, `wasm-pack 0.15.1`, `wasm32-unknown-unknown` target, `python3`, `node`, and ImageMagick 7 (`magick`) are installed.

---

## 3. Repository Structure & FFI Boundary

### Rust/Wasm Core (`src/`)
* `Cargo.toml` — `cdylib` + `rlib`; `wasm-bindgen`, `serde`, `serde-wasm-bindgen`, `console_error_panic_hook`, `web-sys` (`CanvasRenderingContext2d`, `TextMetrics`, `HtmlImageElement`, `AudioContext`, `OscillatorNode`, `GainNode`, etc.).
* `src/types.rs` — Core structs & enums: `Vec2`, `Rect`, `TileKind`, `Enemy` (includes OOM memory tuning, aggro/lunge/shoot timers, `applying_timer`, `is_running`, `is_crashloop_shot`), `Projectile`, `InteractableKind`, `Player` (`health: 100`, `lives: 3`, `pod_timer`, `active_pod_station_id`, `carried_source_id`, etc.), `CloneBot`, `BossState`, `LevelData`, `FrameEvent`.
* `src/input.rs` — Keyboard state (`pressed`, `just_pressed`, `just_released`), `105ms` jump buffer, 4-directional movement (`left`, `right`, `up`, `down`), `interact_just_pressed` (`E`), `shoot_just_pressed` (`F` / `ShiftLeft` / `X`), `restart_just_pressed` (`R`).
* `src/physics.rs` — 60 Hz fixed-timestep (`FIXED_DT = 1/60`) platformer physics (`step_player`, coyote time `100ms`, variable jump release, springs, conveyors, speed pads, one-way platforms, fiber-optic rail) + 4-directional overhead hub movement (`step_player_topdown`).
* `src/camera.rs` — Smooth exponential camera tracking (centered in top-down Plaza, lead-offset in side-scrollers) + deterministic trauma screen shake.
* `src/audio.rs` — Procedural Web Audio API 8-bit synth (`Jump`, `Spring`, `PodEnter`, `PodBreak`, `Collect`, `Hurt`, `Switch`, `LaserBeam`, `Win`), unlocked on first keydown.
* `src/renderer.rs` — High-DPI/4K Canvas2D renderer (`set_transform(scale_x, scale_y)`), seamless parallax backdrops, top-down server motherboard Plaza overlay, tiled `tiles_world.png` platforms/walls, `fx_toxic_fog.png` mist, `fx_hazard_spikes.png`, ground-raycast drop shadows, sprite-sheet frame slicing, and screen-space **Street Fighter Arcade HUD** (Geeko portrait, slanted HP bar, 3 K8s-heart lives, `PTS`, `Kube Coins`, and World 5 `VS` Boss bar).
* `src/lib.rs` — `GameEngine` `#[wasm_bindgen]` exports:
  * `new(canvas_id)`
  * `register_image(key, HtmlImageElement)`
  * `set_canvas_pixels(w, h)` (clamped `960x540` up to `3840x2160` 4K)
  * `set_completed_worlds(csv)`
  * `set_saved_stats(coins, score)`
  * `load_level(level_id)` / `load_plaza(from_world)` / `restart_level()`
  * `tick(dt_ms) -> FrameEvent` (clamped `dt_ms <= 50ms`)
  * `on_key_down(code)` / `on_key_up(code)` / `clear_input()` / `set_muted(bool)`
* `src/levels/` — `mod.rs` (registry + unit test `all_levels_load_with_expected_objectives`), `hub_plaza.rs`, `level1_pod_springs.rs` .. `level5_rancher_frontier.rs`.

### Web Shell (`web/`)
* `web/index.html` — Star Wars opening crawl (`#title-screen`), collapsible topbar + full-viewport 16:9 game stage (`#game-screen`), and modals: `#map-modal` (interactive SVG diagram), `#museum-modal` (`etcd Museum`), `#briefing-modal` (stage intro + nested Pod diagram), `#yaml-modal` (color-coded YAML diffs + highlighted `ConfigMap`/`Secret` diagrams), `#secret-modal` (hidden relic discovery), and `#victory-modal`.
* `web/styles.css` — Retro arcade typography (`Press Start 2P` + `VT323`), viewport-responsive `aspect-ratio: 16 / 9` scaling, Star Wars perspective crawl, and `.pod-diagram.focus-config` / `.focus-secret` shading.
* `web/main.js` — Asset preloader (`GAME_IMAGES`), `localStorage` persistence (`clusters_playroom_progress_v1`), `ResizeObserver`/resize 4K canvas sync, `requestAnimationFrame` loop (`try/finally` protected), modal `350ms` key-guard (closes with `Enter`/`Escape`, never `Space`), and **Demo Mode: Unlock All** toggle.
* `web/diagram.js` — Interactive SVG Kubernetes Architecture Diagram with progressive illumination & animated CSS/SVG traffic packets.
* `web/i18n.js` — Full 6-language dictionary (`en`, `pt`, `fr`, `es`, `de`, `hi`), `getTakeawayDetails`, and `translateRuntime` for Rust-originated tooltips, NPC lines, and takeaways.

---

## 4. Gameplay Mechanics & Rules Implemented
* **Walkable Top-Down Control Plane Plaza (`control-plane-plaza`, `1200×760`):** Geeko walks 4-directionally across a detailed server motherboard (`bg_plaza_topdown.png`). Each socket bay (`Ingress`, `Control Plane`, `Worker Array`, `etcd/PV`) powers up and animates bus packets as worlds are restored. Houses the `Cluster Architect` NPC, `etcd Museum` terminal, 4 World Portals, and the center `Rancher Frontier` altar.
* **Street Fighter HUD, 3 Lives, HP & Scoring:**
  * Every stage starts with **`3` lives** and **`100 HP`**. Reaching `0 HP` or falling into hazards/pits costs 1 life; `0` lives restarts the stage with `3` lives restored.
  * Points (`+50` Kube Coin, `+25` OOM bump, `+250` Pod saved, `+500` artifact/secret, `+300` boss hit, `+1000` stage clear) and `Kube Coins` persist in `localStorage`.
* **Gecko Suit (`PodStation`):** Dressing in the suit removes it from the pad (`SUIT EQUIPPED`) and protects Geeko over `ToxicGas` for **`6.0s`**. On expiry or Pod shatter, the suit returns to its pad.
* **Violent `OOMKilled` Pods + `+32Mi` RAM Patch Blaster (`F` / `ShiftLeft` / `X`):**
  * Error Pods jump continuously; within `270 px`, `OomKilled` charges (`225 px/s`), leaps, and fires fast `SIGKILL` bolts (`435 px/s` in World 1), dealing `-25 HP` without teleporting.
  * Shooting `+32Mi` bumps `384Mi -> 512Mi` (`Running ✓` grounded Pod). On `cache-heavy` (`supports_overalloc: true`), shooting past `512Mi` into `640Mi+` triggers `Pending: Insufficient memory` for `3.2s` before resetting.
* **`CrashLoopBackOff` Pods (Mario Hold-and-Deliver + 2s `APPLYING` Blink):**
  * Each `CrashLoopBackOff` Pod has a fast, weaving `app:latest` orb or `ENV: PORT=8080` chip nearby. Touching `CrashLoopBackOff` empty-handed drains `-45 HP` (never instant-kills); its shots drain `-25 HP`.
  * Geeko holds one item at a time (`carried_source_id`); dying or Pod-shattering resets unspent carried items (`app:latest`, `ENV:8080`, `Secret Key`, `Route Badge`, `Secret Keycard`, `Data Key`) back to their spawns.
  * Delivering the fix triggers a **`2.0s` blinking blue/green `APPLYING` transition** (`pod_applying.png` <-> `pod_healthy.png`) before locking into `Running ✓`.
* **Strict Stage Progression Gating:** `KubeletGate`, `EtcdVaultGate`, and `GoalCore` block completion until all stage Pods (`OomKilled` + `CrashLoopBackOff`) and core stage mechanics are resolved.
* **Pre-Encounter Instructional Modals:** `OomBriefingTrigger` and `CrashLoopBriefingTrigger` (`0..540` full height) fire *before* their Pods/Gecko Suits to explain the Kubernetes concept + YAML diff.

---

## 5. Level Summary (`src/levels/`)
1. **World 1 — `pod-springs` (`3080×540`):** `api-worker` (`OOMKilled` #1), `checkout-api` (`CrashLoop` #1 via `app:latest`), `auth-worker` (`CrashLoop` #2 via `ENV: PORT=8080`), flush `y=440` Toxic Fog trenches, `YAML Engineer` NPC, `cache-heavy` (`OOMKilled` #2 with `Pending` twist on widened `Worker Node 02`), `Secret Key` + `Metal Door`, `Node Gantry Loft` (`The Kube-Bot Prototype`), invisible `Golden YAML Linter` atop the final Kubelet wall (`x=2540, y=152`), and `8` Kube Coins.
2. **World 2 — `deployment-speedway` (Replica Arcade, `src/arcade.rs`):** The player never carries Pods. A Traffic beast throws `GET`/`POST` at three ledges; requests that get past the line are retried (heal the traffic). Press `E` on the replicas console to scale `1 -> 3` (ReplicaSet launches Pods), watch one fallen Pod get replaced (self-healing), then learn `app:v1` answers only `GET`. Carry `app:v2` to the Deployment's template slot: a rolling update (`maxSurge: 1`, `maxUnavailable: 0`, `rs-v1`/`rs-v2` counters) swaps Pods one at a time; `app:v2` answers `POST` too and drops the traffic. `src/deployment.rs` and the `DeployBay`/`ReplicaGate`/`DeployKey` handlers are from an earlier design and are not used by the current level.
3. **World 3 — `ingress-highway` (`3250×540`):** Shifting Pod IP platforms (`10.244.x.x`), `ClusterIP` Service Totem light bridge, `Container Mover + Whale` NPC, `ingress-auth` (`ENV:8080`), `/api` & `/web` Route Badges + Ingress Gates, `The Helm Ship's Wheel`, and Fiber-Optic Rail sprint.
4. **World 4 — `persistent-caverns` (`3240×540`):** `cavern-db` (`app:latest`), ephemeral `DataKey`s vs. `PvChest` persistence across death, `ConfigMap: THEME=DARK` gag sign, purple `SecretKeycard` + `LaserWall`, `vault-sync` (`ENV:8080`), `The Golden Rancher Cowboy Hat`, `etcd Guardian` NPC, and `EtcdVaultGate`.
5. **Finale — `rancher-frontier` (`960×540`):** Rancher Mech arena across 3 cluster islands (`On-Prem`, `Cloud AWS`, `Edge`) vs. `The Traffic Spike` (5 HP, `AutoScaleButton [E]`).

---

## 6. Asset Inventory (`web/assets/` — 39 RGBA PNGs)
* **`characters/` (8):**
  * `geeko_sheet.png` (`768×128`, 6× `128×128`: idle, runA, runB, jump, fall, mech)
  * `geeko_astronaut_sheet.png` (`640×128`, 5× `128×128`: idle, runA, runB, jump, fall)
  * `geeko_portrait.png` (`256×256`)
  * `enemies_sheet.png` (`384×128`, 3× `128×128`: OOMKilled, CrashLoopBackOff, TrafficSpike)
  * `npcs_sheet.png` (`640×128`, 5× `128×128`: Architect, YAML, Coffee, Whale Mover, etcd Guardian)
  * `pod_healthy.png` (`128×128`) & `pod_applying.png` (`128×128`)
  * `boss_traffic_spike.png` (`512×256`)
* **`levels/` (13):**
  * `bg_plaza_topdown.png` (`2400×1520` server motherboard floor)
  * `bg_plaza.png`, `bg_world1_pod_springs.png`, `bg_world2_deployment_speedway.png`, `bg_world3_ingress_highway.png`, `bg_world4_persistent_caverns.png`, `bg_world5_rancher_frontier.png` (`1920×1080` each)
  * `tiles_world.png` (`640×128`, 5× `128×128`: ground surface, wall block, one-way catwalk, v1, v2)
  * `artifact_kube_bot.png`, `artifact_borg_cube.png`, `artifact_helm_wheel.png`, `artifact_golden_hat.png`, `artifact_yaml_linter.png` (`128×128` each)
* **`effects/` (13):**
  * `fx_pod_shield.png` (`192×192`), `fx_portal_vortex.png` (`256×96`, 4× `64×96`), `fx_counter_beam.png` (`128×512`), `fx_rolling_wave.png` (`128×1080`), `fx_particles.png` (`256×64`, 4× `64×64`), `fx_toxic_fog.png` (`256×96`), `fx_hazard_spikes.png` (`256×128`)
  * `prop_stations.png` (`512×128`, 4× `128×128`), `prop_pod_suit.png` (`128×128`), `door_metal_gate.png` (`96×192`)
  * `icon_container_image.png`, `icon_env_config.png`, `icon_kube_coin.png` (`128×128` each)
* **`portals/` (5):**
  * `portal_pod_springs.png`, `portal_deployment_speedway.png`, `portal_ingress_highway.png`, `portal_persistent_caverns.png`, `portal_rancher_frontier.png` (`192×224` each)

---

## 7. Good Next Steps for Continuation
1. **Kube Coin Shop / Unlocks in Control Plane Plaza:** Coins (`progress.coins`) are already collected and persisted in `localStorage` specifically to be spent later (e.g., buy cosmetic hats, extra starting HP/lives, or RAM Blaster rapid-fire in a Plaza terminal).
2. **Full 6-Language `getTakeawayDetails` for Worlds 2–4:** In `web/i18n.js`, `pod-springs` has all 6 languages (`en`, `pt`, `fr`, `es`, `de`, `hi`) in `getTakeawayDetails`, while `deployment-speedway`, `ingress-highway`, and `persistent-caverns` currently have `en` (falling back to English). Add `pt`/`fr`/`es`/`de`/`hi` entries there.
3. **Custom PNG Icons for World 3/4 Pickups:** Replace the remaining simple geometric rectangles in `src/renderer.rs` (`DataKey`, `RouteBadge`, `SecretKeycard`) with dedicated `128×128` PNGs.
4. **Automated Gameplay / E2E Smoke Tests:** Add Rust physics/mechanic unit tests (e.g. `+32Mi` OOM transition, `2s` `applying_timer` transition, `6s` Gecko Suit expiration, `reset_carried_items` on death) alongside Playwright browser tests.
