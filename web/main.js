import init, { GameEngine } from './pkg/clusters_playroom.js';
import { renderDiagram } from './diagram.js';
import { LANGUAGES, getSavedLang, saveLang, getDict, translateRuntime, getTakeawayDetails } from './i18n.js';

const STORAGE_KEY = 'clusters_playroom_progress_v1';
let currentLang = getSavedLang();
const WORLDS = [
  'pod-springs',
  'deployment-speedway',
  'ingress-highway',
  'persistent-caverns',
];

const ARTIFACT_META = [
  {
    id: 'kube-bot-proto',
    name: 'The Kube-Bot Prototype',
    world: 'World 1: Pod Springs',
    img: 'assets/levels/artifact_kube_bot.png',
    lore: 'An early Rancher chassis prototype preserved inside a sturdy Worker Node.',
  },
  {
    id: 'borg-cube',
    name: 'The Borg Cube',
    world: 'World 2: Deployment Speedway',
    img: 'assets/levels/artifact_borg_cube.png',
    lore: "A tribute to Google's Borg system—the spiritual ancestor of Kubernetes.",
  },
  {
    id: 'helm-wheel',
    name: "The Helm Ship's Wheel",
    world: 'World 3: Ingress Highway',
    img: 'assets/levels/artifact_helm_wheel.png',
    lore: 'Charts a steady course through turbulent Pod IPs and microservice seas.',
  },
  {
    id: 'golden-hat',
    name: 'The Golden Rancher Cowboy Hat',
    world: 'World 4: Persistent Caverns',
    img: 'assets/levels/artifact_golden_hat.png',
    lore: 'Forged in persistent storage—survives pod restarts and cluster storms.',
  },
  {
    id: 'golden-yaml-linter',
    name: 'The Golden YAML Linter (Secret)',
    world: 'World 1: Top of Kubelet Wall',
    img: 'assets/levels/artifact_yaml_linter.png',
    lore: 'An invisible relic hidden atop the final Kubelet wall—catches trailing spaces before kubectl apply!',
  },
];

const STAGE_BRIEFINGS = {
  'pod-springs': {
    badge: 'WORLD 1 — CONTAINERS & PODS',
    title: 'Pod Springs',
    bg: 'assets/levels/bg_world1_pod_springs.png',
    funny:
      'Bare containers wandering around a server are basically raccoons without leashes—one library clash and everything catches fire.',
    k8s:
      'A Pod is the smallest deployable unit in Kubernetes: a protective wrapper around containers running on a Worker Node (managed by Kubelet). Pods are ephemeral—if one breaks, Kubernetes discards it and spawns a replacement.',
    mission:
      'Step into a Pod Station to wrap Geeko in a Pod Bubble, cross purple Toxic Dependency Gas safely, grab the Container Battery, and unlock the Kubelet Gate!',
  },
  'deployment-speedway': {
    badge: 'WORLD 2 — REPLICASETS & ROLLING UPDATES',
    title: 'Deployment Speedway',
    bg: 'assets/levels/bg_world2_deployment_speedway.png',
    funny:
      'Running 1 Pod in production works great... right until someone reboots a node or looks at the server funny.',
    k8s:
      'Deployments and ReplicaSets continuously compare Current State vs. Desired State (replicas: 3). If a Pod crashes, the Control Plane self-heals by launching a new clone. Rolling Updates upgrade Pods from v1 to v2 with zero downtime!',
    mission:
      'Fix the 3 broken Pods, fly each Running Pod up to the Deployment crate in the sky (replicas: 3). Grab the Rocket once at the start and hold Jump to fly. When the GAS bar empties you fall, but you keep the Rocket — wait for it to refill. Survive the self-heal, then sprint the v1 -> v2 Rolling Update!',
  },
  'ingress-highway': {
    badge: 'WORLD 3 — SERVICES & INGRESS',
    title: 'Ingress Highway',
    bg: 'assets/levels/bg_world3_ingress_highway.png',
    funny:
      'Because Pods get replaced constantly, their IP addresses change more often than a developer changes their coffee order.',
    k8s:
      'A Service (ClusterIP) gives ephemeral Pods a stable virtual endpoint via kube-proxy so traffic never gets lost. An Ingress acts as the smart HTTP front door, routing /api and /web requests to the right Service.',
    mission:
      'Activate the ClusterIP Service Totem [E] to lock a stable light-bridge onto shifting Pod IPs, collect matching /api & /web Route Badges, and ride the Fiber-Optic Rail!',
  },
  'persistent-caverns': {
    badge: 'WORLD 4 — STORAGE, SECRETS & ETCD',
    title: 'Persistent Caverns',
    bg: 'assets/levels/bg_world4_persistent_caverns.png',
    funny:
      'Storing database files inside a Pod is like writing passwords on a napkin in a rainstorm. And storing passwords in a plain ConfigMap is basically tweeting them.',
    k8s:
      'PersistentVolumes (PVs) keep data safe outside the Pod lifecycle across restarts. Secrets protect sensitive credentials (unlike plain-text ConfigMaps), and etcd is the distributed key-value brain holding the entire cluster’s state.',
    mission:
      'Store both Data Keys inside cable-bolted PV Chests [E] so they survive death, grab the purple Secret Keycard to disable the laser gate, and unlock the etcd Vault!',
  },
  'rancher-frontier': {
    badge: 'FINALE — MULTI-CLUSTER RANCHER',
    title: 'Rancher Frontier',
    bg: 'assets/levels/bg_world5_rancher_frontier.png',
    funny:
      'Congrats, you fixed one cluster! Now look behind you—On-Prem, Cloud AWS, and Edge IoT are all getting slammed by Friday traffic at once.',
    k8s:
      'Rancher unifies multi-cluster management across clouds, datacenters, and edge nodes. When Traffic Spikes hit, Horizontal Pod Autoscaling (HPA) scales out workloads to keep every cluster healthy.',
    mission:
      'Pilot the Rancher Mech across On-Prem, Cloud AWS, and Edge islands, dodge red spike projectiles, and hit [E] (or stomp) the targeted cluster’s Auto-Scale Button 5 times!',
  },
};

