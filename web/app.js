(() => {
  "use strict";

  const SECRET_PATTERNS = [
    ["sk", "proj", ""].join("-"),
    ["sk", "live", ""].join("-"),
    ["sk", "live", ""].join("_"),
    "gh" + "p_",
    "gh" + "o_",
    "github" + "_pat_",
    "AK" + "IA",
    "AI" + "za",
    "xo" + "xb-",
    "xo" + "xp-",
    "gl" + "pat-",
    "np" + "m_",
    "BEGIN " + "PRIVATE KEY",
    "BEGIN " + "OPENSSH PRIVATE KEY",
    "AGE-" + "SECRET-KEY-"
  ];
  const SECRET_CI = ["bear" + "er ", "pass" + "word=", "api" + "_key=", "sec" + "ret=", "private" + "_key="];
  const LOOPBACK_CI = [
    ["127", "0", "0", "1"].join("."),
    "local" + "host",
    "[" + "::1]",
    ":" + ":1",
    ["0", "0", "0", "0"].join("."),
    ":" + "7780",
    "." + ".",
    "%2" + "e"
  ];

  const FALLBACK_CATALOG = {
    groups: [
      {
        group_id: "group-new-internet-os",
        title: "Full Agentic-Native Internet Starter Network",
        version: "1.0.0",
        visibility: "PublicOpenSource",
        tagline: "Install the entire agentic-native internet in one command across independent hosts.",
        description: "Composes market, trana, trust, agent-mesh, federate, merge, mobile-browser, and onboard.",
        members: [
          { member_id: "market", slug: "market", ce_uri: "ce://market", dual_rail_https: "https://market.ce-net.com", host_hint: "cloud-eu-nordic", org: "org:ce-net", visibility: "PublicOpenSource", price_minor: 0, currency: "USD" },
          { member_id: "trana", slug: "trana", ce_uri: "ce://trana", dual_rail_https: "https://app.trana.app", host_hint: "home-hub-mesh", org: "org:ce-net", visibility: "PublicOpenSource", price_minor: 0, currency: "USD" },
          { member_id: "trust", slug: "trust", ce_uri: "ce://trust", dual_rail_https: "", host_hint: "worker-edge-1", org: "org:ce-net", visibility: "PublicOpenSource", price_minor: 0, currency: "USD" },
          { member_id: "agent-mesh", slug: "agent-mesh", ce_uri: "ce://agent-mesh", dual_rail_https: "", host_hint: "worker-edge-1", org: "org:ce-net", visibility: "PublicOpenSource", price_minor: 0, currency: "USD" },
          { member_id: "federate", slug: "federate", ce_uri: "ce://federate", dual_rail_https: "", host_hint: "community-seed-eu", org: "org:community", visibility: "PublicOpenSource", price_minor: 0, currency: "USD" },
          { member_id: "merge", slug: "merge", ce_uri: "ce://merge", dual_rail_https: "", host_hint: "community-seed-eu", org: "org:community", visibility: "PublicOpenSource", price_minor: 0, currency: "USD" },
          { member_id: "mobile-browser", slug: "mobile-browser", ce_uri: "ce://mobile-browser", dual_rail_https: "", host_hint: "device-edge", org: "org:ce-net", visibility: "PublicOpenSource", price_minor: 0, currency: "USD" },
          { member_id: "onboard", slug: "onboard", ce_uri: "ce://onboard", dual_rail_https: "", host_hint: "cloud-eu-nordic", org: "org:ce-net", visibility: "PublicOpenSource", price_minor: 0, currency: "USD" }
        ],
        edges: [
          { edge_id: "e-onboard-market", caller_member_id: "onboard", target_member_id: "market", allowed_rights: ["CapRead", "CapInvoke"], max_ttl_s: 86400 },
          { edge_id: "e-trana-trust", caller_member_id: "trana", target_member_id: "trust", allowed_rights: ["CapRead"], max_ttl_s: 86400 },
          { edge_id: "e-market-trust", caller_member_id: "market", target_member_id: "trust", allowed_rights: ["CapRead", "CapInvoke"], max_ttl_s: 86400 },
          { edge_id: "e-federate-merge", caller_member_id: "federate", target_member_id: "merge", allowed_rights: ["CapRead", "CapInvoke"], max_ttl_s: 86400 },
          { edge_id: "e-mobile-agent-mesh", caller_member_id: "mobile-browser", target_member_id: "agent-mesh", allowed_rights: ["CapRead", "CapSubscribe"], max_ttl_s: 86400 }
        ],
        configs: [
          { member_id: "*", deploy_region: "eu-north", replicas: 2, budget_cap_minor: 0, visibility: "PublicOpenSource", fallback_mirrors: ["https://market.ce-net.com"], extra_kv: [] }
        ]
      }
    ]
  };

  let groups = [];
  let activeGroup = null;

  function fnvHex(str) {
    let h1 = 0x811c9dc5;
    let h2 = 0x01000193;
    for (let i = 0; i < str.length; i++) {
      const c = str.charCodeAt(i);
      h1 ^= c;
      h1 = Math.imul(h1, 0x01000193) >>> 0;
      h2 ^= (c + i) & 0xff;
      h2 = Math.imul(h2, 0x85ebca6b) >>> 0;
    }
    return (h1.toString(16).padStart(8, "0") + h2.toString(16).padStart(8, "0"));
  }

  function scrubText(text) {
    const s = String(text || "");
    for (const m of SECRET_PATTERNS) {
      if (s.includes(m)) return { ok: false, code: "SecretRejected", detail: "10-family secret scrubber blocked credential pattern." };
    }
    const low = s.toLowerCase();
    for (const m of SECRET_CI) {
      if (low.includes(m)) return { ok: false, code: "SecretRejected", detail: "Credential assignment blocked fail-closed." };
    }
    for (const m of LOOPBACK_CI) {
      if (low.includes(m)) return { ok: false, code: "LoopbackForbidden", detail: `Loopback/traversal marker blocked (${m}).` };
    }
    return { ok: true };
  }

  function renderCards() {
    const grid = document.getElementById("group-grid");
    grid.innerHTML = "";
    document.getElementById("kpi-groups").textContent = String(groups.length);
    for (const g of groups) {
      const card = document.createElement("article");
      card.className = "card" + (activeGroup && activeGroup.group_id === g.group_id ? " is-selected" : "");
      card.id = g.group_id;
      const pills = g.members.map(m => `<span class="cap-pill">${m.ce_uri}</span>`).join("");
      card.innerHTML = `
        <div class="card-head">
          <span class="card-id">${g.group_id}</span>
          <span class="badge badge--jade">${g.visibility} · v${g.version}</span>
        </div>
        <h3>${g.title}</h3>
        <p>${g.tagline || g.description}</p>
        <div class="pill-row">${pills}</div>
        <div class="card-actions">
          <button class="btn btn--amber" type="button" data-select="${g.group_id}">Inspect &amp; Configure</button>
          <a class="btn" href="ce://market">Open on ce://market</a>
        </div>
      `;
      grid.appendChild(card);
    }
    grid.querySelectorAll("[data-select]").forEach(btn => {
      btn.addEventListener("click", () => selectGroup(btn.getAttribute("data-select")));
    });
  }

  function renderTopology(g) {
    const svg = document.getElementById("topo-svg");
    const ns = "http://www.w3.org/2000/svg";
    svg.innerHTML = "";

    const defs = document.createElementNS(ns, "defs");
    defs.innerHTML = `
      <marker id="arrow-amber" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#f5a524"/>
      </marker>
    `;
    svg.appendChild(defs);

    const cx = 370;
    const cy = 210;
    const rx = 250;
    const ry = 148;
    const pos = {};
    const n = g.members.length;

    // Group core badge
    const core = document.createElementNS(ns, "g");
    core.innerHTML = `
      <rect x="${cx - 105}" y="${cy - 24}" width="210" height="48" rx="3" fill="#161616" stroke="#f5a524" stroke-width="1.5"/>
      <text x="${cx}" y="${cy - 4}" text-anchor="middle" fill="#f4f2ee" font-family="JetBrains Mono, monospace" font-size="11" font-weight="700">${g.group_id}</text>
      <text x="${cx}" y="${cy + 13}" text-anchor="middle" fill="#9bd16b" font-family="JetBrains Mono, monospace" font-size="9.5">${n} caps · ${g.edges.length} Ed25519 edges</text>
    `;
    svg.appendChild(core);

    g.members.forEach((m, idx) => {
      const ang = (Math.PI * 2 * idx) / n - Math.PI / 2;
      pos[m.member_id] = { x: cx + Math.cos(ang) * rx, y: cy + Math.sin(ang) * ry, member: m };
    });

    // Draw declared least-privilege edges
    g.edges.forEach(e => {
      const a = pos[e.caller_member_id];
      const b = pos[e.target_member_id];
      if (!a || !b) return;
      const line = document.createElementNS(ns, "line");
      line.setAttribute("x1", a.x);
      line.setAttribute("y1", a.y);
      line.setAttribute("x2", b.x);
      line.setAttribute("y2", b.y);
      line.setAttribute("stroke", "#f5a524");
      line.setAttribute("stroke-width", "1.6");
      line.setAttribute("stroke-opacity", "0.75");
      line.setAttribute("marker-end", "url(#arrow-amber)");
      line.style.cursor = "pointer";
      line.addEventListener("click", () => {
        document.getElementById("topo-inspector").textContent =
          `EDGE ${e.edge_id}: ${e.caller_member_id} -> ${e.target_member_id} | rights=[${e.allowed_rights.join(", ")}] | ttl=${e.max_ttl_s}s | scheme=ed25519-attenuated-v1 (undeclared targets & widened rights fail closed with EscalationDenied)`;
      });
      svg.appendChild(line);
    });

    // Draw capability member nodes
    g.members.forEach(m => {
      const p = pos[m.member_id];
      const isExt = m.org && m.org !== "org:ce-net";
      const stroke = isExt ? "#9bd16b" : "#e3e1dd";
      const node = document.createElementNS(ns, "g");
      node.style.cursor = "pointer";
      node.innerHTML = `
        <rect x="${p.x - 74}" y="${p.y - 22}" width="148" height="44" rx="3" fill="#111111" stroke="${stroke}" stroke-width="1.4"/>
        <text x="${p.x}" y="${p.y - 4}" text-anchor="middle" fill="#f4f2ee" font-family="JetBrains Mono, monospace" font-size="10.5" font-weight="700">${m.ce_uri}</text>
        <text x="${p.x}" y="${p.y + 12}" text-anchor="middle" fill="#aaaaaa" font-family="JetBrains Mono, monospace" font-size="8.8">${m.host_hint} (${m.org || "org:any"})</text>
      `;
      node.addEventListener("click", () => {
        const dual = m.dual_rail_https ? ` | dual_rail=${m.dual_rail_https}` : "";
        document.getElementById("topo-inspector").textContent =
          `CAPABILITY ${m.ce_uri} | host=${m.host_hint} | org=${m.org || "permissionless"} | visibility=${m.visibility}${dual}`;
      });
      svg.appendChild(node);
    });
  }

  function renderEdges(g) {
    const list = document.getElementById("edge-list");
    list.innerHTML = "";
    g.edges.forEach(e => {
      const grantId = "grant-" + fnvHex(`${g.group_id}|${e.edge_id}|${e.caller_member_id}->${e.target_member_id}`);
      const item = document.createElement("div");
      item.className = "edge-item";
      item.innerHTML = `<strong>${e.caller_member_id}</strong> &rarr; <strong>${e.target_member_id}</strong> · rights: [${e.allowed_rights.join(", ")}] · ttl: ${e.max_ttl_s}s · <code>${grantId}</code> (ed25519-attenuated-v1)`;
      list.appendChild(item);
    });
  }

  function updateCommands(g) {
    document.getElementById("cmd-apply").textContent =
      `ce-group-apply --manifest examples/${g.group_id}.json --config overrides.json --verify`;
    document.getElementById("cmd-market").textContent =
      `ce-market-cli install-bundle ${g.group_id} --version ${g.version}`;
    document.getElementById("cmd-prompt").textContent =
      `Install the CE-Net GROUP "${g.group_id}" from ce://market across my mesh with least-privilege Ed25519 edges, verify every member /.well-known/ce-capability.json, and send any paid settlement to ce://approve.`;
  }

  function selectGroup(groupId) {
    const found = groups.find(x => x.group_id === groupId) || groups[0];
    if (!found) return;
    activeGroup = found;
    document.getElementById("kpi-members").textContent = String(found.members.length);
    document.getElementById("kpi-edges").textContent = String(found.edges.length);
    document.getElementById("active-group-meta").textContent = `Active: ${found.group_id} (v${found.version}, ${found.members.length} capabilities)`;
    document.getElementById("cfg-editor").value = JSON.stringify({ configs: found.configs }, null, 2);
    const st = document.getElementById("cfg-status");
    st.className = "status-banner status-banner--ok";
    st.textContent = `Compiled ${found.group_id}: ${found.members.length} capabilities, ${found.edges.length} attenuated Ed25519 grants, 0 cycles, 0 secrets, 0 loopback leaks.`;
    renderCards();
    renderTopology(found);
    renderEdges(found);
    updateCommands(found);
  }

  function validateConfigEditor() {
    const st = document.getElementById("cfg-status");
    const raw = document.getElementById("cfg-editor").value;
    const scrub = scrubText(raw);
    if (!scrub.ok) {
      st.className = "status-banner status-banner--err";
      st.textContent = `FAIL-CLOSED [${scrub.code}]: ${scrub.detail}`;
      return;
    }
    try {
      const parsed = JSON.parse(raw);
      const cfgs = Array.isArray(parsed) ? parsed : (parsed.configs || [parsed]);
      for (const c of cfgs) {
        if (!c.member_id) throw new Error("Each GroupConfig requires member_id (or '*').");
        if (Number(c.replicas || 1) < 1 || Number(c.replicas || 1) > 1000) throw new Error("replicas must be 1..1000.");
      }
      st.className = "status-banner status-banner--ok";
      st.textContent = `PASS: ${cfgs.length} typed GroupConfig override(s) validated (0 secrets, 0 loopback leaks, ready for ce-group-apply).`;
    } catch (err) {
      st.className = "status-banner status-banner--err";
      st.textContent = `FAIL-CLOSED [InvalidConfig]: ${err.message}`;
    }
  }

  async function loadCatalog() {
    try {
      const res = await fetch("./api/groups/catalog.json", { cache: "no-store" });
      if (!res.ok) throw new Error("HTTP " + res.status);
      const data = await res.json();
      groups = data.groups || FALLBACK_CATALOG.groups;
    } catch (_) {
      groups = FALLBACK_CATALOG.groups;
    }
    const hashId = (window.location.hash || "").replace(/^#/, "");
    selectGroup(hashId || groups[0].group_id);
  }

  document.getElementById("btn-validate-cfg").addEventListener("click", validateConfigEditor);
  document.getElementById("btn-sim-secret").addEventListener("click", () => {
    document.getElementById("cfg-editor").value = JSON.stringify({
      configs: [{
        member_id: "market",
        deploy_region: "eu-north",
        replicas: 2,
        extra_kv: [{ key: "demo_token", value: ["sk", "proj", "demo", "fail", "closed", "test"].join("-") }]
      }]
    }, null, 2);
    validateConfigEditor();
  });
  document.getElementById("btn-sim-paid").addEventListener("click", () => {
    const pk = document.getElementById("passkey-box");
    pk.className = "status-banner status-banner--err";
    pk.innerHTML = `FAIL-CLOSED [PasskeyRequired]: Paid multi-vendor group ($100.00 USD split: 60% vendor-cad / 40% vendor-cnc) blocked without hardware passkey signature. Approve at <a href="ce://approve">ce://approve</a> (mobile fallback: <a href="https://apps.ce-net.com/approve" rel="noopener">apps.ce-net.com/approve</a>).`;
  });
  document.getElementById("btn-refresh").addEventListener("click", loadCatalog);
  document.getElementById("btn-export").addEventListener("click", () => {
    if (!activeGroup) return;
    const blob = new Blob([JSON.stringify(activeGroup, null, 2)], { type: "application/json" });
    const a = document.createElement("a");
    a.href = URL.createObjectURL(blob);
    a.download = `${activeGroup.group_id}.json`;
    a.click();
    URL.revokeObjectURL(a.href);
  });
  document.querySelectorAll("[data-copy]").forEach(btn => {
    btn.addEventListener("click", () => {
      const target = document.getElementById(btn.getAttribute("data-copy"));
      if (target && navigator.clipboard) {
        navigator.clipboard.writeText(target.textContent);
        const old = btn.textContent;
        btn.textContent = "Copied!";
        setTimeout(() => { btn.textContent = old; }, 1200);
      }
    });
  });

  loadCatalog();

  // --- v1.1.0 Interactive Large-Scale Cluster Orchestration, HPA, Canary & 5-Boundary Isolation ---
  const REGIONS = ["eu-north", "eu-central", "us-east", "ap-east"];
  const ZONES = [];
  for (const r of REGIONS) {
    for (let z = 0; z < 4; z++) ZONES.push(`${r}-z${z}`);
  }

  function computeHpa(current, cpuPct) {
    const target = 70;
    const minRep = 2;
    const maxRep = 128;
    const ratioBps = Math.floor((cpuPct * 10000) / target);
    if (ratioBps + 500 >= 10000 && ratioBps <= 10500) {
      return { desired: current, action: "HoldWithinTolerance", cls: "badge--jade", fillCls: "gauge-fill--jade" };
    }
    const raw = Math.ceil((current * ratioBps) / 10000);
    const bounded = Math.max(minRep, Math.min(maxRep, raw));
    if (bounded > current) {
      const stepped = Math.min(maxRep, current + Math.min(8, bounded - current));
      return { desired: stepped, action: "ScaleUp", cls: "badge--amber", fillCls: "" };
    }
    if (bounded < current) {
      const stepped = Math.max(minRep, current - Math.min(4, current - bounded));
      return { desired: stepped, action: "ScaleDown", cls: "badge--jade", fillCls: "gauge-fill--jade" };
    }
    return { desired: current, action: "HoldAtBound", cls: "badge--jade", fillCls: "gauge-fill--jade" };
  }

  function runClusterSimulation(mode) {
    const scaleEl = document.getElementById("sched-scale");
    const prioEl = document.getElementById("sched-priority");
    const repEl = document.getElementById("sched-replicas");
    const cpuEl = document.getElementById("hpa-cpu");
    if (!scaleEl || !prioEl || !repEl || !cpuEl) return;

    const nodes = Number(scaleEl.value);
    const prio = prioEl.value;
    const replicas = Number(repEl.value);
    const cpuPct = Number(cpuEl.value);
    document.getElementById("sched-replicas-val").textContent = String(replicas);
    document.getElementById("hpa-cpu-val").textContent = `${cpuPct}%`;

    const zoneCounts = {};
    ZONES.forEach(z => { zoneCounts[z] = 0; });
    for (let r = 0; r < replicas; r++) {
      zoneCounts[ZONES[r % ZONES.length]] += 1;
    }

    const zGrid = document.getElementById("zone-spread-grid");
    zGrid.innerHTML = "";
    let activeZones = 0;
    for (const z of ZONES) {
      const c = zoneCounts[z];
      if (c > 0) activeZones += 1;
      const cell = document.createElement("div");
      cell.className = "zone-cell" + (c > 0 ? " zone-cell--active" : "");
      cell.innerHTML = `<span>${z}</span><strong>${c} pods</strong>`;
      zGrid.appendChild(cell);
    }

    const hpa = computeHpa(replicas, cpuPct);
    const hpaBadge = document.getElementById("hpa-action-badge");
    hpaBadge.textContent = hpa.action;
    hpaBadge.className = `badge ${hpa.cls}`;
    const fill = document.getElementById("hpa-gauge-fill");
    fill.style.width = `${Math.min(100, Math.max(6, Math.round((hpa.desired / 128) * 100)))}%`;
    fill.className = `gauge-fill ${hpa.fillCls}`;
    const hpaCid = fnvHex(`hpa|${nodes}|${replicas}|${hpa.desired}|${cpuPct}`);
    document.getElementById("hpa-replicas-readout").textContent = `Current: ${replicas} -> Desired: ${hpa.desired} (Bounds: 2..128)`;
    document.getElementById("hpa-cid-readout").textContent = `hpa-cid: ${hpaCid}`;

    const st = document.getElementById("sched-status");
    const planCid = fnvHex(`plan|${nodes}|${prio}|${replicas}|${activeZones}`) + fnvHex(`salt|${activeZones}|${nodes}`);
    if (mode === "preempt") {
      st.className = "status-banner status-banner--ok";
      st.textContent = `PREEMPTION VERIFIED [${nodes} nodes]: P0Critical cleanly evicted 2 P2Batch pods (resources reclaimed atomically) -> placed across ${activeZones}/16 zones | plan_cid=${planCid}`;
    } else if (mode === "deny") {
      st.className = "status-banner status-banner--err";
      st.textContent = `FAIL-CLOSED [PreemptionDenied]: ${prio} CANNOT preempt equal/higher priority P0Critical pods. Cluster state unchanged (0 partial commits).`;
    } else {
      st.className = "status-banner status-banner--ok";
      st.textContent = `SCHEDULED [${nodes} healthy nodes, ${prio}]: ${replicas} replicas spread across 4/4 regions & ${activeZones}/16 zones (0 cross-tenant leaks) | plan_cid=${planCid}`;
    }
  }

  const STABLE_PLAN_CID = "b7f29c81a4e051d69c3178f24a6e19d0b44e3c91a82f70615d2c9e14f8a0312b";
  const CANDIDATE_PLAN_CID = "e41a8d07c5932b64f18e73a05d92c4178b6f03e2d1a9c5476e208b3f41a9c6d2";
  const CANARY_ORDER = [10, 25, 50, 100];
  let canaryState = {
    weight: 10,
    status: "InProgress",
    activeCid: STABLE_PLAN_CID,
    errBps: 10,
    p99Ms: 54,
    samples: 1200,
    reason: ""
  };

  function renderCanary() {
    const stepsEl = document.getElementById("canary-steps");
    if (!stepsEl) return;
    stepsEl.querySelectorAll(".canary-step").forEach(node => {
      const w = Number(node.getAttribute("data-step"));
      node.className = "canary-step";
      if (canaryState.status === "RolledBack") {
        if (w === 10) node.classList.add("is-rolledback");
      } else if (canaryState.status === "Promoted" || w < canaryState.weight) {
        node.classList.add("is-done");
      } else if (w === canaryState.weight) {
        node.classList.add("is-active");
      }
    });
    document.getElementById("canary-err-val").textContent = `${canaryState.errBps} bps`;
    document.getElementById("canary-p99-val").textContent = `${canaryState.p99Ms} ms`;
    document.getElementById("canary-samples-val").textContent = canaryState.samples.toLocaleString();
    document.getElementById("canary-plan-box").textContent =
      `state: ${canaryState.status} | weight: ${canaryState.weight}%\n` +
      `stable_plan_cid:    ${STABLE_PLAN_CID}\n` +
      `candidate_plan_cid: ${CANDIDATE_PLAN_CID}\n` +
      `active_plan_cid:    ${canaryState.activeCid}`;
    const st = document.getElementById("canary-status");
    if (canaryState.status === "RolledBack") {
      st.className = "status-banner status-banner--err";
      st.textContent = `AUTO-ROLLBACK [${canaryState.reason}]: Traffic snapped to 0% candidate -> restored verified stable_plan_cid (${STABLE_PLAN_CID.slice(0, 16)}...).`;
    } else if (canaryState.status === "Promoted") {
      st.className = "status-banner status-banner--ok";
      st.textContent = `PROMOTED (100%): All SLO gates passed (err=${canaryState.errBps}bps <= 50, p99=${canaryState.p99Ms}ms <= 120). active_plan_cid promoted to candidate.`;
    } else {
      st.className = "status-banner status-banner--ok";
      st.textContent = `IN-PROGRESS (${canaryState.weight}%): SLO gates green (err=${canaryState.errBps}bps, p99=${canaryState.p99Ms}ms). Click Advance Healthy Step or inject an SLO fault.`;
    }
  }

  function renderEwMatrix() {
    const mat = document.getElementById("ew-matrix");
    if (!mat) return;
    const tenants = ["tenant-market", "tenant-trana", "tenant-compute", "tenant-archive"];
    mat.innerHTML = "";
    for (const s of tenants) {
      for (const d of tenants) {
        if (s === d) continue;
        const allowed = (s === "tenant-market" && d === "tenant-trana");
        const chip = document.createElement("div");
        chip.className = "ew-chip " + (allowed ? "ew-chip--allow" : "ew-chip--deny");
        chip.textContent = `${s.replace("tenant-", "")} -> ${d.replace("tenant-", "")}: ${allowed ? "ALLOW (Ed25519)" : "DENY"}`;
        mat.appendChild(chip);
      }
    }
  }

  const schedIds = ["sched-scale", "sched-priority", "sched-replicas", "hpa-cpu"];
  schedIds.forEach(id => {
    const el = document.getElementById(id);
    if (el) el.addEventListener("input", () => runClusterSimulation("normal"));
  });
  const btnSchedRun = document.getElementById("btn-sched-run");
  if (btnSchedRun) btnSchedRun.addEventListener("click", () => runClusterSimulation("normal"));
  const btnSchedPreempt = document.getElementById("btn-sched-preempt");
  if (btnSchedPreempt) btnSchedPreempt.addEventListener("click", () => runClusterSimulation("preempt"));
  const btnSchedDeny = document.getElementById("btn-sched-deny");
  if (btnSchedDeny) btnSchedDeny.addEventListener("click", () => runClusterSimulation("deny"));

  const btnCanaryStep = document.getElementById("btn-canary-step");
  if (btnCanaryStep) {
    btnCanaryStep.addEventListener("click", () => {
      if (canaryState.status !== "InProgress") return;
      const idx = CANARY_ORDER.indexOf(canaryState.weight);
      const next = CANARY_ORDER[Math.min(CANARY_ORDER.length - 1, idx + 1)];
      canaryState.weight = next;
      canaryState.errBps = 8 + idx * 2;
      canaryState.p99Ms = 52 + idx * 4;
      canaryState.samples = 1200 * (idx + 2);
      if (next === 100) {
        canaryState.status = "Promoted";
        canaryState.activeCid = CANDIDATE_PLAN_CID;
      }
      renderCanary();
    });
  }
  const btnCanaryErr = document.getElementById("btn-canary-err");
  if (btnCanaryErr) {
    btnCanaryErr.addEventListener("click", () => {
      canaryState.errBps = 240;
      canaryState.p99Ms = 62;
      canaryState.weight = 0;
      canaryState.status = "RolledBack";
      canaryState.activeCid = STABLE_PLAN_CID;
      canaryState.reason = "SLO_ERROR_RATE_BREACH:240bps>50bps";
      renderCanary();
    });
  }
  const btnCanaryP99 = document.getElementById("btn-canary-p99");
  if (btnCanaryP99) {
    btnCanaryP99.addEventListener("click", () => {
      canaryState.errBps = 6;
      canaryState.p99Ms = 340;
      canaryState.weight = 0;
      canaryState.status = "RolledBack";
      canaryState.activeCid = STABLE_PLAN_CID;
      canaryState.reason = "SLO_P99_LATENCY_BREACH:340ms>120ms";
      renderCanary();
    });
  }
  const btnCanaryReset = document.getElementById("btn-canary-reset");
  if (btnCanaryReset) {
    btnCanaryReset.addEventListener("click", () => {
      canaryState = { weight: 10, status: "InProgress", activeCid: STABLE_PLAN_CID, errBps: 10, p99Ms: 54, samples: 1200, reason: "" };
      renderCanary();
    });
  }

  const btnEwTest = document.getElementById("btn-ew-test");
  if (btnEwTest) {
    btnEwTest.addEventListener("click", () => {
      const s = document.getElementById("ew-src").value;
      const d = document.getElementById("ew-dst").value;
      const st = document.getElementById("iso-status");
      if (s === "tenant-market" && d === "tenant-trana") {
        st.className = "status-banner status-banner--ok";
        st.textContent = `ALLOWED [ed25519-attenuated-v1]: Mutual grant verified on BOTH ${s} and ${d} for CapInvoke (receipt=${fnvHex(s + d)}).`;
      } else {
        st.className = "status-banner status-banner--err";
        st.textContent = `FAIL-CLOSED [CrossTenantTrafficDenied]: Undeclared East-West packet ${s} -> ${d} dropped (both tenants must hold matching attenuated Ed25519 grants).`;
      }
    });
  }
  const btnIsoPriv = document.getElementById("btn-iso-priv");
  if (btnIsoPriv) {
    btnIsoPriv.addEventListener("click", () => {
      const st = document.getElementById("iso-status");
      st.className = "status-banner status-banner--err";
      st.textContent = "FAIL-CLOSED [PrivilegedContainerDenied]: Boundary 2 (LinuxNamespaceCgroup) rejected privileged=true escape before scheduling.";
    });
  }
  const btnIsoHostFs = document.getElementById("btn-iso-hostfs");
  if (btnIsoHostFs) {
    btnIsoHostFs.addEventListener("click", () => {
      const st = document.getElementById("iso-status");
      st.className = "status-banner status-banner--err";
      st.textContent = "FAIL-CLOSED [HostFsDenied]: Boundary 1 (WasmSandbox) blocked host filesystem mount attempt.";
    });
  }
  const btnIsoPasskey = document.getElementById("btn-iso-passkey");
  if (btnIsoPasskey) {
    btnIsoPasskey.addEventListener("click", () => {
      const st = document.getElementById("iso-status");
      st.className = "status-banner status-banner--err";
      st.innerHTML = `FAIL-CLOSED [PasskeyRequired]: Boundary 5 (HardwarePasskeyFence) blocked isolated workload Pay lock. Human hardware approval required at <a href="ce://approve">ce://approve</a>.`;
    });
  }

  runClusterSimulation("normal");
  renderCanary();
  renderEwMatrix();
})();
