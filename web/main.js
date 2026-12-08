import init, { GameEngine } from './pkg/clusters_playroom.js?v=story7';
import { renderDiagram } from './diagram.js?v=story7';
import { LANGUAGES, getSavedLang, saveLang, getDict, translateRuntime, getTakeawayDetails } from './i18n.js?v=story7';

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
    world: 'World 2: Subway of Replicas',
    img: 'assets/levels/artifact_borg_cube.png',
    lore: "A tribute to Google's Borg system—the spiritual ancestor of Kubernetes.",
  },
  {
    id: 'helm-wheel',
    name: "The Helm Ship's Wheel",
    world: 'World 3: Ingress 3000',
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
      'Wear the Gecko Suit (6s TTL) to cross Toxic Gas, catch app:latest or ENV:8080 for CrashLoop Pods, bump OOM Pods to 512Mi [F], grab the Secret Key, and unlock the Kubelet Gate!',
  },
  'deployment-speedway': {
    badge: 'WORLD 2 — REPLICASETS & ROLLOUTS',
    title: 'Subway of Replicas',
    bg: 'assets/levels/bg_world2_deployment_speedway.png?v=train1',
    funny:
      'The Traffic Gang hijacked the Subway of Replicas! Running one lone Pod is like sending one intern to hold back Black Friday.',
    k8s:
      'A Deployment declares desired replicas and a container template. The ReplicaSet keeps 3 self-healing Pods running together, and a Rolling Update swaps app:v1 to app:v2 with zero downtime.',
    mission:
      'Move 4-ways inside the train [WASD / Arrows] to dodge lane attacks, jump-stomp with [Space], and tune OOM Pods [F / Shift]! Step on the ReplicaSet Pad (replicas: 3) to deploy your self-healing Pod Squad, sync all 3 Pressure Plates, then install app:v2 to defeat the Traffic Overlord!',
  },
  'ingress-highway': {
    badge: 'WORLD 3 — TOP GEAR 3000: INGRESS ENDURO',
    title: 'Ingress 3000',
    bg: 'assets/levels/tg_horizon_sky.png?v=tg3k1',
    funny:
      'A courier chased a house built on wheels (Pod IP: 10.244.1.4)—every time it rolled away, he found only an empty pothole in the road!',
    k8s:
      'A Service (ClusterIP: 10.96.4.12) builds a Permanent Postbox so messages always find moving Pods. Then Ingress paints marked city lanes (/api and /web) so every request reaches the right Service.',
    mission:
      'Drive the Twin-Geeko Cabriolet [WASD/Arrows]! Pull close beside crazy Pod IPs & PULSE [F/Space] so Mechanic Geeko binds all 3 into ClusterIP, wire /api & /web Ingress Vans, then throw 3 Configs at the 502 Edge Proxy—dodge hazards (-20 HP on hit)!',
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
  pod_intro: {
    title: 'CHAPTER 1: Rescuing the Worker Nodes (Pods)',
    badge: 'ACT I — AFTER THE GREAT kubectl delete',
    story:
      'Right after the intern’s wipeout, the Worker Node containers rebooted naked and panicking—leaking purple Toxic Dependency Gas across Pod Springs!',
    k8s:
      'A Pod is the smallest deployable unit in Kubernetes: an ephemeral wrapper around your Container, ConfigMap, Secret, and Volume on a Worker Node (managed by Kubelet).',
    action:
      'Step into the Pod Station for the Gecko Suit (6s TTL) to cross Toxic Gas, stabilize OOM Pods [F], patch CrashLoop Pods, and unlock the Kubelet Gate to reach the Subway!',
    diffLines: [
      '  apiVersion: v1',
      '  kind: Pod',
      '  metadata: { name: geeko-worker }',
      '  spec:',
      '+   containers: [{ name: app, image: registry.suse.com/app:latest }]',
    ],
    cmd: '$ kubectl get pods -o wide',
  },
  oom: {
    title: 'ALERT: OOMKilled (Exit Code 137)!',
    badge: 'MEMORY LIMIT EXCEEDED',
    story:
      'Inside the Worker Node, api-worker woke up starving for memory and started lashing out at everything nearby!',
    k8s:
      'When a container exceeds resources.limits.memory, the Linux kernel OOM Killer terminates it with Exit Code 137 (OOMKilled). Raising limits too far past the Node’s capacity leaves the Pod stuck in Pending.',
    action:
      'Shoot +32Mi RAM Bolts [F / Shift] until the Pod reaches 512Mi Running ✓—careful on Pod #2 (cache-heavy) not to over-allocate into Pending!',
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
    badge: 'BROKEN CONTAINER IMAGE',
    story:
      'Ahead on the toxic island, checkout-api keeps booting, crashing, and restarting in an endless loop!',
    k8s:
      'CrashLoopBackOff means the Pod’s container crashes immediately on startup (here due to a buggy image tag v1-buggy), so Kubelet waits longer between each restart.',
    action:
      'Wear the Gecko Suit, catch the floating app:latest Container Image orb, and bring it to checkout-api (touching a CrashLoop Pod empty-handed drains -45 HP!).',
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
    badge: 'DECOUPLED CONFIGURATION',
    story:
      'On the next Node Island, auth-worker refuses to start because its startup config got wiped during the kubectl delete!',
    k8s:
      'A ConfigMap stores non-sensitive settings (like PORT=8080 or URLs) separately from the container image, so you can fix config without rebuilding the app.',
    action:
      'Grab the moving ENV: PORT=8080 ConfigMap chip and deliver it straight to auth-worker to turn it green Running ✓!',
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
    badge: 'SENSITIVE CREDENTIALS',
    story:
      'You recovered the Kubelet Door Key hidden inside the protected Pod Zone—the last lock before the Control Plane Subway!',
    k8s:
      'Unlike plain-text ConfigMaps, a Kubernetes Secret stores passwords, API tokens, and door keys protected in etcd and mounts them only into authorized Pods.',
    action:
      'Carry the Secret Key right to the Metal Kubelet Gate (make sure OOM Pods are at 512Mi) to unlock the path to Chapter 2!',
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
  subway_oom: {
    title: 'CHAPTER 2: Friday Traffic Hits the Subway!',
    badge: 'ACT II — CAR 1: OOMKILLED UNDER LOAD',
    story:
      'Your Worker Nodes from Pod Springs are back online—just as Friday peak traffic slams into the Control Plane subway and hijacks Car 1!',
    k8s:
      'Even healthy Pods crash with OOMKilled (Exit 137) under real traffic spikes when resources.limits.memory is set too tight (384Mi).',
    action:
      'Move in all 4 directions across the train aisle [WASD/Arrows], jump-stomp [Space] (+64Mi), or fire +32Mi RAM Bolts [F] until every gang Pod reaches 512Mi Running ✓!',
    diffLines: [
      '  resources:',
      '    limits:',
      '-     memory: "384Mi"   # OOMKilled under traffic surge!',
      '+     memory: "512Mi"   # Stabilized -> Running ✓',
    ],
    cmd: '$ kubectl patch pod surge-guard -p \'{"spec":{"containers":[{"name":"app","resources":{"limits":{"memory":"512Mi"}}}]}}\'',
  },
  subway_replicaset: {
    title: 'CONCEPT: ReplicaSet (replicas: 3) & Pod Squad!',
    badge: 'SELF-HEALING WORKLOADS',
    story:
      'Car 1 is clear, but one lone Pod cannot hold off the Traffic Gang waiting in Car 2 and the driver’s cab ahead!',
    k8s:
      'A Deployment declares desired replicas: 3. Its ReplicaSet constantly watches live Pods—if any Pod is crushed, it automatically launches a replacement clone.',
    action:
      'Step on the glowing ReplicaSet Pad ahead to deploy 2 self-healing Pod Crewmates beside you, clear Car 2, and keep moving toward the bulkhead plates!',
    diffLines: [
      'kind: Deployment',
      'spec:',
      '- replicas: 1   # Single Pod overwhelmed!',
      '+ replicas: 3   # ReplicaSet keeps 3 Pods alive & shooting!',
    ],
    cmd: '$ kubectl scale deployment/subway-web --replicas=3',
  },
  subway_plates: {
    title: 'CONCEPT: Horizontal Scaling (3 Endpoints)!',
    badge: 'WHY 1 POD CANNOT COVER 3 PLATES',
    story:
      'The bulkhead door to the driver’s cab is locked by 3 simultaneous floor switches across the train aisle!',
    k8s:
      'Horizontal scaling adds more Pod replicas instead of just making one Pod bigger, letting multiple Pods handle concurrent traffic and survive single-Pod failures.',
    action:
      'With replicas: 3 active, stand on one Pressure Plate while your 2 ReplicaSet Pods automatically lock the other two plates at the exact same time!',
    diffLines: [
      '  # Horizontal Pod Scaling:',
      '- replicas: 1   # Only covers 1/3 plates -> door locked!',
      '+ replicas: 3   # Covers 3/3 plates concurrently -> 200 OK!',
    ],
    cmd: '$ kubectl get rs -l app=subway-web   # DESIRED: 3, CURRENT: 3, READY: 3',
  },
  subway_rolling: {
    title: 'ACT II CLIMAX: Upgrade to app:v2 & Stop the Overlord!',
    badge: 'REPLICA SELF-HEAL + ROLLING UPDATE',
    story:
      'In the final subway car, the Traffic Overlord hunts and crushes your Pods while your ReplicaSet tirelessly heals them back to 3/3—readying them for the External Highway!',
    k8s:
      'A Rolling Update replaces app:v1 with app:v2 one Pod at a time (maxUnavailable: 0), so your service never goes offline while gaining new capabilities.',
    action:
      'Grab the app:v2 cartridge above and slam it into the Engine Template to shatter the Overlord’s 426 shield, drop him below 6 HP, and pull the Emergency Brake [E]!',
    diffLines: [
      '  spec:',
      '    replicas: 3          # Self-heals crushed Pods (2/3 -> 3/3)',
      '  template:',
      '-   image: app:v1        # Blocked by 426 shield',
      '+   image: app:v2        # Pierces Overlord armor!',
    ],
    cmd: '$ kubectl get pods -w   # Watch ReplicaSet self-heal in real time',
  },
  rollout: {
    title: 'Rolling Update (app:v1 -> app:v2)!',
    badge: 'ZERO-DOWNTIME DEPLOYMENT',
    story:
      'You plugged app:v2 into the train’s Engine Template—green upgrade waves are rolling across all 3 Pods without stopping the train!',
    k8s:
      'Kubernetes spins up a new v2 ReplicaSet while scaling down the v1 ReplicaSet gradually (maxSurge: 1, maxUnavailable: 0), keeping traffic served 100% of the time.',
    action:
      'Blast the Traffic Overlord with your upgraded v2 blasters until he drops below 6 HP, then pull the Emergency Brake [E] (or finish him) to open the Control Plane cab!',
    diffLines: [
      'spec:',
      '  replicas: 3',
      '  strategy:',
      '    rollingUpdate:',
      '      maxSurge: 1',
      '      maxUnavailable: 0',
      '  template:',
      '-   image: registry.suse.com/app:v1',
      '+   image: registry.suse.com/app:v2',
    ],
    cmd: '$ kubectl set image deployment/subway-web app=app:v2 && kubectl rollout status deploy/subway-web',
  },
  ingress_service: {
    title: 'CHAPTER 3: Houses on Wheels -> Service (ClusterIP)',
    badge: 'ACT III — BINDING THE 3 SUBWAY PODS TO ONE IP',
    story:
      'The 3 v2 Pods you saved in the Subway are finally running—but out on the External Highway, every restart moves a Pod like a house on wheels to a brand-new IP (10.244.1.4 -> .1.9 -> .2.7), leaving potholes behind!',
    k8s:
      'Because Pod IPs are temporary, a Kubernetes Service (ClusterIP: 10.96.4.12) creates one permanent virtual IP + DNS name, while kube-proxy routes traffic to whichever Pods are alive.',
    action:
      'Steer the Twin-Geeko Cabriolet [WASD/Arrows], dodge cones & holes (-20 HP), pull alongside all 3 swerving Pod cars, and PULSE [F/Space] so Mechanic Geeko binds them to ClusterIP!',
    diffLines: [
      '  kind: Service',
      '  metadata: { name: highway-web }',
      '  spec:',
      '    type: ClusterIP       # Permanent IP: 10.96.4.12',
      '    selector:',
      '+     app: highway-web  # kube-proxy tracks live Pod IPs!',
    ],
    cmd: '$ kubectl expose deployment/highway-web --port=80 --target-port=8080',
  },
  ingress_routing: {
    title: 'ACT III (CONT.): Marked City Lanes -> Ingress (L7)',
    badge: 'ROUTING /api & /web TO YOUR CLUSTERIP',
    story:
      'With ClusterIP (10.96.4.12) bound, external users reach the highway gate—but /web storefront requests and /api calls are piling up in the same lane!',
    k8s:
      'A ClusterIP Service works at Layer 4 (IP + port) and cannot read HTTP URLs. An Ingress operates at Layer 7 to inspect paths and route /api to api-svc and /web to web-svc.',
    action:
      'Pull alongside both the Ingress /api Van and Ingress /web Van and PULSE [F/Space] with Mechanic Geeko’s wrench to wire both Layer-7 routes!',
    diffLines: [
      '  kind: Ingress',
      '  spec:',
      '    rules:',
      '    - http:',
      '        paths:',
      '+       - path: /api -> backend: api-svc:8080',
      '+       - path: /web -> backend: web-svc:80',
    ],
    cmd: '$ kubectl get ingress highway-ingress',
  },
  ingress_boss: {
    title: 'ACT III FINALE: The Broken 502 Edge Proxy!',
    badge: 'FINAL STEP — THROW 3 CONFIGS TO RESTORE 200 OK',
    story:
      'Right before the Finish Arch, the Edge Proxy itself is jammed and furious—spitting "502 Bad Gateway" because Friday’s kubectl delete wiped its port, TLS cert, and route rules!',
    k8s:
      'A 502 Bad Gateway at an Ingress Edge Proxy happens when upstream service ports mismatch, TLS certificates expire, or ingress path rules are corrupted.',
    action:
      'Grab each Config Pickup on the road (PORT 8080, TLS 443, ROUTE /api), line up behind the dodging Proxy, and press [F/Space] so Mechanic Geeko THROWS it! Land all 3 for 200 OK!',
    diffLines: [
      '  # Throw these 3 Configs to fix 502 Bad Gateway:',
      '+ 1. PORT 8080   -> backend.service.port: 8080',
      '+ 2. TLS 443     -> tls: [{ secretName: valid-tls-443 }]',
      '+ 3. ROUTE /api  -> pathType: Prefix -> 200 OK (Happy!)',
    ],
    cmd: '$ kubectl describe ingress highway-ingress && curl -I https://highway.suse.dev',
  },
  boss_cfg_port: {
    title: 'CONFIG 1/3: Fix backend.service.port (80 -> 8080)!',
    badge: 'WHY 502 UPSTREAM REFUSED HAPPENS',
    story:
      'You scooped up the PORT 8080 config off the asphalt—time to fix the Edge Proxy’s port mismatch!',
    k8s:
      'Right now the Edge Proxy forwards requests to port 80, while your Pod container actually listens on port 8080—causing an immediate "502 Bad Gateway (Connection Refused)".',
    action:
      'Aim the Cabriolet behind the Boss (he tries to swerve!) and press [F/Space] to throw PORT 8080! If you miss, it respawns shortly.',
    diffLines: [
      '  backend:',
      '    service:',
      '      name: api-svc',
      '-     port: { number: 80 }     # Wrong port -> 502!',
      '+     port: { number: 8080 }   # Matches Pod containerPort!',
    ],
    cmd: '$ kubectl patch ingress highway-ingress --type=json -p \'[...]\'',
  },
  boss_cfg_tls: {
    title: 'CONFIG 2/3: Renew TLS 443 Secret Certificate!',
    badge: 'HTTPS TERMINATION AT INGRESS',
    story:
      'You grabbed the TLS 443 Secret certificate—browsers are still rejecting HTTPS connections until the Proxy gets it!',
    k8s:
      'An Ingress terminates HTTPS at the cluster edge using a Kubernetes TLS Secret (tls.crt + tls.key). When that Secret expires, every TLS handshake fails.',
    action:
      'Line up behind the Edge Proxy and press [F/Space] so Mechanic Geeko throws the valid TLS 443 Secret!',
    diffLines: [
      '  tls:',
      '  - hosts: [highway.suse.dev]',
      '-   secretName: expired-cert     # TLS Handshake Failed!',
      '+   secretName: valid-tls-443    # Encrypted HTTPS OK!',
    ],
    cmd: '$ kubectl create secret tls valid-tls-443 --cert=tls.crt --key=tls.key',
  },
  boss_cfg_route: {
    title: 'CONFIG 3/3: Flush Corrupt Route (pathType: Prefix)!',
    badge: 'FINAL FIX -> 200 OK HAPPY PROXY',
    story:
      'Last piece on the highway: you grabbed ROUTE /api! One clean throw will clear the Edge Proxy’s corrupt routing table for good!',
    k8s:
      'Ingress rules use pathType: Prefix (or Exact) to map incoming URLs cleanly to backend Services without redirect loops or 404/502 errors.',
    action:
      'Aim behind the Boss and press [F/Space] to land ROUTE /api—turning the Proxy Happy (200 OK) and opening the Finish Arch!',
    diffLines: [
      '  paths:',
      '- - path: /broken    # Loops & drops traffic!',
      '+ - path: /api',
      '+   pathType: Prefix # Cleanly routes -> 200 OK!',
    ],
    cmd: '$ kubectl apply -f ingress.yaml && curl -I https://highway.suse.dev/api',
  },
  caverns_pv: {
    title: 'CHAPTER 4: Ephemeral Pod vs PersistentVolume (PV)!',
    badge: 'ACT IV — STORE DATA OUTSIDE THE POD',
    story:
      'The network is humming again, but deep inside Persistent Caverns our cluster’s saved data and memory (etcd) are still at risk from Pod crashes!',
    k8s:
      'Storage inside an ephemeral Pod (like emptyDir) vanishes the moment the Pod dies. A PersistentVolume (PV) bound by a PVC keeps data safe outside the Pod lifecycle.',
    action:
      'Grab each Data Key and store it inside a cable-bolted PV Chest [E] so it survives restarts, then unlock the deep vault!',
    diffLines: [
      '  volumes:',
      '  - name: cavern-data',
      '-   emptyDir: {}                # Wiped when Pod dies!',
      '+   persistentVolumeClaim:',
      '+     claimName: cavern-pvc     # Survives Pod restarts!',
    ],
    cmd: '$ kubectl get pv,pvc',
  },
  caverns_secret: {
    title: 'CONCEPT: Kubernetes Secret & etcd Vault!',
    badge: 'ENCRYPTED CREDENTIALS',
    story:
      'You passed a ConfigMap billboard glowing in plain text (THEME=DARK)—if someone put vault keys there, anyone could read them!',
    k8s:
      'ConfigMaps are for non-sensitive settings; Secrets protect tokens and keys inside etcd (the distributed key-value database storing the entire cluster’s state).',
    action:
      'Grab the purple Secret Keycard ahead to power down the Laser Gate, secure Data Key #2 in its PV Chest [E], and unlock the etcd Vault!',
    diffLines: [
      '  kind: Secret',
      '  type: Opaque',
      '  data:',
      '+   vault-token: czNjcjN0LXRva2Vu   # Protected in etcd!',
    ],
    cmd: '$ kubectl create secret generic vault-auth --from-literal=token=*****',
  },
  rancher_hpa: {
    title: 'FINALE: Multi-Cluster Rancher & HPA Auto-Scaling!',
    badge: 'REAL K8S: HORIZONTAL POD AUTOSCALER',
    story:
      'You restored Production-US—but zooming out, Rancher shows The Traffic Spike slamming On-Prem, Cloud AWS, and Edge IoT all at once before Monday standup!',
    k8s:
      'Rancher unifies multi-cluster Kubernetes management across datacenters, cloud, and edge. HorizontalPodAutoscaler (HPA) automatically scales Pods out (1 -> 5) under CPU/traffic spikes.',
    action:
      'Pilot the Rancher Mech across the 3 cluster islands, dodge red spike bolts, and press [E] (or stomp) 5× on the red-targeted Auto-Scale Button to fire SUSE-green HPA Counter-Beams!',
    diffLines: [
      '  kind: HorizontalPodAutoscaler',
      '  spec:',
      '    minReplicas: 1',
      '+   maxReplicas: 5   # Scales Pods automatically under traffic!',
    ],
    cmd: '$ kubectl autoscale deployment/frontier --min=1 --max=5 --cpu-percent=70',
  },
};

const GAME_IMAGES = {
  geeko_sheet: 'assets/characters/geeko_sheet.png',
  geeko_portrait: 'assets/characters/geeko_portrait.png',
  enemies_sheet: 'assets/characters/enemies_sheet.png',
  npcs_sheet: 'assets/characters/npcs_sheet.png',
  boss_traffic_spike: 'assets/characters/boss_traffic_spike.png',
  boss_traffic_overlord: 'assets/characters/boss_traffic_overlord.png?v=astra2',
  bg_plaza: 'assets/levels/bg_plaza.png',
  bg_plaza_topdown: 'assets/levels/bg_plaza_topdown.png?v=lobby1',
  bg_world1_pod_springs: 'assets/levels/bg_world1_pod_springs.png',
  bg_world2_deployment_speedway: 'assets/levels/bg_world2_deployment_speedway.png?v=train1',
  bg_world3_ingress_highway: 'assets/levels/bg_world3_ingress_highway.png',
  bg_world4_persistent_caverns: 'assets/levels/bg_world4_persistent_caverns.png',
  bg_world5_rancher_frontier: 'assets/levels/bg_world5_rancher_frontier.png',
  portal_pod_springs: 'assets/portals/portal_pod_springs.png?v=lobby1',
  portal_deployment_speedway: 'assets/portals/portal_deployment_speedway.png?v=lobby1',
  portal_ingress_highway: 'assets/portals/portal_ingress_highway.png?v=lobby1',
  portal_persistent_caverns: 'assets/portals/portal_persistent_caverns.png?v=lobby1',
  portal_rancher_frontier: 'assets/portals/portal_rancher_frontier.png?v=lobby1',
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
  spring_jumper: 'assets/effects/spring_jumper.png?v=astra2',
  replicaset_pad: 'assets/effects/replicaset_pad.png?v=astra2',
  pressure_plate_idle: 'assets/effects/pressure_plate_idle.png?v=astra2',
  pressure_plate_on: 'assets/effects/pressure_plate_on.png?v=astra2',
  crate_coin: 'assets/effects/crate_coin.png?v=astra2',
  crate_heal: 'assets/effects/crate_heal.png?v=astra2',
  engine_template_idle: 'assets/effects/engine_template_idle.png?v=astra2',
  engine_template_v2: 'assets/effects/engine_template_v2.png?v=astra2',
  bridge_switch: 'assets/effects/bridge_switch.png?v=astra2',
  laser_gate_red: 'assets/effects/laser_gate_red.png?v=astra2',
  badge_api: 'assets/effects/badge_api.png?v=w3astra1',
  badge_web: 'assets/effects/badge_web.png?v=w3astra1',
  ingress_gate: 'assets/effects/ingress_gate.png?v=w3astra1',
  shifting_pod_node: 'assets/effects/shifting_pod_node.png?v=w3astra1',
  tg_cabriolet_sheet: 'assets/characters/tg_cabriolet_sheet.png?v=tg3k6',
  tg_enemy_cars: 'assets/characters/tg_enemy_cars.png?v=tg3k1',
  tg_horizon_sky: 'assets/levels/tg_horizon_sky.png?v=tg3k1',
  tg_hazards_sheet: 'assets/effects/tg_hazards_sheet.png?v=tg3k1',
  hp_oil_tank: 'assets/effects/hp_oil_tank.png?v=tg3k5',
  tiles_world: 'assets/levels/tiles_world.png',
  pod_healthy: 'assets/characters/pod_healthy.png',
  pod_sheet: 'assets/characters/pod_sheet.png',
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
  if (t.yamlLabels) {
    document.getElementById('yaml-label-story').textContent = t.yamlLabels.story;
    document.getElementById('yaml-label-k8s').textContent = t.yamlLabels.k8s;
    document.getElementById('yaml-label-action').textContent = t.yamlLabels.action;
  }
  if (t.yamlStorageDiag) {
    document.getElementById('stor-diag-title').textContent = t.yamlStorageDiag.title;
    document.getElementById('stor-pod-tag').textContent = t.yamlStorageDiag.podTag;
    document.getElementById('stor-pod-title').textContent = t.yamlStorageDiag.podTitle;
    document.getElementById('stor-pod-sub').textContent = t.yamlStorageDiag.podSub;
    document.getElementById('stor-pv-title').textContent = t.yamlStorageDiag.pvTitle;
    document.getElementById('stor-pv-sub').textContent = t.yamlStorageDiag.pvSub;
    document.getElementById('stor-sec-title').textContent = t.yamlStorageDiag.secTitle;
    document.getElementById('stor-sec-sub').textContent = t.yamlStorageDiag.secSub;
    document.getElementById('stor-etcd-title').textContent = t.yamlStorageDiag.etcdTitle;
    document.getElementById('stor-etcd-sub').textContent = t.yamlStorageDiag.etcdSub;
  }
  if (t.yamlRancherDiag) {
    document.getElementById('ran-diag-title').textContent = t.yamlRancherDiag.title;
    document.getElementById('ran-mgr-title').textContent = t.yamlRancherDiag.mgrTitle;
    document.getElementById('ran-mgr-sub').textContent = t.yamlRancherDiag.mgrSub;
  }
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
  if (t.yamlDeployDiag) {
    document.getElementById('yaml-dd-title').textContent = t.yamlDeployDiag.title;
    document.getElementById('yaml-dd-deploy-sub').textContent = t.yamlDeployDiag.deploySub;
    document.getElementById('yaml-dd-heal').textContent = t.yamlDeployDiag.heal;
    document.getElementById('yaml-dd-rs-sub').textContent = t.yamlDeployDiag.rsSub;
    document.getElementById('yaml-dd-run-1').textContent = t.yamlDeployDiag.running;
    document.getElementById('yaml-dd-run-2').textContent = t.yamlDeployDiag.running;
    document.getElementById('yaml-dd-selfheal').textContent = t.yamlDeployDiag.selfHeal;
    document.getElementById('yaml-dd-synced').textContent = t.yamlDeployDiag.synced;
  }
  if (t.yamlIngressDiag) {
    document.getElementById('ing-diag-title').textContent = t.yamlIngressDiag.title;
    document.getElementById('ing-client-tag').textContent = t.yamlIngressDiag.clientTag;
    document.getElementById('ing-client-title').textContent = t.yamlIngressDiag.clientTitle;
    document.getElementById('ing-svc-sub').textContent = t.yamlIngressDiag.svcSub;
    document.getElementById('ing-pods-tag').textContent = t.yamlIngressDiag.podsTag;
    document.getElementById('ing-pods-sub').textContent = t.yamlIngressDiag.podsSub;
    document.getElementById('ing-boss-desc').innerHTML = t.yamlIngressDiag.bossDesc;
    document.getElementById('ing-fix-1').textContent = t.yamlIngressDiag.fix1;
    document.getElementById('ing-fix-2').textContent = t.yamlIngressDiag.fix2;
    document.getElementById('ing-fix-3').textContent = t.yamlIngressDiag.fix3;
  }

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
  document.getElementById('yaml-story').textContent = loc.story || base.story || loc.explain || '';
  document.getElementById('yaml-k8s').textContent = loc.k8s || base.k8s || '';
  document.getElementById('yaml-action').textContent = loc.action || base.action || '';
  document.getElementById('yaml-cmd').textContent = base.cmd;
  document.getElementById('yaml-diff').innerHTML = base.diffLines
    .map((line) => {
      if (line.startsWith('-')) return `<span class="diff-del">${line}</span>`;
      if (line.startsWith('+')) return `<span class="diff-add">${line}</span>`;
      return `<span>${line}\n</span>`;
    })
    .join('');

  const yamlPodDiag = document.getElementById('yaml-pod-diagram');
  const yamlDeployDiag = document.getElementById('yaml-deploy-diagram');
  const yamlIngressDiag = document.getElementById('yaml-ingress-diagram');
  const yamlStorageDiag = document.getElementById('yaml-storage-diagram');
  const yamlRancherDiag = document.getElementById('yaml-rancher-diagram');

  yamlPodDiag.classList.remove('focus-config', 'focus-secret');
  const showPod = ['pod_intro', 'oom', 'crashloop', 'crashloop_env', 'secret_key'].includes(kind);
  yamlPodDiag.classList.toggle('hidden', !showPod);
  if (kind === 'crashloop_env') {
    yamlPodDiag.classList.add('focus-config');
  } else if (kind === 'secret_key') {
    yamlPodDiag.classList.add('focus-secret');
  }

  if (yamlDeployDiag) {
    const showDeploy = [
      'subway_oom',
      'subway_replicaset',
      'subway_plates',
      'subway_rolling',
      'rollout',
    ].includes(kind);
    yamlDeployDiag.classList.toggle('hidden', !showDeploy);
  }
  if (yamlIngressDiag) {
    yamlIngressDiag.classList.remove('focus-service', 'focus-ingress', 'focus-boss');
    if (kind === 'ingress_service') {
      yamlIngressDiag.classList.remove('hidden');
      yamlIngressDiag.classList.add('focus-service');
    } else if (kind === 'ingress_routing') {
      yamlIngressDiag.classList.remove('hidden');
      yamlIngressDiag.classList.add('focus-ingress');
    } else if (
      kind === 'ingress_boss' ||
      kind === 'boss_cfg_port' ||
      kind === 'boss_cfg_tls' ||
      kind === 'boss_cfg_route'
    ) {
      yamlIngressDiag.classList.remove('hidden');
      yamlIngressDiag.classList.add('focus-boss');
    } else {
      yamlIngressDiag.classList.add('hidden');
    }
  }
  if (yamlStorageDiag) {
    yamlStorageDiag.classList.remove('focus-storage', 'focus-secret-vault');
    if (kind === 'caverns_pv') {
      yamlStorageDiag.classList.remove('hidden');
      yamlStorageDiag.classList.add('focus-storage');
    } else if (kind === 'caverns_secret') {
      yamlStorageDiag.classList.remove('hidden');
      yamlStorageDiag.classList.add('focus-secret-vault');
    } else {
      yamlStorageDiag.classList.add('hidden');
    }
  }
  if (yamlRancherDiag) {
    yamlRancherDiag.classList.toggle('hidden', kind !== 'rancher_hpa');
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
  // Render initial frame behind modal, then open the single unified stage YAML+Diagram modal
  const firstEvent = engine.tick(0);
  if (firstEvent && firstEvent.yaml_modal) {
    showYamlModal(firstEvent.yaml_modal);
  } else if (worldId === 'pod-springs') {
    showYamlModal('pod_intro');
  }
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

  await init({ module_or_path: './pkg/clusters_playroom_bg.wasm?v=story7' });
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
          const bossLabel =
            ev.level_id === 'deployment-speedway' ? 'Traffic Overlord HP' : 'Traffic Spike HP';
          hudBoss.textContent = `${bossLabel}: ${ev.boss_hp}/${ev.boss_max_hp}`;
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
          dialogueSpeaker.textContent = translateRuntime(ev.dialogue.speaker, currentLang);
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