const YAML_MODALS = {
  oom: {
    title: 'ALERT: OOMKilled (Exit Code 137)!',
    badge: 'PRESS [F] OR [SHIFT] TO BUMP +32Mi',
    explain:
      'Your container ate more RAM than its resources.limits.memory allowed, so the Linux kernel OOM Killer terminated it! Shoot +32Mi RAM Bolts [F / Shift] until the Pod hits 512Mi to free it—but careful on Pod #2: over-allocating past Node RAM makes it Pending!',
    diffLines: [
      '  resources:',
      '    requests:',
      '      memory: "256Mi"',
      '    limits:',
      '-     memory: "384Mi"   # Too low -> OOMKilled (Exit 137)!',
      '+     memory: "512Mi"   # Goldilocks sweet spot -> Running!',
    ],
    cmd: '$ kubectl apply -f pod.yaml   # pod/api-worker configured',
  },
  crashloop: {
    title: 'ALERT: CrashLoopBackOff Ahead!',
    badge: 'CATCH app:latest -> PATCH POD',
    explain:
      'Up ahead, checkout-api is stuck in CrashLoopBackOff because its container image tag (v1-buggy) crashes on startup! Catch the fast-moving app:latest Container Image orb and carry it into the Pod (touching it empty-handed drains -45 HP!):',
    diffLines: [
      '  spec:',
      '    containers:',
      '    - name: checkout-api',
      '-     image: registry.suse.com/app:v1-buggy   # Crashes on boot!',
      '+     image: registry.suse.com/app:latest     # Fixed release -> Running!',
    ],
    cmd: '$ kubectl set image deployment/web checkout-api=registry.suse.com/app:latest',
  },
  crashloop_env: {
    title: 'ALERT: Missing ConfigMap Env Ahead!',
    badge: 'GRAB ENV: PORT=8080 -> PATCH POD',
    explain:
      'Up ahead, auth-worker is stuck in CrashLoopBackOff because its required PORT environment variable is missing! Catch the moving ENV: PORT=8080 ConfigMap chip and deliver it to the Pod:',
    diffLines: [
      '  spec:',
      '    containers:',
      '    - name: auth-worker',
      '      envFrom:',
      '-     # Missing ConfigMap -> Error: PORT is not set (exit 1)',
      '+     - configMapRef:',
      '+         name: auth-config   # Provides PORT=8080 -> Running!',
    ],
    cmd: '$ kubectl create configmap auth-config --from-literal=PORT=8080',
  },
  secret_key: {
    title: 'Kubernetes Secret Acquired!',
    badge: 'SECRET KEY',
    explain:
      'Unlike ConfigMaps (plain text), a Kubernetes Secret stores sensitive passwords, tokens, and door keys encoded/encrypted in etcd and mounts them only into authorized Pods:',
    diffLines: [
      '  apiVersion: v1',
      '  kind: Secret',
      '  metadata:',
      '    name: kubelet-door-secret',
      '  type: Opaque',
      '  data:',
      '+   door-key: c3VwZXItc2VjcmV0LWtleQ==  # Base64 / Encrypted in etcd!',
    ],
    cmd: '$ kubectl create secret generic kubelet-door-secret --from-literal=door-key=*****',
  },
};

