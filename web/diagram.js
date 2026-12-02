export function renderDiagram(svgEl, completed, onSelectWorld, t = {}) {
  const w1 = completed.has('pod-springs');
  const w2 = completed.has('deployment-speedway');
  const w3 = completed.has('ingress-highway');
  const w4 = completed.has('persistent-caverns');
  const offlineLabel = t.statusOffline || 'OFFLINE';
  const extTitle = t.diagExternal || 'EXTERNAL TRAFFIC';
  const cpTitle = t.diagControlPlane || 'CONTROL PLANE';
  const wnTitle = t.diagWorkerNodes || 'WORKER NODES';

  const green = '#30BA78';
  const blue = '#38BDF8';
  const purple = '#C084FC';
  const dim = '#64748B';

  const box = (x, y, w, h, title, sub, online, color, worldId) => `
    <g class="k8s-clickable" data-world="${worldId}" opacity="${online ? '1' : '0.34'}">
      <rect x="${x}" y="${y}" width="${w}" height="${h}" rx="8"
        fill="${online ? 'rgba(15, 23, 42, 0.92)' : 'rgba(15, 23, 42, 0.5)'}"
        stroke="${online ? color : dim}"
        stroke-width="${online ? '2.2' : '1.5'}"
        ${online ? '' : 'stroke-dasharray="5 4"'} />
      <text x="${x + w / 2}" y="${y + 22}" text-anchor="middle" fill="${online ? '#F8FAFC' : '#94A3B8'}" font-size="12" font-weight="bold">${title}</text>
      <text x="${x + w / 2}" y="${y + 39}" text-anchor="middle" fill="${online ? color : '#64748B'}" font-size="10">${online ? sub : offlineLabel}</text>
    </g>
  `;

  // Animated data flow arrow + optional moving packet
  const flowArrow = (pathId, d, active, color, withPacket = false) => `
    <path id="${pathId}" d="${d}" fill="none"
      stroke="${active ? color : '#334155'}"
      stroke-width="${active ? '2.5' : '1.4'}"
      ${active ? 'class="k8s-flow"' : 'stroke-dasharray="4 4"'}
      opacity="${active ? '0.95' : '0.3'}" />
    ${
      active && withPacket
        ? `<circle r="4" fill="${color}">
             <animateMotion dur="2.2s" repeatCount="indefinite">
               <mpath href="#${pathId}" />
             </animateMotion>
           </circle>`
        : ''
    }
  `;

  svgEl.innerHTML = `
    <defs>
      <filter id="glow"><feGaussianBlur stdDeviation="2.5" result="blur"/><feMerge><feMergeNode in="blur"/><feMergeNode in="SourceGraphic"/></feMerge></filter>
    </defs>

    <!-- Column Headers -->
    <text x="115" y="22" text-anchor="middle" fill="#94A3B8" font-size="11" font-weight="bold">${extTitle}</text>
    <text x="415" y="22" text-anchor="middle" fill="#94A3B8" font-size="11" font-weight="bold">${cpTitle}</text>
    <text x="760" y="22" text-anchor="middle" fill="#94A3B8" font-size="11" font-weight="bold">${wnTitle}</text>

    <!-- Control Plane Frame -->
    <rect x="265" y="34" width="300" height="210" rx="12" fill="rgba(0,117,168,0.08)" stroke="${w2 ? blue : '#334155'}" stroke-dasharray="${w2 ? 'none' : '6 4'}" />
    <!-- Worker Node 1 & 2 Frames -->
    <rect x="605" y="34" width="335" height="162" rx="12" fill="rgba(48,186,120,0.06)" stroke="${w1 ? green : '#334155'}" stroke-dasharray="${w1 ? 'none' : '6 4'}" />
    <text x="620" y="52" fill="${w1 ? green : '#64748B'}" font-size="11" font-weight="bold">WORKER NODE 1 ${w1 ? '(Ready)' : '(Offline)'}</text>

    <rect x="605" y="210" width="335" height="162" rx="12" fill="rgba(48,186,120,0.06)" stroke="${w1 ? green : '#334155'}" stroke-dasharray="${w1 ? 'none' : '6 4'}" />
    <text x="620" y="228" fill="${w1 ? green : '#64748B'}" font-size="11" font-weight="bold">WORKER NODE 2 ${w1 ? '(Ready)' : '(Offline)'}</text>

    <!-- Flows -->
    ${flowArrow('flow-user-ing', 'M 115 110 L 115 148', w3, blue, true)}
    ${flowArrow('flow-ing-svc', 'M 115 206 L 115 246', w3, blue, true)}
    ${flowArrow('flow-svc-proxy1', 'M 190 274 L 440 274 L 440 164 L 620 164', w3, blue, true)}
    ${flowArrow('flow-svc-proxy2', 'M 190 282 L 455 282 L 455 340 L 620 340', w3, blue, true)}
    ${flowArrow('flow-api-kubelet1', 'M 405 90 L 620 90', w2, green, false)}
    ${flowArrow('flow-api-kubelet2', 'M 405 104 L 585 104 L 585 266 L 620 266', w2, green, false)}
    ${flowArrow('flow-api-etcd', 'M 345 116 L 345 162', w4, purple, false)}

    <!-- External Column (World 3) -->
    ${box(40, 52, 150, 56, 'User / Internet', 'HTTPS Requests', w3, blue, 'ingress-highway')}
    ${box(40, 148, 150, 56, 'Ingress', '/api & /web', w3, blue, 'ingress-highway')}
    ${box(40, 246, 150, 56, 'Service (ClusterIP)', 'Stable Endpoint', w3, blue, 'ingress-highway')}

    <!-- Control Plane (World 2 + World 4 etcd) -->
    ${box(282, 56, 125, 58, 'API Server', 'Cluster Gateway', w2, blue, 'deployment-speedway')}
    ${box(422, 56, 128, 58, 'Scheduler', 'Pod Placement', w2, blue, 'deployment-speedway')}
    ${box(422, 162, 128, 58, 'Controller Mgr', 'ReplicaSets', w2, blue, 'deployment-speedway')}
    ${box(282, 162, 125, 58, 'etcd', 'Cluster Memory', w4, purple, 'persistent-caverns')}

    <!-- Worker Node 1 (World 1, 3, 4) -->
    ${box(620, 64, 130, 52, 'Kubelet', 'Node Agent', w1, green, 'pod-springs')}
    ${box(770, 64, 154, 52, 'Pods (v2)', 'Containers', w1, green, 'pod-springs')}
    ${box(620, 130, 130, 52, 'kube-proxy', 'Pod Routing', w3, blue, 'ingress-highway')}
    ${box(770, 130, 154, 52, 'Persistent Vol', 'Bound Storage', w4, purple, 'persistent-caverns')}

    <!-- Worker Node 2 (World 1, 3, 4) -->
    ${box(620, 240, 130, 52, 'Kubelet', 'Node Agent', w1, green, 'pod-springs')}
    ${box(770, 240, 154, 52, 'Pods (v2)', 'Containers', w1, green, 'pod-springs')}
    ${box(620, 306, 130, 52, 'kube-proxy', 'Pod Routing', w3, blue, 'ingress-highway')}
    ${box(770, 306, 154, 52, 'Persistent Vol', 'Bound Storage', w4, purple, 'persistent-caverns')}
  `;

  svgEl.querySelectorAll('.k8s-clickable').forEach((node) => {
    node.addEventListener('click', () => {
      const worldId = node.getAttribute('data-world');
      if (worldId) onSelectWorld(worldId);
    });
  });
}
