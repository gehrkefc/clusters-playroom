<div align="center">

<img src="web/assets/characters/geeko_portrait.png" alt="Geeko Hero Portrait" width="140" />

# Cluster's Playroom

**An interactive 2D/2.5D/Pseudo-3D Kubernetes & Rancher educational arcade game built in Rust + WebAssembly.**

**Play Live:** https://gehrkefc.github.io/clusters-playroom/

[![Play on GitHub Pages](https://img.shields.io/badge/Play%20Now-GitHub%20Pages-30BA78?style=for-the-badge&logo=github)](https://gehrkefc.github.io/clusters-playroom/)
![Rust + WebAssembly](https://img.shields.io/badge/Rust-WebAssembly-0075A8?style=for-the-badge&logo=rust)
![Languages](https://img.shields.io/badge/i18n-EN%20%7C%20PT%20%7C%20FR%20%7C%20ES%20%7C%20DE%20%7C%20HI-F59E0B?style=for-the-badge)

</div>

---

## The Story — *Episode --force: The Great `kubectl delete`*

Friday, 4:59 PM. An overly confident intern tried to "clean up one stuck test pod" and accidentally ran:

```bash
$ kubectl delete --all --all-namespaces
```

In 0.4 seconds, every Pod, Deployment, Service, and Ingress vanished. Broken containers leaked toxic dependencies on the Worker Nodes, Friday traffic hijacked the Control Plane subway, and the external highway fell into **502 Bad Gateway** chaos.

Only **Geeko**—and his wrench-wielding partner **Mechanic Geeko**—survived on the walkways of **Control Plane Plaza**. Rebuild the cluster piece by piece before Monday standup!

---

## Control Plane Plaza (Hub)

Walk the raised *Astro Bot*–style walkways inside **Control Plane Plaza**, visit the **etcd Museum**, and enter each district portal (`[E]`):

<div align="center">
  <img src="web/assets/levels/bg_plaza_topdown.png" alt="Control Plane Plaza" width="680" />
</div>

<div align="center">
  <img src="web/assets/portals/portal_pod_springs.png" alt="Pod Springs Portal" width="120" />
  <img src="web/assets/portals/portal_deployment_speedway.png" alt="Subway of Replicas Portal" width="120" />
  <img src="web/assets/portals/portal_ingress_highway.png" alt="Ingress 3000 Portal" width="120" />
  <img src="web/assets/portals/portal_persistent_caverns.png" alt="Persistent Caverns Portal" width="120" />
  <img src="web/assets/portals/portal_rancher_frontier.png" alt="Rancher Frontier Portal" width="120" />
</div>

---

## The Worlds & Real Kubernetes Concepts

| World | Genre & Gameplay | Real Kubernetes Concepts | Preview |
| :--- | :--- | :--- | :---: |
| **1. Pod Springs** | Side-scrolling platformer across Worker Nodes | Pods (ephemeral wrappers), Gecko Suit TTL, **OOMKilled (Exit 137)** `+32Mi` tuning vs `Pending`, **CrashLoopBackOff** (`:latest` & ConfigMap `ENV: PORT=8080`), **Secrets** | <img src="web/assets/levels/bg_world1_pod_springs.png" alt="Pod Springs" width="220" /> |
| **2. Subway of Replicas** | 2.5D *Final Fight*–style 4-way inside-the-train brawler | **Deployments**, **ReplicaSets (`replicas: 3`)** with self-healing AI squadmates, horizontal scaling (3 pressure plates), zero-downtime **Rolling Update (`app:v1 -> app:v2`)** vs **Traffic Overlord** | <img src="web/assets/levels/bg_world2_deployment_speedway.png" alt="Subway of Replicas" width="220" /> |
| **3. Ingress 3000** | *Top Gear 3000* pseudo-3D highway chase in the Twin-Geeko Cabriolet | **Services (`ClusterIP` + `kube-proxy`)** binding changing Pod IPs, **Layer-7 Ingress** routing (`/api` & `/web`), and curing a **502 Edge Proxy Boss** by bouncing `PORT 8080`, `TLS 443`, and `ROUTE /api` configs | <img src="web/assets/levels/tg_horizon_sky.png" alt="Ingress 3000" width="220" /> |
| **4. Persistent Caverns** | Underground cavern platforming & vault puzzle | Ephemeral storage vs **PersistentVolumes (PV / PVC)** surviving Pod crashes, **Secrets** vs plain-text ConfigMaps, and **etcd** cluster memory | <img src="web/assets/levels/bg_world4_persistent_caverns.png" alt="Persistent Caverns" width="220" /> |
| **5. Rancher Frontier** | Multi-cluster mech arena finale | **Rancher** multi-cluster fleet (`On-Prem`, `Cloud AWS`, `Edge IoT`) & **Horizontal Pod Autoscaler (HPA)** counter-beams vs **The Traffic Spike** | <img src="web/assets/levels/bg_world5_rancher_frontier.png" alt="Rancher Frontier" width="220" /> |

---

## Featured Characters, Bosses & Relics

<div align="center">
  <img src="web/assets/characters/pod_healthy.png" alt="Healthy Pod" width="90" />
  <img src="web/assets/characters/boss_traffic_overlord.png" alt="Traffic Overlord" width="120" />
  <img src="web/assets/characters/boss_traffic_spike.png" alt="The Traffic Spike" width="140" />
  <img src="web/assets/effects/hp_oil_tank.png" alt="HP Oil Tank" width="80" />
</div>

<div align="center">
  <img src="web/assets/characters/tg_cabriolet_sheet.png" alt="Twin-Geeko Cabriolet Sprite Sheet" width="520" />
</div>

### etcd Museum Artifacts
Recover all 5 relics hidden across the cluster (including the secret **Golden YAML Linter**):

<div align="center">
  <img src="web/assets/levels/artifact_kube_bot.png" alt="Kube-Bot Prototype" width="84" />
  <img src="web/assets/levels/artifact_borg_cube.png" alt="The Borg Cube" width="84" />
  <img src="web/assets/levels/artifact_helm_wheel.png" alt="The Helm Ship's Wheel" width="84" />
  <img src="web/assets/levels/artifact_golden_hat.png" alt="Golden Rancher Hat" width="84" />
  <img src="web/assets/levels/artifact_yaml_linter.png" alt="Golden YAML Linter" width="84" />
</div>

---

## Controls

| Key | Action |
| :--- | :--- |
| `WASD` / `Arrow Keys` | Move (and 4-way aisle movement in World 2 / steering & throttle in World 3) |
| `Space` | Jump (or wrench pulse / throw config in World 3) |
| `F` / `Shift` | Shoot `+32Mi` RAM / RES bolts (or wrench pulse / throw config in World 3) |
| `E` | Enter Portals, store PV Keys, pull Emergency Brake, trigger Auto-Scale |
| `M` / `Esc` / `R` | Cluster Architecture Map / Return to Plaza / Restart Stage |

---

## Run Locally

### Prerequisites
- [Rust](https://rustup.rs/) (`wasm32-unknown-unknown` target)
- [`wasm-pack`](https://rustwasm.github.io/wasm-pack/installer/)
- Python 3 (or any static HTTP server)

### Build & Play

```bash
# Run Rust unit tests
cargo test

# Build the WebAssembly bundle into web/pkg/
wasm-pack build --target web --out-dir web/pkg

# Serve locally on http://localhost:8080
make serve
```

> Already has prebuilt assets in `web/pkg/`, so you can also serve directly with `python3 -m http.server -d web 8080`.

---

## Features
- **Interactive Modals in Every Stage**: Structured into **The Story**, **Kubernetes Concept**, **What to Do**, **Visual Architecture Diagram**, **YAML Diff**, and **`kubectl` command**.
- **Living Kubernetes Architecture Map (`[M]`)**: Animated traffic flow diagram that lights up each layer as you restore Worlds 1–4.
- **6 Languages**: Full UI, modals, and runtime tooltips in **English, Português, Français, Español, Deutsch, and हिन्दी**.
- **Retro Web Audio Synthesizer**: Procedural chiptune SFX synthesized directly from Rust/WASM.