const GAME_IMAGES = {
  geeko_sheet: 'assets/characters/geeko_sheet.png',
  geeko_portrait: 'assets/characters/geeko_portrait.png',
  enemies_sheet: 'assets/characters/enemies_sheet.png',
  npcs_sheet: 'assets/characters/npcs_sheet.png',
  boss_traffic_spike: 'assets/characters/boss_traffic_spike.png',
  bg_plaza: 'assets/levels/bg_plaza.png',
  bg_plaza_topdown: 'assets/levels/bg_plaza_topdown.png',
  bg_world1_pod_springs: 'assets/levels/bg_world1_pod_springs.png',
  bg_world2_deployment_speedway: 'assets/levels/bg_world2_deployment_speedway.png',
  bg_world3_ingress_highway: 'assets/levels/bg_world3_ingress_highway.png',
  bg_world4_persistent_caverns: 'assets/levels/bg_world4_persistent_caverns.png',
  bg_world5_rancher_frontier: 'assets/levels/bg_world5_rancher_frontier.png',
  portal_pod_springs: 'assets/portals/portal_pod_springs.png',
  portal_deployment_speedway: 'assets/portals/portal_deployment_speedway.png',
  portal_ingress_highway: 'assets/portals/portal_ingress_highway.png',
  portal_persistent_caverns: 'assets/portals/portal_persistent_caverns.png',
  portal_rancher_frontier: 'assets/portals/portal_rancher_frontier.png',
  artifact_kube_bot: 'assets/levels/artifact_kube_bot.png',
  artifact_borg_cube: 'assets/levels/artifact_borg_cube.png',
  artifact_helm_wheel: 'assets/levels/artifact_helm_wheel.png',
  artifact_golden_hat: 'assets/levels/artifact_golden_hat.png',
  artifact_yaml_linter: 'assets/levels/artifact_yaml_linter.png',
  fx_pod_shield: 'assets/effects/fx_pod_shield.png',
  fx_portal_vortex: 'assets/effects/fx_portal_vortex.png',
  fx_counter_beam: 'assets/effects/fx_counter_beam.png',
  fx_rolling_wave: 'assets/effects/fx_rolling_wave.png',
  fx_particles: 'assets/effects/fx_particles.png',
  prop_stations: 'assets/effects/prop_stations.png',
  prop_pod_suit: 'assets/effects/prop_pod_suit.png',
  icon_kube_coin: 'assets/effects/icon_kube_coin.png',
  icon_container_image: 'assets/effects/icon_container_image.png',
  icon_env_config: 'assets/effects/icon_env_config.png',
  fx_toxic_fog: 'assets/effects/fx_toxic_fog.png',
  fx_hazard_spikes: 'assets/effects/fx_hazard_spikes.png',
  door_metal_gate: 'assets/effects/door_metal_gate.png',
  deploy_idle: 'assets/effects/deploy_idle.png',
  deploy_active: 'assets/effects/deploy_active.png',
  tiles_world: 'assets/levels/tiles_world.png',
  pod_healthy: 'assets/characters/pod_healthy.png',
  pod_applying: 'assets/characters/pod_applying.png',
  geeko_astronaut_sheet: 'assets/characters/geeko_astronaut_sheet.png',
};

function registerAllAssets(eng) {
  Object.entries(GAME_IMAGES).forEach(([key, src]) => {
    const img = new Image();
    img.src = src;
    if (img.complete) {
      eng.register_image(key, img);
    } else {
      img.addEventListener('load', () => eng.register_image(key, img));
    }
  });
}

let engine = null;
let lastTime = performance.now();
let muted = false;
let inCanvas = false;
let currentLevelId = 'control-plane-plaza';
let lastWorldId = '';
let paused = false;
let modalOpenedAt = 0;
let pendingReturnToPlaza = false;
let demoMode = false;

let progress = loadProgress();

const titleScreen = document.getElementById('title-screen');
const gameScreen = document.getElementById('game-screen');

const k8sDiagram = document.getElementById('k8s-diagram');
const rancherZoomFrame = document.getElementById('rancher-zoom-frame');
const hubProgress = document.getElementById('hub-progress');
const clusterStatusBadge = document.getElementById('cluster-status-badge');
const museumCount = document.getElementById('museum-count');
const finaleWrap = document.getElementById('finale-cta-wrap');

const btnBackPlaza = document.getElementById('btn-back-plaza');
const btnRestart = document.getElementById('btn-restart');
const hudLevel = document.getElementById('hud-level');
const hudAbility = document.getElementById('hud-ability');
const hudBoss = document.getElementById('hud-boss');
const gameTopbar = document.getElementById('game-topbar');
const btnToggleTopbar = document.getElementById('btn-toggle-topbar');
const tooltipBanner = document.getElementById('tooltip-banner');
const dialogueBox = document.getElementById('dialogue-box');
const dialogueSpeaker = document.getElementById('dialogue-speaker');
const dialogueText = document.getElementById('dialogue-text');

const mapModal = document.getElementById('map-modal');
const museumModal = document.getElementById('museum-modal');
const museumGrid = document.getElementById('museum-grid');
const briefingModal = document.getElementById('briefing-modal');
const yamlModal = document.getElementById('yaml-modal');
const secretModal = document.getElementById('secret-modal');
const victoryModal = document.getElementById('victory-modal');
const victoryStats = document.getElementById('victory-stats');

function loadProgress() {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (raw) {
      const parsed = JSON.parse(raw);
      return {
        completed: new Set(parsed.completed || []),
        artifacts: new Set(parsed.artifacts || []),
        finaleVictory: Boolean(parsed.finaleVictory),
        coins: Number(parsed.coins || 0),
        score: Number(parsed.score || 0),
      };
    }
  } catch {
    // ignore corrupt storage
  }
  return { completed: new Set(), artifacts: new Set(), finaleVictory: false, coins: 0, score: 0 };
}

function syncEngineProgress() {
  if (engine) {
    engine.set_completed_worlds(Array.from(progress.completed).join(','));
    engine.set_saved_stats(progress.coins || 0, progress.score || 0);
  }
}

function saveProgress() {
  localStorage.setItem(
    STORAGE_KEY,
    JSON.stringify({
      completed: Array.from(progress.completed),
      artifacts: Array.from(progress.artifacts),
      finaleVictory: progress.finaleVictory,
      coins: progress.coins || 0,
      score: progress.score || 0,
    })
  );
  if (engine) {
    engine.set_completed_worlds(Array.from(progress.completed).join(','));
  }
}

function showPlaza(fromWorld = lastWorldId) {
  if (!engine) return;
  syncEngineProgress();
  engine.load_plaza(fromWorld || '');
  currentLevelId = 'control-plane-plaza';
  inCanvas = true;
  paused = false;
  pendingReturnToPlaza = false;
  titleScreen.classList.add('hidden');
  mapModal.classList.add('hidden');
  museumModal.classList.add('hidden');
  briefingModal.classList.add('hidden');
  dialogueBox.classList.add('hidden');
  rancherZoomFrame.classList.add('hidden');
  gameScreen.classList.remove('hidden');
  btnBackPlaza.classList.add('hidden');
  btnRestart.classList.add('hidden');
  hudBoss.classList.add('hidden');
  syncCanvasResolution();
  refreshHubUI();
  lastTime = performance.now();
}

function applyLanguage(lang) {
  currentLang = lang;
  saveLang(lang);
  const t = getDict(lang);

  const titleSel = document.getElementById('lang-select-title');
  const hudSel = document.getElementById('lang-select-hud');
  if (titleSel) titleSel.value = lang;
  if (hudSel) hudSel.value = lang;

  document.getElementById('lang-label-title').textContent = t.langLabel;
  document.getElementById('crawl-pre').textContent = t.crawlPre;
  document.getElementById('crawl-ep').textContent = t.crawlEp;
  document.getElementById('crawl-sub').textContent = t.crawlSub;
  document.getElementById('crawl-p1').textContent = t.crawlP1;
  document.getElementById('crawl-p2').textContent = t.crawlP2;
  document.getElementById('crawl-p3').textContent = t.crawlP3;
  document.getElementById('crawl-p4').textContent = t.crawlP4;
  document.getElementById('btn-enter-plaza').textContent = t.enterPlaza;

  const isCollapsed = gameTopbar.classList.contains('hidden');
  btnToggleTopbar.innerHTML = isCollapsed
    ? `&#9660; ${t.menuBtn} [Tab]`
    : `&#9650; ${t.menuBtn} [Tab]`;

  btnBackPlaza.textContent = t.btnBackPlaza;
  document.getElementById('btn-map').textContent = t.btnMap;
  document.getElementById('btn-museum').innerHTML = `${t.btnMuseum} (<span id="museum-count">${progress.artifacts.size}</span>/${ARTIFACT_META.length})`;
  btnRestart.textContent = t.btnRestart;
  document.getElementById('btn-mute').textContent = muted ? t.soundOff : t.soundOn;
  document.getElementById('btn-reset').textContent = t.btnReset;
  document.getElementById('btn-demo-mode').textContent = demoMode ? t.demoOn : t.demoOff;
  document.getElementById('footer-controls-text').textContent = t.footerControls;

  document.getElementById('dialogue-close').textContent = t.continueBtn;
  document.getElementById('btn-close-map').textContent = `${t.closeBtn} [M]`;
  document.getElementById('btn-close-museum').textContent = t.closeBtn;
  document.getElementById('btn-close-yaml').textContent = t.gotItBtn;
  document.getElementById('btn-start-stage').textContent = t.deployGeekoBtn;
  document.getElementById('secret-badge').textContent = t.secretBadge;
  document.getElementById('btn-close-secret').textContent = t.awesomeBtn;

  document.getElementById('rancher-zoom-sub').textContent = t.rancherZoomSub;
  document.getElementById('rancher-prod-status').textContent = t.rancherProdStatus;
  document.getElementById('rancher-eu-status').textContent = t.rancherSpikeStatus;
  document.getElementById('rancher-edge-status').textContent = t.rancherSpikeStatus;

  document.getElementById('map-modal-title').textContent = t.mapTitle;
  document.getElementById('museum-modal-title').textContent = t.museumTitle;
  document.getElementById('victory-badge').textContent = t.victoryBadge;
  document.getElementById('victory-title').textContent = t.victoryTitle;
  document.getElementById('victory-desc').textContent = t.victoryDesc;
  document.getElementById('btn-victory-plaza').textContent = t.victoryReturn;
  document.getElementById('btn-launch-finale').textContent = t.launchFinale;

  document.getElementById('briefing-label-funny').textContent = t.labelSituation;
  document.getElementById('briefing-label-real').textContent = t.labelRealK8s;
  document.getElementById('briefing-label-mission').textContent = t.labelMission;
  document.getElementById('pd-title').textContent = t.pdTitle;
  document.getElementById('pd-svc-sub').textContent = t.pdSvcSub;
  document.getElementById('pd-pod-sub').textContent = t.pdPodSub;
  document.getElementById('dd-title').textContent = t.ddTitle;
  document.getElementById('dd-deploy-sub').textContent = t.ddDeploySub;
  document.getElementById('dd-rs-sub').textContent = t.ddRsSub;
  document.getElementById('dd-heal').textContent = t.ddHeal;
  document.getElementById('dd-run-1').textContent = t.ddRunning;
  document.getElementById('dd-run-2').textContent = t.ddRunning;
  document.getElementById('dd-roll').textContent = t.ddReplacing;
  document.getElementById('yaml-pd-title').textContent = t.pdTitle;
  document.getElementById('yaml-pd-svc-sub').textContent = t.pdSvcSub;
  document.getElementById('yaml-pd-pod-sub').textContent = t.pdPodSub;

  refreshHubUI();
}

function refreshHubUI() {
  const t = getDict(currentLang);
  const count = WORLDS.filter((w) => progress.completed.has(w)).length;
  hubProgress.textContent = `${count}/4 ${t.restoredLabel}`;
  const mCount = document.getElementById('museum-count');
  if (mCount) mCount.textContent = String(progress.artifacts.size);

  if (count === 0) {
    clusterStatusBadge.textContent = t.clusterOffline;
    clusterStatusBadge.className = 'status-offline';
  } else if (count < 4) {
    clusterStatusBadge.textContent = `${t.clusterDegraded} (${count * 25}%)`;
    clusterStatusBadge.className = 'status-partial';
  } else {
    clusterStatusBadge.textContent = t.clusterHealthy;
    clusterStatusBadge.className = 'status-healthy';
  }

  WORLDS.forEach((w) => {
    const card = document.querySelector(`.world-card[data-world="${w}"]`);
    const label = document.getElementById(`state-${w}`);
    const done = progress.completed.has(w);
    if (card && label) {
      card.classList.toggle('done', done);
      label.textContent = done ? t.statusRestored : t.statusOffline;
    }
  });

  finaleWrap.classList.toggle('hidden', count < 4);
  renderDiagram(
    k8sDiagram,
    progress.completed,
    (worldId) => {
      mapModal.classList.add('hidden');
      startWorld(worldId);
    },
    t
  );
}

function startWorld(worldId) {
  if (!engine) return;
  if (worldId === 'rancher-frontier') {
    launchFinaleWithZoom();
    return;
  }
  launchLevelImmediate(worldId);
}

function showSecretModal(secretId) {
  const t = getDict(currentLang);
  const base = ARTIFACT_META.find((a) => a.id === secretId) || ARTIFACT_META[4];
  const loc = (t.artifacts && t.artifacts[secretId]) || base;
  if (engine) engine.clear_input();
  document.getElementById('secret-img').src = base.img;
  document.getElementById('secret-title').textContent = loc.name;
  document.getElementById('secret-lore').textContent = loc.lore;
  secretModal.classList.remove('hidden');
  modalOpenedAt = performance.now();
  paused = true;
}

function showYamlModal(kind) {
  const base = YAML_MODALS[kind];
  if (!base) return;
  const t = getDict(currentLang);
  const loc = (t.yaml && t.yaml[kind]) || base;
  if (engine) engine.clear_input();
  document.getElementById('yaml-title').textContent = loc.title;
  document.getElementById('yaml-badge').textContent = loc.badge;
  document.getElementById('yaml-explain').textContent = loc.explain;
  document.getElementById('yaml-cmd').textContent = base.cmd;
  document.getElementById('yaml-diff').innerHTML = base.diffLines
    .map((line) => {
      if (line.startsWith('-')) return `<span class="diff-del">${line}</span>`;
      if (line.startsWith('+')) return `<span class="diff-add">${line}</span>`;
      return `<span>${line}\n</span>`;
    })
    .join('');

  const yamlPodDiag = document.getElementById('yaml-pod-diagram');
  yamlPodDiag.classList.remove('focus-config', 'focus-secret');
  if (kind === 'crashloop_env') {
    yamlPodDiag.classList.remove('hidden');
    yamlPodDiag.classList.add('focus-config');
  } else if (kind === 'secret_key') {
    yamlPodDiag.classList.remove('hidden');
    yamlPodDiag.classList.add('focus-secret');
  } else {
    yamlPodDiag.classList.add('hidden');
  }

  yamlModal.classList.remove('hidden');
  modalOpenedAt = performance.now();
  paused = true;
}

function showBriefing(worldId) {
  const base = STAGE_BRIEFINGS[worldId];
  if (!base) return;
  const t = getDict(currentLang);
  const loc = (t.briefings && t.briefings[worldId]) || base;
  if (engine) engine.clear_input();
  document.getElementById('briefing-bg').src = base.bg;
  document.getElementById('briefing-badge').textContent = loc.badge;
  document.getElementById('briefing-title').textContent = loc.title;
  document.getElementById('briefing-funny').textContent = loc.funny;
  document.getElementById('briefing-k8s').textContent = loc.k8s;
  document.getElementById('briefing-mission').textContent = loc.mission;
  document
    .getElementById('briefing-pod-diagram')
    .classList.toggle('hidden', worldId !== 'pod-springs');
  document
    .getElementById('briefing-deploy-diagram')
    .classList.toggle('hidden', worldId !== 'deployment-speedway');
  briefingModal.classList.remove('hidden');
  modalOpenedAt = performance.now();
  paused = true;
}

function launchLevelImmediate(worldId) {
  if (!engine) return;
  try {
    engine.load_level(worldId);
  } catch (err) {
    console.error('Failed to load level:', worldId, err);
    return;
  }
  currentLevelId = worldId;
  if (WORLDS.includes(worldId) || worldId === 'rancher-frontier') {
    lastWorldId = worldId;
  }
  inCanvas = true;
  paused = false;
  pendingReturnToPlaza = false;
  mapModal.classList.add('hidden');
  museumModal.classList.add('hidden');
  dialogueBox.classList.add('hidden');
  tooltipBanner.classList.add('hidden');
  rancherZoomFrame.classList.add('hidden');
  titleScreen.classList.add('hidden');
  gameScreen.classList.remove('hidden');
  btnBackPlaza.classList.remove('hidden');
  btnRestart.classList.remove('hidden');
  // Render initial frame behind modal, then open the stage briefing modal
  engine.tick(0);
  showBriefing(worldId);
  lastTime = performance.now();
}

function launchFinaleWithZoom() {
  mapModal.classList.add('hidden');
  paused = true;
  rancherZoomFrame.classList.remove('hidden');
  setTimeout(() => {
    launchLevelImmediate('rancher-frontier');
  }, 2600);
}

function toggleMapModal() {
  const opening = mapModal.classList.contains('hidden');
  if (opening) {
    refreshHubUI();
    mapModal.classList.remove('hidden');
    paused = true;
  } else {
    mapModal.classList.add('hidden');
    paused = false;
  }
}

function openMuseum() {
  const t = getDict(currentLang);
  museumGrid.innerHTML = ARTIFACT_META.map((art) => {
    const unlocked = progress.artifacts.has(art.id);
    const loc = (t.artifacts && t.artifacts[art.id]) || art;
    return `
      <div class="artifact-card ${unlocked ? 'unlocked' : ''}">
        <div class="artifact-row">
          <img src="${art.img}" alt="${loc.name}" class="artifact-icon" />
          <div>
            <strong>${unlocked ? loc.name : t.lockedArtifact}</strong><br />
            <small>${loc.world}</small>
          </div>
        </div>
        <small>${unlocked ? loc.lore : t.lockedLore}</small>
      </div>
    `;
  }).join('');
  museumModal.classList.remove('hidden');
  paused = true;
}

function toggleMute() {
  const t = getDict(currentLang);
  muted = !muted;
  if (engine) engine.set_muted(muted);
  document.getElementById('btn-mute').textContent = muted ? t.soundOff : t.soundOn;
}

function syncCanvasResolution() {
  if (!engine) return;
  const canvas = document.getElementById('game-canvas');
  const dpr = Math.min(window.devicePixelRatio || 1, 3);
  const w = Math.max(1920, Math.round((canvas.clientWidth || 960) * dpr));
  const h = Math.round((w * 9) / 16);
  engine.set_canvas_pixels(Math.min(3840, w), Math.min(2160, h));
}

async function boot() {
  // Populate language selectors on Title Screen and Game Topbar
  [document.getElementById('lang-select-title'), document.getElementById('lang-select-hud')].forEach(
    (sel) => {
      if (!sel) return;
      sel.innerHTML = LANGUAGES.map((l) => `<option value="${l.code}">${l.label}</option>`).join('');
      sel.addEventListener('change', (e) => applyLanguage(e.target.value));
    }
  );
  applyLanguage(currentLang);

  await init();
  engine = new GameEngine('game-canvas');
  registerAllAssets(engine);
  syncEngineProgress();
  syncCanvasResolution();
  window.addEventListener('resize', syncCanvasResolution);

  document.getElementById('btn-enter-plaza').addEventListener('click', () => showPlaza(''));
  document.getElementById('btn-start-stage').addEventListener('click', () => {
    briefingModal.classList.add('hidden');
    paused = false;
    lastTime = performance.now();
  });
  btnBackPlaza.addEventListener('click', () => showPlaza(lastWorldId));
  btnRestart.addEventListener('click', () => {
    if (engine) engine.restart_level();
  });
  document.getElementById('btn-mute').addEventListener('click', toggleMute);

  document.getElementById('btn-map').addEventListener('click', toggleMapModal);
  document.getElementById('btn-close-map').addEventListener('click', () => {
    mapModal.classList.add('hidden');
    paused = false;
  });

  document.getElementById('btn-museum').addEventListener('click', openMuseum);
  document.getElementById('btn-close-museum').addEventListener('click', () => {
    museumModal.classList.add('hidden');
    paused = false;
  });

  document.getElementById('btn-reset').addEventListener('click', () => {
    localStorage.removeItem(STORAGE_KEY);
    progress = { completed: new Set(), artifacts: new Set(), finaleVictory: false, coins: 0, score: 0 };
    demoMode = false;
    lastWorldId = '';
    currentLevelId = 'control-plane-plaza';
    inCanvas = false;
    paused = false;
    pendingReturnToPlaza = false;
    if (engine) {
      engine.clear_input();
      engine.set_completed_worlds('');
      engine.set_saved_stats(0, 0);
      engine.load_plaza('');
    }
    document.getElementById('btn-demo-mode').textContent = getDict(currentLang).demoOff;
    mapModal.classList.add('hidden');
    museumModal.classList.add('hidden');
    briefingModal.classList.add('hidden');
    yamlModal.classList.add('hidden');
    secretModal.classList.add('hidden');
    victoryModal.classList.add('hidden');
    dialogueBox.classList.add('hidden');
    gameScreen.classList.add('hidden');
    titleScreen.classList.remove('hidden');
    refreshHubUI();
  });

  document.getElementById('btn-demo-mode').addEventListener('click', () => {
    demoMode = !demoMode;
    const t = getDict(currentLang);
    if (demoMode) {
      WORLDS.forEach((w) => progress.completed.add(w));
      ARTIFACT_META.forEach((a) => progress.artifacts.add(a.id));
      document.getElementById('btn-demo-mode').textContent = t.demoOn;
    } else {
      progress = loadProgress();
      document.getElementById('btn-demo-mode').textContent = t.demoOff;
    }
    saveProgress();
    refreshHubUI();
  });

  document.getElementById('btn-launch-finale').addEventListener('click', launchFinaleWithZoom);
  document.getElementById('btn-victory-plaza').addEventListener('click', () => {
    victoryModal.classList.add('hidden');
    showPlaza('rancher-frontier');
  });

  document.querySelectorAll('.world-card').forEach((btn) => {
    btn.addEventListener('click', () => startWorld(btn.dataset.world));
  });

  function toggleTopbar() {
    const collapsed = gameTopbar.classList.toggle('hidden');
    gameScreen.classList.toggle('topbar-collapsed', collapsed);
    const label = getDict(currentLang).menuBtn;
    btnToggleTopbar.innerHTML = collapsed ? `&#9660; ${label} [Tab]` : `&#9650; ${label} [Tab]`;
    syncCanvasResolution();
  }
  btnToggleTopbar.addEventListener('click', toggleTopbar);

  document.getElementById('btn-close-yaml').addEventListener('click', () => {
    yamlModal.classList.add('hidden');
    paused = false;
    lastTime = performance.now();
  });

  document.getElementById('btn-close-secret').addEventListener('click', () => {
    secretModal.classList.add('hidden');
    paused = false;
    lastTime = performance.now();
  });

  document.getElementById('dialogue-close').addEventListener('click', () => {
    dialogueBox.classList.add('hidden');
    paused = false;
    if (pendingReturnToPlaza) {
      pendingReturnToPlaza = false;
      showPlaza(lastWorldId);
    }
  });

  window.addEventListener('keydown', (e) => {
    if (['Space', 'ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight'].includes(e.code)) {
      e.preventDefault();
    }
    if (!inCanvas) {
      if (e.code === 'Space' || e.code === 'Enter') {
        showPlaza('');
      }
      return;
    }

    if (!secretModal.classList.contains('hidden')) {
      if (performance.now() - modalOpenedAt > 350 && (e.code === 'Enter' || e.code === 'Escape')) {
        secretModal.classList.add('hidden');
        paused = false;
        lastTime = performance.now();
      }
      return;
    }

    if (!yamlModal.classList.contains('hidden')) {
      if (performance.now() - modalOpenedAt > 350 && (e.code === 'Enter' || e.code === 'Escape')) {
        yamlModal.classList.add('hidden');
        paused = false;
        lastTime = performance.now();
      }
      return;
    }

    if (!briefingModal.classList.contains('hidden')) {
      if (performance.now() - modalOpenedAt > 350 && e.code === 'Enter') {
        briefingModal.classList.add('hidden');
        paused = false;
        lastTime = performance.now();
      } else if (e.code === 'Escape') {
        briefingModal.classList.add('hidden');
        showPlaza(lastWorldId);
      }
      return;
    }

    if (!dialogueBox.classList.contains('hidden')) {
      if (performance.now() - modalOpenedAt > 350 && e.code === 'Enter') {
        document.getElementById('dialogue-close').click();
      }
      return;
    }

    if (e.code === 'Tab') {
      e.preventDefault();
      toggleTopbar();
      return;
    }

    if (e.code === 'KeyM') {
      toggleMapModal();
      return;
    }
    if (e.code === 'Escape') {
      if (!mapModal.classList.contains('hidden')) {
        mapModal.classList.add('hidden');
        paused = false;
      } else if (!museumModal.classList.contains('hidden')) {
        museumModal.classList.add('hidden');
        paused = false;
      } else if (currentLevelId !== 'control-plane-plaza') {
        showPlaza(lastWorldId);
      }
      return;
    }
    if (!paused && engine) {
      engine.on_key_down(e.code);
    }
  });

  window.addEventListener('keyup', (e) => {
    if (inCanvas && engine) {
      engine.on_key_up(e.code);
    }
  });

  requestAnimationFrame(loop);
}

function loop(now) {
  const dt = now - lastTime;
  lastTime = now;

  try {
    if (inCanvas && engine && !paused) {
      const ev = engine.tick(dt);
      if (ev) {
        currentLevelId = ev.level_id;
        hudLevel.textContent = ev.level_name || ev.level_id;
        hudAbility.textContent = translateRuntime(ev.active_ability, currentLang);

        if (ev.coins !== undefined && ev.score !== undefined) {
          if (ev.coins !== progress.coins || ev.score !== progress.score) {
            progress.coins = ev.coins;
            progress.score = ev.score;
            saveProgress();
          }
        }

        if (ev.boss_hp !== null && ev.boss_hp !== undefined) {
          hudBoss.classList.remove('hidden');
          hudBoss.textContent = `Traffic Spike HP: ${ev.boss_hp}/${ev.boss_max_hp}`;
        } else {
          hudBoss.classList.add('hidden');
        }

        if (ev.tooltip) {
          tooltipBanner.textContent = translateRuntime(ev.tooltip, currentLang);
          tooltipBanner.classList.remove('hidden');
        } else {
          tooltipBanner.classList.add('hidden');
        }

        if (ev.artifact_collected) {
          progress.artifacts.add(ev.artifact_collected);
          saveProgress();
          refreshHubUI();
        }

        if (ev.level_completed && WORLDS.includes(ev.level_id)) {
          progress.completed.add(ev.level_id);
          saveProgress();
          pendingReturnToPlaza = true;
        }

        if (ev.open_museum) {
          openMuseum();
        } else if (ev.secret_found) {
          showSecretModal(ev.secret_found);
        } else if (ev.yaml_modal) {
          showYamlModal(ev.yaml_modal);
        } else if (ev.enter_level) {
          startWorld(ev.enter_level);
        } else if (ev.is_victory) {
          progress.finaleVictory = true;
          saveProgress();
          engine.clear_input();
          paused = true;
          const t = getDict(currentLang);
          victoryStats.innerHTML = `
            <div><strong>${t.statScore}:</strong> ${progress.score} | <strong>${t.statCoins}:</strong> ${progress.coins}</div>
            <div><strong>${t.statComponents}:</strong> ${progress.completed.size}/4</div>
            <div><strong>${t.statArtifacts}:</strong> ${progress.artifacts.size}/${ARTIFACT_META.length}</div>
            <div><strong>${t.statConcepts}:</strong> Pods, ReplicaSets, Rolling Updates, Services, Ingress, PersistentVolumes, Secrets, etcd, Multi-Cluster Rancher</div>
          `;
          victoryModal.classList.remove('hidden');
        } else if (ev.dialogue) {
          engine.clear_input();
          dialogueSpeaker.textContent = ev.dialogue.speaker;
          dialogueText.textContent = translateRuntime(ev.dialogue.text, currentLang);
          const bulletsEl = document.getElementById('dialogue-bullets');
          const cmdEl = document.getElementById('dialogue-cmd');
          if (ev.dialogue.kind === 'takeaway') {
            dialogueBox.classList.add('takeaway-modal');
            const info = getTakeawayDetails(ev.level_id, currentLang);
            if (info) {
              bulletsEl.innerHTML = info.bullets.map((b) => `<li>${b}</li>`).join('');
              bulletsEl.classList.remove('hidden');
              cmdEl.textContent = info.cmd;
              cmdEl.classList.remove('hidden');
            } else {
              bulletsEl.classList.add('hidden');
              cmdEl.classList.add('hidden');
            }
          } else {
            dialogueBox.classList.remove('takeaway-modal');
            bulletsEl.classList.add('hidden');
            cmdEl.classList.add('hidden');
          }
          dialogueBox.classList.remove('hidden');
          modalOpenedAt = performance.now();
          paused = true;
        }
      }
    }
  } catch (err) {
    console.error('Game loop error:', err);
  } finally {
    requestAnimationFrame(loop);
  }
}

boot().catch((err) => console.error('Wasm boot failed:', err));
