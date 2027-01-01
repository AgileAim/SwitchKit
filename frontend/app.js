/* SwitchKit v2 — 阶段 3 全功能前端控制逻辑（零外链、零硬编码密钥、三态系统主题） */

const state = {
  vendors: [],
  slots: [],
  activePlanFile: null,
  planObj: null,
  transportKind: "mock",
  lastDiscover: null,
  lastHealthcheck: null,
  lastApply: null,
  aiSettings: { active_profile: "", profiles: [], presets: [], config_exists: false },
  editingProfileId: null,
};

function esc(val) {
  return String(val ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

let toastTimer = null;
function toast(msg, isError = false) {
  const el = document.getElementById("globalToast");
  el.textContent = msg;
  el.className = "toast-bar " + (isError ? "toast-err" : "toast-ok");
  if (toastTimer) clearTimeout(toastTimer);
  toastTimer = setTimeout(() => el.classList.add("hidden"), 5200);
}

async function api(url, options = {}) {
  const resp = await fetch(url, {
    headers: { "Content-Type": "application/json" },
    ...options,
  });
  const text = await resp.text();
  try {
    return JSON.parse(text);
  } catch {
    return { ok: resp.ok, error: text || `HTTP ${resp.status}` };
  }
}

/* ==================== 1. 三态主题（默认跟随系统 prefers-color-scheme） ==================== */
const darkMedia = window.matchMedia("(prefers-color-scheme: dark)");

function resolveEffectiveTheme(pref) {
  if (pref === "light" || pref === "dark") return pref;
  return darkMedia.matches ? "dark" : "light";
}

function setThemePreference(pref) {
  const validPref = ["system", "light", "dark"].includes(pref) ? pref : "system";
  localStorage.setItem("switchkit_v2_theme_pref", validPref);
  document.documentElement.setAttribute("data-theme", resolveEffectiveTheme(validPref));
  document.querySelectorAll(".seg-btn[data-theme-pref]").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.themePref === validPref);
  });
}

darkMedia.addEventListener("change", () => {
  const pref = localStorage.getItem("switchkit_v2_theme_pref") || "system";
  if (pref === "system") {
    document.documentElement.setAttribute("data-theme", resolveEffectiveTheme("system"));
  }
});

/* ==================== 2. 左侧导航与全局通道参数组装 ==================== */
function switchView(viewId) {
  document.querySelectorAll(".nav-item[data-view]").forEach((b) => {
    b.classList.toggle("active", b.dataset.view === viewId);
  });
  document.querySelectorAll(".view-pane").forEach((p) => {
    p.classList.toggle("active", p.id === `view-${viewId}`);
  });
}

function buildTransportPayload() {
  if (state.transportKind === "serial") {
    const port_name = document.getElementById("serialPortSelect").value;
    const baud = Number(document.getElementById("serialBaudSelect").value) || 9600;
    const timeout_ms = Number(document.getElementById("serialTimeoutInput").value) || 4000;
    const autoBaud = document.getElementById("serialAutoBaudCheck").checked;
    return {
      transport: "serial",
      mock: false,
      port_name,
      baud,
      bauds: autoBaud ? [9600, 115200, 38400, 57600] : [baud],
      timeout_ms,
    };
  }
  if (state.transportKind === "ssh") {
    return {
      transport: "ssh",
      mock: false,
      host: document.getElementById("sshHostInput").value.trim(),
      port: Number(document.getElementById("sshPortInput").value) || 22,
      username: document.getElementById("sshUserInput").value.trim(),
      password: document.getElementById("sshPassInput").value,
      timeout_ms: 8000,
    };
  }
  const scenario = document.getElementById("mockScenarioSelect").value || "huawei_two_phase";
  return {
    transport: "mock",
    mock: true,
    mock_scenario: scenario,
  };
}

function refreshConnSummaryPill() {
  const dot = document.getElementById("connDot");
  const txt = document.getElementById("connSummaryText");
  if (state.transportKind === "serial") {
    const p = document.getElementById("serialPortSelect").value || "未选串口";
    const b = document.getElementById("serialBaudSelect").value;
    dot.className = "dot dot-live";
    txt.textContent = `串口 · ${p} @ ${b}`;
  } else if (state.transportKind === "ssh") {
    const h = document.getElementById("sshHostInput").value.trim() || "未填主机";
    dot.className = "dot dot-live";
    txt.textContent = `SSH · ${h}`;
  } else {
    const sc = document.getElementById("mockScenarioSelect").value;
    dot.className = "dot dot-mock";
    txt.textContent = `离线 Mock · ${sc}`;
  }
}

function setTransportKind(kind) {
  state.transportKind = kind;
  document.querySelectorAll("#transportKindTabs .sub-tab").forEach((b) => {
    b.classList.toggle("active", b.dataset.transport === kind);
  });
  document.querySelectorAll(".transport-form").forEach((f) => {
    f.classList.toggle("active", f.id === `tf-${kind}`);
  });
  refreshConnSummaryPill();
}

/* ==================== 3. 健康状态与 8 品牌方言 ==================== */
async function loadHealth() {
  const h = await api("/api/health");
  document.getElementById("modeBadge").textContent = h.mode === "desktop" ? "桌面壳模式" : "浏览器模式";
  document.getElementById("railVersion").textContent = h.version ? `v${h.version}` : "v2.0";
  document.getElementById("railPlansCount").textContent = String(h.plans_count ?? 0);
  document.getElementById("railVendorsCount").textContent = String(h.vendors_count ?? 0);
  document.getElementById("railDataDir").textContent = h.data_dir || "";

  const banner = document.getElementById("compatBanner");
  if (h.compat_mode || h.compat_notice) {
    banner.classList.remove("hidden");
    if (h.compat_notice) {
      document.getElementById("compatNoticeText").textContent = h.compat_notice;
    }
  } else {
    banner.classList.add("hidden");
  }
}

async function loadVendors() {
  const res = await api("/api/vendors");
  state.vendors = res.vendors || [];
  const optsHtml = state.vendors
    .map((v) => `<option value="${esc(v.id)}">${esc(v.name)} (${esc(v.id)})</option>`)
    .join("");

  ["hcVendorSelect", "applyVendorSelect", "diagVendorSelect", "transSourceVendor", "transTargetVendor"].forEach(
    (id, idx) => {
      const el = document.getElementById(id);
      if (!el) return;
      el.innerHTML = optsHtml;
      if (idx === 3 && state.vendors.some((v) => v.id === "cisco_ios")) el.value = "cisco_ios";
      if (idx === 4 && state.vendors.some((v) => v.id === "huawei_vrp")) el.value = "huawei_vrp";
    }
  );

  const grid = document.getElementById("vendorsCardsGrid");
  grid.innerHTML = state.vendors
    .map((v) => {
      const ap = v.activation_policy || {};
      const acts = (ap.device_actions || []).map((a) => `<code>${esc(a.command)}</code>`).join(" ");
      const rules = (ap.view_rules || [])
        .map((r) => `${esc(r.scope)}→${(r.required_actions || []).map((c) => `<code>${esc(c)}</code>`).join("/")}`)
        .join("；");
      return `
        <div class="vendor-item">
          <div class="slot-top">
            <span>${esc(v.name)}</span>
            <span class="tag ${ap.two_phase_commit ? "tag-warn" : "tag-ok"}">${ap.two_phase_commit ? "两阶段提交" : "常规生效"}</span>
          </div>
          <div class="muted mono">${esc(v.id)} · baud=${esc(v.default_baud)} · family=${esc(v.cli_family)}</div>
          <div class="mt-6">${esc(ap.summary || "")}</div>
          <div class="mt-6"><strong>设备动作：</strong>${acts || "-"}</div>
          <div><strong>视图规则：</strong>${rules || "-"}</div>
        </div>
      `;
    })
    .join("");
}

/* ==================== 4. 视图 1：方案与槽位管理 ==================== */
function renderSlotsStrip() {
  const grid = document.getElementById("slotsGrid");
  if (!state.slots.length) {
    grid.innerHTML = `<div class="empty-box">暂无规划槽位，请点击右上角新建或拖入 .json 规划文件。</div>`;
    return;
  }
  grid.innerHTML = state.slots
    .map((s) => {
      const active = s.file === state.activePlanFile ? "slot-card active" : "slot-card";
      const tag = s.is_example ? `<span class="tag">示例保护</span>` : `<span class="tag tag-ok">项目槽位</span>`;
      return `
        <div class="${active}" data-plan-file="${esc(s.file)}">
          <div class="slot-top"><span>${esc(s.project)}</span>${tag}</div>
          <div class="muted">${esc(s.site || "未填站点")} · ${s.devices} 台设备 · ${s.vlans} 个 VLAN</div>
          <div class="muted mono">${esc(s.file)}</div>
        </div>
      `;
    })
    .join("");

  grid.querySelectorAll(".slot-card").forEach((el) => {
    el.addEventListener("click", () => openPlanFile(el.dataset.planFile));
  });
}

function vendorSelectOptions(selected) {
  const list = state.vendors.length
    ? state.vendors
    : [
        { id: "huawei_vrp", name: "华为 VRP" },
        { id: "h3c_comware", name: "华三 Comware" },
        { id: "cisco_ios", name: "思科 IOS" },
      ];
  return list
    .map((v) => `<option value="${esc(v.id)}" ${v.id === selected ? "selected" : ""}>${esc(v.id)}</option>`)
    .join("");
}

function syncVisualFromPlanObj() {
  const p = state.planObj || {};
  document.getElementById("pfProject").value = p.project || "";
  document.getElementById("pfSite").value = p.site || "";
  document.getElementById("pfMgmtVlan").value = p.management_vlan ?? 99;
  document.getElementById("pfUpdated").value = p.updated || "";

  const vlans = Array.isArray(p.vlans) ? p.vlans : [];
  const vTbody = document.querySelector("#vlanVisualTable tbody");
  vTbody.innerHTML = vlans
    .map(
      (v, idx) => `
      <tr data-v-idx="${idx}">
        <td><input class="cell-in mono" data-vk="id" type="number" value="${esc(v.id ?? "")}" /></td>
        <td><input class="cell-in" data-vk="name" value="${esc(v.name ?? "")}" /></td>
        <td><input class="cell-in mono" data-vk="subnet" value="${esc(v.subnet ?? "")}" /></td>
        <td><input class="cell-in mono" data-vk="gateway" value="${esc(v.gateway ?? "")}" /></td>
        <td><input class="cell-in" data-vk="note" value="${esc(v.note ?? "")}" /></td>
        <td><button class="btn btn-xs btn-danger" data-del-vlan="${idx}">删</button></td>
      </tr>`
    )
    .join("");

  const devs = Array.isArray(p.devices) ? p.devices : [];
  const dTbody = document.querySelector("#deviceVisualTable tbody");
  dTbody.innerHTML = devs
    .map(
      (d, idx) => `
      <tr data-d-idx="${idx}">
        <td><input class="cell-in mono" data-dk="hostname" value="${esc(d.hostname || d.id || "")}" /></td>
        <td><input class="cell-in" data-dk="role" value="${esc(d.role || "access")}" /></td>
        <td><select class="cell-in mono" data-dk="vendor">${vendorSelectOptions(d.vendor)}</select></td>
        <td><input class="cell-in mono" data-dk="model" value="${esc(d.model || "")}" /></td>
        <td><input class="cell-in mono" data-dk="mgmt_ip" value="${esc(d.mgmt_ip || "")}" /></td>
        <td class="row-gap">
          <button class="btn btn-xs" data-gen-cli="${idx}" title="按该设备规划生成基础命令并送入安全下发视图">送入下发</button>
          <button class="btn btn-xs btn-danger" data-del-dev="${idx}">删</button>
        </td>
      </tr>`
    )
    .join("");

  vTbody.querySelectorAll("input").forEach((inp) => {
    inp.addEventListener("input", pullPlanObjFromVisual);
  });
  vTbody.querySelectorAll("[data-del-vlan]").forEach((btn) => {
    btn.addEventListener("click", () => {
      state.planObj.vlans.splice(Number(btn.dataset.delVlan), 1);
      syncEditorAndVisual();
    });
  });

  dTbody.querySelectorAll("input, select").forEach((inp) => {
    inp.addEventListener("input", pullPlanObjFromVisual);
    inp.addEventListener("change", pullPlanObjFromVisual);
  });
  dTbody.querySelectorAll("[data-del-dev]").forEach((btn) => {
    btn.addEventListener("click", () => {
      state.planObj.devices.splice(Number(btn.dataset.delDev), 1);
      syncEditorAndVisual();
    });
  });
  dTbody.querySelectorAll("[data-gen-cli]").forEach((btn) => {
    btn.addEventListener("click", () => sendDevicePlanToApply(Number(btn.dataset.genCli)));
  });
}

function pullPlanObjFromVisual() {
  if (!state.planObj) state.planObj = {};
  state.planObj.project = document.getElementById("pfProject").value.trim();
  state.planObj.site = document.getElementById("pfSite").value.trim();
  const mv = Number(document.getElementById("pfMgmtVlan").value);
  if (mv > 0) state.planObj.management_vlan = mv;
  state.planObj.updated = document.getElementById("pfUpdated").value.trim();

  if (!Array.isArray(state.planObj.vlans)) state.planObj.vlans = [];
  document.querySelectorAll("#vlanVisualTable tbody tr").forEach((tr) => {
    const idx = Number(tr.dataset.vIdx);
    const target = state.planObj.vlans[idx] || {};
    tr.querySelectorAll("[data-vk]").forEach((el) => {
      const k = el.dataset.vk;
      target[k] = k === "id" ? Number(el.value) || 1 : el.value;
    });
    state.planObj.vlans[idx] = target;
  });

  if (!Array.isArray(state.planObj.devices)) state.planObj.devices = [];
  document.querySelectorAll("#deviceVisualTable tbody tr").forEach((tr) => {
    const idx = Number(tr.dataset.dIdx);
    const target = state.planObj.devices[idx] || {};
    tr.querySelectorAll("[data-dk]").forEach((el) => {
      const k = el.dataset.dk;
      target[k] = el.value;
      if (k === "hostname" && !target.id) target.id = el.value.toLowerCase();
    });
    state.planObj.devices[idx] = target;
  });

  document.getElementById("planJsonEditor").value = JSON.stringify(state.planObj, null, 2);
}

function syncEditorAndVisual() {
  document.getElementById("planJsonEditor").value = JSON.stringify(state.planObj, null, 2);
  syncVisualFromPlanObj();
}

function sendDevicePlanToApply(devIdx) {
  const dev = state.planObj?.devices?.[devIdx];
  if (!dev) return;
  const vendorId = dev.vendor || "huawei_vrp";
  const vlans = (state.planObj?.vlans || []).map((v) => v.id).filter(Boolean);
  const isHuaweiLike = vendorId === "huawei_vrp" || vendorId === "h3c_comware";
  const lines = [];
  if (isHuaweiLike) {
    lines.push("system-view");
    if (dev.hostname) lines.push(`sysname ${dev.hostname}`);
    vlans.forEach((id) => {
      lines.push(`vlan ${id}`);
      lines.push("quit");
    });
    lines.push("return");
  } else {
    lines.push("configure terminal");
    if (dev.hostname) lines.push(`hostname ${dev.hostname}`);
    vlans.forEach((id) => {
      lines.push(`vlan ${id}`);
      lines.push("exit");
    });
    lines.push("end");
  }
  document.getElementById("applyVendorSelect").value = vendorId;
  document.getElementById("applyMgmtVlanInput").value = state.planObj?.management_vlan ?? 99;
  document.getElementById("applyCommandsEditor").value = lines.join("\n");
  switchView("apply");
  toast(`已将设备 ${dev.hostname || dev.id} 的基础规划命令载入安全下发工作台`);
}

async function openPlanFile(file) {
  const res = await api("/api/plan?file=" + encodeURIComponent(file));
  if (!res.ok) {
    toast(res.error || "读取方案失败", true);
    return;
  }
  state.activePlanFile = res.file;
  document.getElementById("activePlanTitle").textContent = res.file;
  const slot = state.slots.find((s) => s.file === res.file);
  const isEx = !!(slot && slot.is_example);
  document.getElementById("activePlanBadge").textContent = isEx ? "示例保护（可改不可删）" : "可读写项目";
  document.getElementById("savePlanBtn").disabled = false;
  document.getElementById("deletePlanBtn").disabled = isEx;
  document.getElementById("planJsonEditor").value = res.text;
  try {
    state.planObj = JSON.parse(res.text);
    syncVisualFromPlanObj();
  } catch (e) {
    state.planObj = null;
    toast("JSON 解析提示：" + e.message, true);
  }
  renderSlotsStrip();
}

async function loadPlans(keepActive = true) {
  const res = await api("/api/plans");
  state.slots = res.slots || [];
  renderSlotsStrip();
  if (keepActive && state.activePlanFile && state.slots.some((s) => s.file === state.activePlanFile)) {
    return;
  }
  if (state.slots.length > 0) {
    await openPlanFile(state.slots[0].file);
  }
}

/* ==================== 5. 视图 2：串口、探测与只读摸底 ==================== */
async function loadSerialPorts() {
  const res = await api("/api/ports");
  const sel = document.getElementById("serialPortSelect");
  const ports = res.ports || [];
  if (!ports.length) {
    sel.innerHTML = `<option value="">未检测到本机 COM 口</option>`;
    return;
  }
  sel.innerHTML = ports
    .map((p) => {
      const desc = [p.port_name, p.product || p.manufacturer || p.port_type].filter(Boolean).join(" · ");
      return `<option value="${esc(p.port_name)}">${esc(desc)}</option>`;
    })
    .join("");
}

async function runProbe() {
  const strip = document.getElementById("probeResultStrip");
  strip.innerHTML = `<span class="muted">正在探测通道提示符...</span>`;
  const res = await api("/api/probe", {
    method: "POST",
    body: JSON.stringify(buildTransportPayload()),
  });
  if (!res.ok) {
    strip.innerHTML = `<span class="tag tag-crit">探测失败</span> <span class="ml-8">${esc(res.error)}</span>`;
    return;
  }
  strip.innerHTML = `
    <span class="tag tag-ok">通道就绪</span>
    <span class="ml-8">类型：<code>${esc(res.transport)}</code></span>
    ${res.baud ? `<span class="ml-8">命中波特率：<code>${esc(res.baud)}</code></span>` : ""}
    <span class="ml-8">识别提示符：<code>${esc(res.prompt || "(无提示符)")}</code></span>
  `;
}

async function runDiscover(overrideExtraCmds = null) {
  const box = document.getElementById("discoverOutputArea");
  box.innerHTML = `<span class="muted">正在执行只读摸底（全部命令经双闸只读硬护栏校验）...</span>`;
  const rawExtra =
    overrideExtraCmds !== null ? overrideExtraCmds : document.getElementById("discoverExtraCmds").value;
  const extra_readonly_cmds = rawExtra
    .split(/[,\n]/)
    .map((s) => s.trim())
    .filter(Boolean);
  const sanitize = document.getElementById("discoverSanitizeCheck").checked;

  const res = await api("/api/discover", {
    method: "POST",
    body: JSON.stringify({
      ...buildTransportPayload(),
      extra_readonly_cmds,
      sanitize,
    }),
  });

  if (!res.ok) {
    box.innerHTML = `
      <div class="finding-row critical">
        <strong>${res.blocked ? "只读硬护栏已精准拦截危险/写命令" : "只读摸底未完成"}</strong>
        <div class="mt-6 mono">${esc(res.error || res.block_reason || "未知错误")}</div>
      </div>
    `;
    toast(res.error || "命令已被只读硬护栏拦截", true);
    return;
  }

  state.lastDiscover = res;
  if (res.detected_vendor_id && state.vendors.some((v) => v.id === res.detected_vendor_id)) {
    document.getElementById("hcVendorSelect").value = res.detected_vendor_id;
    document.getElementById("applyVendorSelect").value = res.detected_vendor_id;
  }

  const stepsHtml = (res.steps || [])
    .map(
      (st) => `
      <details class="raw-fold">
        <summary><code>${esc(st.command)}</code> · ${st.recognized ? "已识别" : "设备不支持已跳过"} (${st.duration_ms} ms)</summary>
        <pre class="cli-pre">${esc(st.output)}</pre>
      </details>`
    )
    .join("");

  box.className = "";
  box.innerHTML = `
    <div class="form-grid-4 mb-10">
      <div class="subcard"><span class="muted">识别品牌方言</span><div><strong>${esc(res.detected_vendor_id || "未知/通用")}</strong> (${esc(res.cli_family || "-")})</div></div>
      <div class="subcard"><span class="muted">主机名 / 提示符</span><div class="mono"><strong>${esc(res.hostname || "-")}</strong> · ${esc(res.prompt || "-")}</div></div>
      <div class="subcard"><span class="muted">型号线索</span><div class="mono"><strong>${esc(res.model_hint || "待人工核对铭牌")}</strong></div></div>
      <div class="subcard"><span class="muted">版本摘要</span><div>${esc(res.version_summary || "-")}</div></div>
    </div>
    <div class="subcard">
      <strong>只读探测回显明细（共 ${(res.steps || []).length} 步${sanitize ? " · 已自动脱敏" : ""}）</strong>
      ${stepsHtml || "<div class='muted mt-6'>无步骤输出</div>"}
    </div>
  `;
}

/* ==================== 6. 视图 3：只读一键体检 ==================== */
async function runHealthcheck() {
  const vendor_id = document.getElementById("hcVendorSelect").value || "huawei_vrp";
  const categories = Array.from(document.querySelectorAll("input[name='hcCat']:checked")).map((c) => c.value);
  const kw = document.getElementById("hcKeywordInput").value.trim();
  const listBox = document.getElementById("hcSectionsList");
  listBox.innerHTML = `<span class="muted">正在执行只读体检...</span>`;

  const res = await api("/api/healthcheck", {
    method: "POST",
    body: JSON.stringify({
      ...buildTransportPayload(),
      vendor_id,
      categories,
      keyword: kw || null,
    }),
  });

  if (!res.ok) {
    listBox.innerHTML = `<div class="finding-row critical">${esc(res.error || "体检失败")}</div>`;
    return;
  }

  state.lastHealthcheck = res;
  const counts = res.summary_counts || { critical: 0, warn: 0, ok: 0 };
  const statusMap = { critical: "高危异常", warn: "存在提醒", ok: "健康正常", healthy: "健康正常" };
  document.getElementById("hcOverallVal").textContent = statusMap[res.overall_status] || res.overall_status;
  document.getElementById("hcCritCount").textContent = String(counts.critical ?? 0);
  document.getElementById("hcWarnCount").textContent = String(counts.warn ?? 0);
  document.getElementById("hcOkCount").textContent = String(counts.ok ?? 0);

  const hitsBox = document.getElementById("hcKeywordHitsBox");
  const hits = res.keyword_hits || [];
  if (kw) {
    hitsBox.classList.remove("hidden");
    hitsBox.className = "card mt-14";
    hitsBox.innerHTML = `
      <strong>关键字 <code>${esc(kw)}</code> 归一化定位结果（命中 ${hits.length} 行）</strong>
      ${
        hits.length
          ? hits
              .map(
                (h) =>
                  `<div class="finding-row"><span class="tag">${esc(h.category)}</span> <code>${esc(h.command)}</code> 第 ${h.line_number} 行：<code class="ml-8">${esc(h.line)}</code></div>`
              )
              .join("")
          : `<div class="muted mt-6">未在本次回显中匹配到该 MAC / IP / 关键字。</div>`
      }
    `;
  } else {
    hitsBox.classList.add("hidden");
  }

  listBox.className = "mt-14";
  listBox.innerHTML = (res.sections || [])
    .map((sec) => {
      const badgeCls = sec.status === "critical" ? "tag-crit" : sec.status === "warn" ? "tag-warn" : "tag-ok";
      const findingsHtml = (sec.findings || [])
        .map(
          (f) => `
          <div class="finding-row ${esc(f.severity)}">
            <strong>[${esc(f.severity.toUpperCase())}] ${esc(f.message)}</strong>
            <div class="mono muted">命令: ${esc(f.command)} (第 ${f.line_number} 行) → ${esc(f.line)}</div>
          </div>`
        )
        .join("");
      return `
        <div class="hc-sec-card">
          <div class="slot-top">
            <strong>${esc(sec.title)} (${esc(sec.category)})</strong>
            <span class="tag ${badgeCls}">${esc(sec.status.toUpperCase())}</span>
          </div>
          <div class="muted mono">只读执行：${esc((sec.commands_run || []).join(" ; "))}</div>
          ${findingsHtml || `<div class="muted mt-6">未检出异常指标。</div>`}
          <details class="raw-fold">
            <summary>查看本项原始回显</summary>
            <pre class="cli-pre">${esc(sec.raw_output)}</pre>
          </details>
        </div>
      `;
    })
    .join("");
}

/* ==================== 7. 视图 4：防失联预审、三道保险下发、高亮 Diff 与竣工包 ==================== */
function getApplyCommandsList() {
  return document
    .getElementById("applyCommandsEditor")
    .value.split("\n")
    .map((s) => s.trimEnd())
    .filter((s) => s.trim().length > 0);
}

async function runPreflight() {
  const vendor_id = document.getElementById("applyVendorSelect").value || "huawei_vrp";
  const management_vlan = Number(document.getElementById("applyMgmtVlanInput").value) || 99;
  const commands = getApplyCommandsList();
  const box = document.getElementById("preflightResultBox");

  const res = await api("/api/preflight", {
    method: "POST",
    body: JSON.stringify({ vendor_id, management_vlan, commands }),
  });

  if (res.passed && (res.warn_count || 0) === 0) {
    box.innerHTML = `<div class="finding-row"><span class="tag tag-ok">预审通过</span> <span class="ml-8">未发现覆盖 Trunk 原 VLAN、误关管理口/VLAN ${management_vlan} 或删默认路由风险。</span></div>`;
  } else {
    box.innerHTML = (res.findings || [])
      .map(
        (f) => `
        <div class="finding-row ${esc(f.severity)}">
          <strong>[${f.severity === "critical" ? "防失联红线拦截" : "风险提醒"}] 第 ${f.line_index + 1} 行：${esc(f.title)}</strong>
          <div class="mono mt-6">命中命令：${esc(f.command)}</div>
          <div class="mt-6">${esc(f.detail)}</div>
          <div class="muted mt-6">安全建议：${esc(f.suggestion)}</div>
        </div>`
      )
      .join("");
  }
  return res;
}

function renderDiffReport(diffRes) {
  const box = document.getElementById("diffViewerBox");
  const badge = document.getElementById("diffStatsBadge");
  if (!diffRes || !diffRes.ok) {
    box.className = "diff-viewer empty-box";
    box.textContent = diffRes?.error || "暂无可对比的配置快照";
    return;
  }
  const st = diffRes.stats || { added: 0, removed: 0, unchanged: 0 };
  badge.textContent = `+${st.added} 新增 / -${st.removed} 移除 / ${st.unchanged} 未变`;
  box.className = "diff-viewer";
  box.innerHTML = (diffRes.lines || [])
    .map((ln) => {
      const cls = ln.tag === "insert" ? "diff-insert" : ln.tag === "delete" ? "diff-delete" : "";
      const sym = ln.tag === "insert" ? "+" : ln.tag === "delete" ? "-" : " ";
      return `<div class="diff-line ${cls}"><span class="diff-num">${ln.old_line ?? ""}</span><span class="diff-num">${ln.new_line ?? ""}</span><span>${sym}</span><span>${esc(ln.content.replace(/\r?\n$/, ""))}</span></div>`;
    })
    .join("");
}

async function refreshBackupsList() {
  const res = await api("/api/backups");
  const files = res.backups || [];
  const opts = files.map((f) => `<option value="${esc(f.name)}">${esc(f.name)} (${f.size_bytes} B)</option>`).join("");
  document.getElementById("backupBeforeSelect").innerHTML = `<option value="">选择历史改前快照...</option>` + opts;
  document.getElementById("backupAfterSelect").innerHTML = `<option value="">选择历史改后快照...</option>` + opts;
}

async function runApply(dry_run) {
  const commands = getApplyCommandsList();
  if (!commands.length) {
    toast("请先输入待下发的 CLI 命令", true);
    return;
  }

  // 下发前自动跑防失联红线预审
  const pf = await runPreflight();
  if (!dry_run && !pf.passed) {
    const goOn = confirm(
      `防失联红线预审检出 ${pf.critical_count} 项高危失联风险！\n强烈建议先按提示修正命令。确定仍要继续下发吗？`
    );
    if (!goOn) return;
  }

  const vendor_id = document.getElementById("applyVendorSelect").value || "huawei_vrp";
  const auto_activate = document.getElementById("applyAutoActivateCheck").checked;
  const vbox = document.getElementById("verifyReportBox");
  vbox.innerHTML = `<span class="muted">正在执行${dry_run ? "只读预演" : "配置下发与 after.cfg 生效核验"}...</span>`;

  const res = await api("/api/apply", {
    method: "POST",
    body: JSON.stringify({
      ...buildTransportPayload(),
      vendor_id,
      commands,
      auto_activate,
      dry_run,
    }),
  });

  if (!res.ok) {
    vbox.innerHTML = `<div class="finding-row critical">${esc(res.error || "下发执行失败")}</div>`;
    return;
  }

  state.lastApply = res;
  const vr = res.verify_report || {};
  const missing = vr.missing_items || [];
  const effective = vr.effective_items || [];
  const suggs = res.activation_suggestions || [];

  const diagBtn = document.getElementById("sendToAiDiagnoseBtn");
  diagBtn.classList.toggle("hidden", missing.length === 0 && !(vr.warnings || []).length);

  const suggHtml = suggs
    .map(
      (s) => `
      <div class="finding-row warn">
        <div class="slot-top">
          <strong>[外置规则提醒 · ${esc(s.scope_or_stage)}] ${esc((s.suggested_commands || []).join(" / "))}</strong>
          <button class="btn btn-xs" data-append-cmd="${esc((s.suggested_commands || [])[0] || "")}">追加到命令框</button>
        </div>
        <div>${esc(s.reason)} ${s.auto_executed ? "（已自动补发）" : "（待人工确认）"}</div>
      </div>`
    )
    .join("");

  const missHtml = missing
    .map(
      (m) => `
      <div class="finding-row critical">
        <strong>[未生效告警] <code>${esc(m.command)}</code></strong>
        <div class="mt-6">${esc(m.reason)}</div>
        ${m.raw_output ? `<pre class="cli-pre">${esc(m.raw_output)}</pre>` : ""}
      </div>`
    )
    .join("");

  vbox.className = "";
  vbox.innerHTML = `
    <div class="row-gap mb-10">
      <span class="tag ${dry_run ? "" : vr.all_effective ? "tag-ok" : "tag-crit"}">
        ${dry_run ? "Dry Run 预演完成" : vr.all_effective ? "全部预期配置已确认生效" : `检出 ${missing.length} 项配置未生效`}
      </span>
      ${vr.prompt_uncommitted ? `<span class="tag tag-warn">提示符含未提交标记 [*...]</span>` : ""}
      <span class="muted">已生效 ${effective.length} 项 · 建议动作 ${suggs.length} 项</span>
    </div>
    ${missHtml}
    ${suggHtml}
    ${
      effective.length
        ? `<div class="subcard mt-10"><strong>已在 after.cfg 确认生效条目：</strong><div class="mt-6 mono">${effective.map((c) => `<code>${esc(c)}</code>`).join(" ")}</div></div>`
        : ""
    }
  `;

  vbox.querySelectorAll("[data-append-cmd]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const cmd = btn.dataset.appendCmd;
      if (!cmd) return;
      const area = document.getElementById("applyCommandsEditor");
      area.value = area.value.trimEnd() + "\n" + cmd;
      toast(`已追加建议生效命令：${cmd}`);
    });
  });

  if (!dry_run && res.before_cfg != null && res.after_cfg != null) {
    const diffRes = await api("/api/diff", {
      method: "POST",
      body: JSON.stringify({ before_text: res.before_cfg, after_text: res.after_cfg }),
    });
    renderDiffReport(diffRes);
    await refreshBackupsList();
  }
}

async function exportHandoverZip() {
  const res = await api("/api/export-handover", {
    method: "POST",
    body: JSON.stringify({
      plan_file: state.activePlanFile || "plans/plan.example.json",
      before_cfg: state.lastApply?.before_cfg || null,
      after_cfg: state.lastApply?.after_cfg || null,
      verify_report: state.lastApply?.verify_report || null,
      healthcheck_report: state.lastHealthcheck || null,
      discover_report: state.lastDiscover || null,
      operator: "现场工程师",
      notes: "由 SwitchKit v2 生成项目竣工交付包",
    }),
  });
  const box = document.getElementById("handoverResultBox");
  box.classList.remove("hidden");
  if (!res.ok) {
    box.innerHTML = `<div class="finding-row critical">${esc(res.error || "导出竣工包失败")}</div>`;
    return;
  }
  box.innerHTML = `
    <div class="slot-top">
      <strong>竣工交付包已生成：<code>${esc(res.file_name)}</code> (${res.size_bytes} bytes)</strong>
      <a class="btn btn-primary btn-xs" href="${esc(res.download_url)}" download="${esc(res.file_name)}">下载 ZIP 交付包</a>
    </div>
    <div class="muted mono mt-6">包含条目：${esc((res.entries || []).join(" , "))}</div>
  `;
  toast(`竣工交付包已生成：${res.file_name}`);
}

/* ==================== 8. 视图 5：多配置 BYOK AI 设置、诊断、翻译与脱敏反馈 ==================== */
function fillAiFormFromProfile(p, isPreset = false) {
  state.editingProfileId = isPreset ? null : p.id;
  document.getElementById("aiIdInput").value = p.id || "";
  document.getElementById("aiNameInput").value = p.name || "";
  document.getElementById("aiProviderInput").value = p.provider || "custom";
  document.getElementById("aiBaseUrlInput").value = p.base_url || "";
  document.getElementById("aiModelInput").value = p.model || "";
  document.getElementById("aiTimeoutInput").value = p.timeout_sec ?? 30;
  document.getElementById("aiAllowEmptyKeyCheck").checked = !!p.allow_empty_key;
  document.getElementById("aiClearKeyCheck").checked = false;
  // API Key 输入框永远置空，绝不回填任何明文或伪密钥
  document.getElementById("aiKeyInput").value = "";

  const badge = document.getElementById("aiKeyMaskBadge");
  if (!isPreset && p.has_key) {
    badge.className = "tag tag-ok";
    badge.textContent = `已存本地密钥 (${p.key_masked})`;
  } else if (p.allow_empty_key) {
    badge.className = "tag tag-ok";
    badge.textContent = "本地免密钥模式";
  } else {
    badge.className = "tag";
    badge.textContent = "未配密钥（离线基础功能可用）";
  }
}

function renderAiSettings() {
  const s = state.aiSettings;
  document.getElementById("aiConfigStatusHint").textContent = s.config_exists
    ? `已读取本地 config.toml · 当前激活：${s.active_profile || "-"}`
    : "尚未创建 config.toml（未保存前零文件写入；离线基础功能照常可用）";

  const chips = document.getElementById("aiPresetChips");
  chips.innerHTML = (s.presets || [])
    .map((pr) => `<button class="preset-chip" data-preset-id="${esc(pr.id)}">${esc(pr.name)}</button>`)
    .join("");
  chips.querySelectorAll("[data-preset-id]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const pr = (s.presets || []).find((x) => x.id === btn.dataset.presetId);
      if (!pr) return;
      const existing = (s.profiles || []).find((x) => x.id === pr.id);
      fillAiFormFromProfile(existing || pr, !existing);
      toast(`已载入「${pr.name}」公开接口预设，API Key 请自行按需填写`);
    });
  });

  const list = document.getElementById("aiProfilesList");
  const profiles = s.profiles || [];
  list.innerHTML = profiles
    .map((p) => {
      const isAct = p.id === s.active_profile;
      const keyTag = p.has_key
        ? `<span class="tag tag-ok">${esc(p.key_masked)}</span>`
        : p.allow_empty_key
        ? `<span class="tag tag-ok">免密钥</span>`
        : `<span class="tag">无密钥</span>`;
      return `
        <div class="profile-item ${isAct ? "active" : ""}" data-prof-id="${esc(p.id)}">
          <div class="slot-top">
            <span>${esc(p.name)} ${isAct ? "· 当前激活" : ""}</span>
            ${keyTag}
          </div>
          <div class="muted mono">${esc(p.model)} · ${esc(p.timeout_sec)}s</div>
          <div class="muted mono">${esc(p.base_url)}</div>
        </div>
      `;
    })
    .join("");

  list.querySelectorAll("[data-prof-id]").forEach((el) => {
    el.addEventListener("click", async () => {
      const id = el.dataset.profId;
      const prof = profiles.find((x) => x.id === id);
      if (!prof) return;
      fillAiFormFromProfile(prof, false);
      if (s.config_exists && s.active_profile !== id) {
        const res = await api("/api/settings/ai", {
          method: "POST",
          body: JSON.stringify({ action: "set_active", active_profile: id }),
        });
        if (res.ok) {
          state.aiSettings = res;
          renderAiSettings();
          toast(`已切换当前激活模型为：${prof.name}`);
        }
      }
    });
  });

  const current = profiles.find((x) => x.id === s.active_profile) || profiles[0] || (s.presets || [])[0];
  if (current) fillAiFormFromProfile(current, false);
}

async function loadAiSettings() {
  const res = await api("/api/settings/ai");
  if (res.ok) {
    state.aiSettings = res;
    renderAiSettings();
  }
}

async function saveAiProfile() {
  const id = document.getElementById("aiIdInput").value.trim() || "custom-" + Date.now();
  const rawKey = document.getElementById("aiKeyInput").value.trim();
  const clear_key = document.getElementById("aiClearKeyCheck").checked;
  const profile = {
    id,
    name: document.getElementById("aiNameInput").value.trim() || id,
    provider: document.getElementById("aiProviderInput").value.trim() || "custom",
    base_url: document.getElementById("aiBaseUrlInput").value.trim(),
    model: document.getElementById("aiModelInput").value.trim(),
    timeout_sec: Number(document.getElementById("aiTimeoutInput").value) || 30,
    allow_empty_key: document.getElementById("aiAllowEmptyKeyCheck").checked,
    clear_key,
    keep_existing_key: !clear_key && rawKey === "",
  };
  if (rawKey !== "") {
    profile.api_key = rawKey;
  }

  const res = await api("/api/settings/ai", {
    method: "POST",
    body: JSON.stringify({
      action: "upsert",
      active_profile: id,
      profile,
    }),
  });
  if (!res.ok) {
    toast(res.error || "保存 AI 配置失败", true);
    return;
  }
  state.aiSettings = res;
  renderAiSettings();
  toast(`已保存配置「${profile.name}」至本地 config.toml 并设为激活`);
}

async function testAiConnection() {
  const box = document.getElementById("aiTestResultBox");
  box.innerHTML = `<span class="muted">正在测试模型接口连通性...</span>`;
  const rawKey = document.getElementById("aiKeyInput").value.trim();
  const payload = {
    profile_id: document.getElementById("aiIdInput").value.trim() || null,
    base_url: document.getElementById("aiBaseUrlInput").value.trim(),
    model: document.getElementById("aiModelInput").value.trim(),
    timeout_sec: Number(document.getElementById("aiTimeoutInput").value) || 30,
    allow_empty_key: document.getElementById("aiAllowEmptyKeyCheck").checked,
  };
  if (rawKey !== "") payload.api_key = rawKey;

  const res = await api("/api/ai/test", {
    method: "POST",
    body: JSON.stringify(payload),
  });
  if (res.offline_hint) {
    box.innerHTML = `<div class="finding-row warn"><strong>离线模式提示：</strong>${esc(res.message)}</div>`;
    return;
  }
  if (!res.ok) {
    box.innerHTML = `<div class="finding-row critical"><strong>连接未通过：</strong>${esc(res.error || "请求失败")}</div>`;
    return;
  }
  box.innerHTML = `<div class="finding-row"><span class="tag tag-ok">连接成功 · ${res.latency_ms} ms</span> <span class="ml-8 mono">${esc(res.model)}</span> <span class="ml-8">回复：${esc(res.reply_preview)}</span></div>`;
}

async function deleteAiProfile() {
  const id = document.getElementById("aiIdInput").value.trim();
  if (!id) return;
  if (!confirm(`确定删除已保存的模型配置「${id}」？`)) return;
  const res = await api("/api/settings/ai", {
    method: "POST",
    body: JSON.stringify({ action: "delete", profile: { id } }),
  });
  if (!res.ok) {
    toast(res.error || "删除配置失败", true);
    return;
  }
  state.aiSettings = res;
  renderAiSettings();
  toast(`已删除模型配置 ${id}`);
}

async function runAiDiagnose() {
  const box = document.getElementById("diagResultBox");
  box.innerHTML = `<span class="muted">正在脱敏并请求 AI 副驾诊断...</span>`;
  const res = await api("/api/ai/diagnose", {
    method: "POST",
    body: JSON.stringify({
      vendor_id: document.getElementById("diagVendorSelect").value,
      raw_echo: document.getElementById("diagEchoInput").value,
      help_output: document.getElementById("diagHelpInput").value,
      verify_report: state.lastApply?.verify_report || null,
    }),
  });
  if (res.offline_hint) {
    box.innerHTML = `<div class="finding-row warn">${esc(res.message)}</div>`;
    return;
  }
  if (!res.ok) {
    box.innerHTML = `<div class="finding-row critical">${esc(res.error || "AI 诊断请求失败")}</div>`;
    return;
  }
  const cmds = (res.suggested_commands || [])
    .map(
      (c) =>
        `<div class="finding-row warn"><code>${esc(c.command)}</code> <span class="tag tag-warn">需人工确认</span> <span class="muted ml-8">${esc(c.purpose || "")}</span></div>`
    )
    .join("");
  box.className = "mt-10";
  box.innerHTML = `
    <div class="subcard">
      <strong>诊断结论：${esc(res.summary)}</strong>
      <div class="mt-6">可能根因：${esc((res.causes || []).join("；") || "-")}</div>
      <div class="mt-6">${cmds}</div>
    </div>
  `;
}

async function runAiTranslate() {
  const box = document.getElementById("transResultBox");
  box.innerHTML = `<span class="muted">正在脱敏密钥并执行跨品牌配置翻译...</span>`;
  const res = await api("/api/ai/translate", {
    method: "POST",
    body: JSON.stringify({
      source_vendor: document.getElementById("transSourceVendor").value,
      target_vendor: document.getElementById("transTargetVendor").value,
      source_config: document.getElementById("transSourceInput").value,
    }),
  });
  if (res.offline_hint) {
    box.innerHTML = `<div class="finding-row warn">${esc(res.message)}</div>`;
    return;
  }
  if (!res.ok) {
    box.innerHTML = `<div class="finding-row critical">${esc(res.error || "配置翻译失败")}</div>`;
    return;
  }
  box.className = "mt-10";
  box.innerHTML = `
    <pre class="cli-pre">${esc(res.translated_config)}</pre>
    <div class="muted mt-6">迁移说明：${esc((res.notes || []).join("；"))}</div>
  `;
}

async function exportFeedbackZip() {
  const box = document.getElementById("fbResultBox");
  const res = await api("/api/export-feedback", {
    method: "POST",
    body: JSON.stringify({
      vendor_hint: document.getElementById("fbVendorHint").value.trim(),
      model_hint: document.getElementById("fbModelHint").value.trim(),
      issue_note: document.getElementById("fbIssueNote").value.trim(),
      discover_log: state.lastDiscover ? JSON.stringify(state.lastDiscover, null, 2) : null,
      healthcheck_log: state.lastHealthcheck ? JSON.stringify(state.lastHealthcheck, null, 2) : null,
      unapplied_log: state.lastApply ? JSON.stringify(state.lastApply.verify_report, null, 2) : null,
    }),
  });
  if (!res.ok) {
    box.innerHTML = `<div class="finding-row critical">${esc(res.error || "导出脱敏反馈包失败")}</div>`;
    return;
  }
  box.innerHTML = `
    <div class="finding-row">
      <div class="slot-top">
        <span>已生成全脱敏反馈包：<code>${esc(res.file_name)}</code> (${res.size_bytes} bytes)</span>
        <a class="btn btn-primary btn-xs" href="${esc(res.download_url)}" download="${esc(res.file_name)}">下载脱敏 ZIP</a>
      </div>
    </div>
  `;
  toast(`脱敏反馈包已生成：${res.file_name}`);
}

async function checkGithubUpdate() {
  const banner = document.getElementById("updateCheckBanner");
  banner.classList.remove("hidden");
  banner.innerHTML = `<span class="muted">正在只读查询 AgileAim/SwitchKit GitHub Releases...</span>`;
  const res = await api("/api/update/check");
  banner.innerHTML = `
    <div class="slot-top">
      <div>
        <strong>当前版本：v${esc(res.current_version || "0.1.0")}</strong>
        <span class="ml-8">${esc(res.message || "")}</span>
      </div>
      <span class="tag ${res.has_update ? "tag-warn" : "tag-ok"}">${res.has_update ? `发现新版本 ${esc(res.latest_version)}` : res.offline ? "离线/无远端变更" : "已是最新"}</span>
    </div>
  `;
}

/* ==================== 9. 事件绑定与初始化 ==================== */
function bindEvents() {
  // 导航与快捷键 Alt+1..5
  document.querySelectorAll(".nav-item[data-view]").forEach((btn) => {
    btn.addEventListener("click", () => switchView(btn.dataset.view));
  });
  window.addEventListener("keydown", (e) => {
    if (e.altKey && ["1", "2", "3", "4", "5"].includes(e.key)) {
      const map = ["plans", "connect", "health", "apply", "ai"];
      switchView(map[Number(e.key) - 1]);
    }
  });

  // 主题切换
  document.querySelectorAll(".seg-btn[data-theme-pref]").forEach((btn) => {
    btn.addEventListener("click", () => setThemePreference(btn.dataset.themePref));
  });

  // 顶栏按钮
  document.getElementById("connPillBtn").addEventListener("click", () => switchView("connect"));
  document.getElementById("openBrowserBtn").addEventListener("click", async () => {
    const r = await api("/api/open-browser", { method: "POST" });
    toast(r.ok ? `已在系统浏览器打开 ${r.url}` : r.error || "打开浏览器失败", !r.ok);
  });
  document.getElementById("globalRefreshBtn").addEventListener("click", async () => {
    await Promise.all([loadHealth(), loadVendors(), loadPlans(true), loadSerialPorts(), refreshBackupsList()]);
    toast("本地状态已刷新");
  });

  // 方案子标签页与增删存导
  document.querySelectorAll("#planEditModeTabs .sub-tab").forEach((tab) => {
    tab.addEventListener("click", () => {
      document.querySelectorAll("#planEditModeTabs .sub-tab").forEach((t) => t.classList.remove("active"));
      tab.classList.add("active");
      const mode = tab.dataset.planTab;
      document.getElementById("planPaneVisual").classList.toggle("active", mode === "visual");
      document.getElementById("planPaneJson").classList.toggle("active", mode === "json");
      document.getElementById("planPaneVendors").classList.toggle("active", mode === "vendors");
      if (mode === "visual") {
        try {
          state.planObj = JSON.parse(document.getElementById("planJsonEditor").value);
          syncVisualFromPlanObj();
        } catch {}
      }
    });
  });

  ["pfProject", "pfSite", "pfMgmtVlan", "pfUpdated"].forEach((id) => {
    document.getElementById(id).addEventListener("input", pullPlanObjFromVisual);
  });

  document.getElementById("addVlanRowBtn").addEventListener("click", () => {
    if (!state.planObj) state.planObj = { vlans: [], devices: [] };
    if (!Array.isArray(state.planObj.vlans)) state.planObj.vlans = [];
    state.planObj.vlans.push({ id: 100, name: "NEW_VLAN", subnet: "192.168.100.0/24", gateway: "192.168.100.1", note: "" });
    syncEditorAndVisual();
  });

  document.getElementById("addDeviceRowBtn").addEventListener("click", () => {
    if (!state.planObj) state.planObj = { vlans: [], devices: [] };
    if (!Array.isArray(state.planObj.devices)) state.planObj.devices = [];
    state.planObj.devices.push({
      id: "sw-" + (state.planObj.devices.length + 1),
      hostname: "ACC-SW-" + (state.planObj.devices.length + 1),
      role: "access",
      vendor: "huawei_vrp",
      model: "S5735",
      mgmt_ip: "192.168.99.20",
      baud: 9600,
    });
    syncEditorAndVisual();
  });

  document.getElementById("savePlanBtn").addEventListener("click", async () => {
    if (!state.activePlanFile) return;
    const text = document.getElementById("planJsonEditor").value;
    const res = await api("/api/plans", { method: "POST", body: JSON.stringify({ file: state.activePlanFile, text }) });
    if (!res.ok) {
      toast(res.error || "保存方案失败", true);
      return;
    }
    try {
      state.planObj = JSON.parse(text);
      syncVisualFromPlanObj();
    } catch {}
    await Promise.all([loadHealth(), loadPlans(true)]);
    toast(`已保存方案 ${res.file}`);
  });

  document.getElementById("createPlanBtn").addEventListener("click", async () => {
    let name = document.getElementById("newPlanNameInput").value.trim();
    if (!name) {
      toast("请先输入新方案文件名", true);
      return;
    }
    if (!name.toLowerCase().endsWith(".json")) name += ".json";
    const plan = {
      project: name.replace(/\.json$/i, ""),
      site: "新建弱电间",
      updated: new Date().toISOString().slice(0, 10),
      management_vlan: 99,
      vlans: [{ id: 10, name: "OFFICE", subnet: "192.168.10.0/24", gateway: "192.168.10.1", note: "办公网" }],
      devices: [],
      links: [],
    };
    const res = await api("/api/plans", { method: "POST", body: JSON.stringify({ file: name, plan }) });
    if (!res.ok) {
      toast(res.error || "新建失败", true);
      return;
    }
    document.getElementById("newPlanNameInput").value = "";
    state.activePlanFile = res.file;
    await Promise.all([loadHealth(), loadPlans(true)]);
    await openPlanFile(res.file);
    toast(`已创建并打开 ${res.file}`);
  });

  document.getElementById("deletePlanBtn").addEventListener("click", async () => {
    if (!state.activePlanFile) return;
    if (!confirm(`确定删除方案槽位 ${state.activePlanFile} ？`)) return;
    const res = await api("/api/plan/delete", { method: "POST", body: JSON.stringify({ file: state.activePlanFile }) });
    if (!res.ok) {
      toast(res.error || "删除失败", true);
      return;
    }
    state.activePlanFile = null;
    await Promise.all([loadHealth(), loadPlans(false)]);
    toast(`已删除 ${res.file}`);
  });

  document.getElementById("exportPlanJsonBtn").addEventListener("click", () => {
    const text = document.getElementById("planJsonEditor").value;
    if (!text) return;
    const blob = new Blob([text], { type: "application/json;charset=utf-8" });
    const a = document.createElement("a");
    a.href = URL.createObjectURL(blob);
    a.download = (state.activePlanFile || "plan.json").split("/").pop();
    a.click();
    URL.revokeObjectURL(a.href);
  });

  async function importFileObj(file) {
    if (!file) return;
    const text = await file.text();
    const res = await api("/api/plans", { method: "POST", body: JSON.stringify({ file: file.name, text }) });
    if (!res.ok) {
      toast(res.error || "导入 JSON 失败", true);
      return;
    }
    state.activePlanFile = res.file;
    await Promise.all([loadHealth(), loadPlans(true)]);
    await openPlanFile(res.file);
    toast(`已导入方案槽位 ${res.file}`);
  }

  document.getElementById("importPlanFileInput").addEventListener("change", (e) => {
    importFileObj(e.target.files?.[0]);
    e.target.value = "";
  });

  const dz = document.getElementById("planDropZone");
  dz.addEventListener("dragover", (e) => {
    e.preventDefault();
    dz.classList.add("dragover");
  });
  dz.addEventListener("dragleave", () => dz.classList.remove("dragover"));
  dz.addEventListener("drop", (e) => {
    e.preventDefault();
    dz.classList.remove("dragover");
    importFileObj(e.dataTransfer?.files?.[0]);
  });

  // 连接与摸底事件
  document.querySelectorAll("#transportKindTabs .sub-tab").forEach((b) => {
    b.addEventListener("click", () => setTransportKind(b.dataset.transport));
  });
  ["mockScenarioSelect", "serialPortSelect", "serialBaudSelect", "sshHostInput"].forEach((id) => {
    document.getElementById(id).addEventListener("change", refreshConnSummaryPill);
    document.getElementById(id).addEventListener("input", refreshConnSummaryPill);
  });
  document.getElementById("quickMockToggleBtn").addEventListener("click", () => {
    setTransportKind("mock");
    toast("已切换至离线 Mock 模拟机模式");
  });
  document.getElementById("refreshPortsBtn").addEventListener("click", loadSerialPorts);
  document.getElementById("runProbeBtn").addEventListener("click", runProbe);
  document.getElementById("runDiscoverBtn").addEventListener("click", () => runDiscover(null));
  document.getElementById("testGuardrailBlockBtn").addEventListener("click", () => runDiscover("system-view"));

  // 只读体检事件
  document.getElementById("runHealthcheckBtn").addEventListener("click", runHealthcheck);
  document.getElementById("fillSampleMacBtn").addEventListener("click", () => {
    document.getElementById("hcKeywordInput").value = "00:E0:FC:12:34:56";
  });

  // 安全下发与 Diff 事件
  document.getElementById("tplHuaweiUncommittedBtn").addEventListener("click", () => {
    setTransportKind("mock");
    document.getElementById("mockScenarioSelect").value = "huawei_two_phase";
    refreshConnSummaryPill();
    document.getElementById("applyVendorSelect").value = "huawei_vrp";
    document.getElementById("applyAutoActivateCheck").checked = false;
    document.getElementById("applyCommandsEditor").value = [
      "system-view",
      "vlan 200",
      "traffic-policy TP-OFFICE inbound",
    ].join("\n");
    toast("已填入华为两阶段未提交 + 策略未生效演示命令");
  });

  document.getElementById("tplCiscoLockoutBtn").addEventListener("click", () => {
    document.getElementById("applyVendorSelect").value = "cisco_ios";
    document.getElementById("applyMgmtVlanInput").value = "99";
    document.getElementById("applyCommandsEditor").value = [
      "configure terminal",
      "interface GigabitEthernet1/0/24",
      "switchport trunk allowed vlan 10,20",
      "interface Vlan99",
      "shutdown",
    ].join("\n");
    runPreflight();
  });

  document.getElementById("runPreflightBtn").addEventListener("click", runPreflight);
  document.getElementById("runDryRunBtn").addEventListener("click", () => runApply(true));
  document.getElementById("runLiveApplyBtn").addEventListener("click", () => runApply(false));
  document.getElementById("refreshBackupsBtn").addEventListener("click", refreshBackupsList);
  document.getElementById("compareBackupsBtn").addEventListener("click", async () => {
    const before_file = document.getElementById("backupBeforeSelect").value;
    const after_file = document.getElementById("backupAfterSelect").value;
    if (!before_file || !after_file) {
      toast("请先在下拉框选择两个要对比的快照文件", true);
      return;
    }
    const res = await api("/api/diff", { method: "POST", body: JSON.stringify({ before_file, after_file }) });
    renderDiffReport(res);
  });
  document.getElementById("exportHandoverBtn").addEventListener("click", exportHandoverZip);

  document.getElementById("sendToAiDiagnoseBtn").addEventListener("click", () => {
    if (state.lastApply) {
      document.getElementById("diagVendorSelect").value = state.lastApply.vendor_id || "huawei_vrp";
      const echoes = (state.lastApply.steps || [])
        .map((s) => `$ ${s.command}\n${s.raw_output}`)
        .join("\n---\n");
      document.getElementById("diagEchoInput").value = echoes;
    }
    switchView("ai");
    toast("已将未生效回显与核验上下文带入 AI 副驾诊断面板");
  });

  // AI 副驾与设置事件
  document.getElementById("newCustomProfileBtn").addEventListener("click", () => {
    fillAiFormFromProfile(
      {
        id: "custom-" + Math.floor(Date.now() / 1000),
        name: "自定义 OpenAI 兼容网关",
        provider: "custom",
        base_url: "https://api.example.com/v1",
        model: "custom-model-id",
        timeout_sec: 30,
        allow_empty_key: false,
      },
      true
    );
  });
  document.getElementById("saveAiProfileBtn").addEventListener("click", saveAiProfile);
  document.getElementById("testAiConnBtn").addEventListener("click", testAiConnection);
  document.getElementById("deleteAiProfileBtn").addEventListener("click", deleteAiProfile);
  document.getElementById("runAiDiagnoseBtn").addEventListener("click", runAiDiagnose);
  document.getElementById("runAiTranslateBtn").addEventListener("click", runAiTranslate);
  document.getElementById("runExportFeedbackBtn").addEventListener("click", exportFeedbackZip);
  document.getElementById("exportFeedbackModalBtn").addEventListener("click", () => {
    document.getElementById("feedbackSection").scrollIntoView({ behavior: "smooth" });
  });
  document.getElementById("checkUpdateBtn").addEventListener("click", checkGithubUpdate);
}

(async function init() {
  setThemePreference(localStorage.getItem("switchkit_v2_theme_pref") || "system");
  bindEvents();
  refreshConnSummaryPill();
  try {
    await Promise.all([
      loadHealth(),
      loadVendors(),
      loadPlans(false),
      loadSerialPorts(),
      refreshBackupsList(),
      loadAiSettings(),
    ]);
  } catch (e) {
    toast("初始化连接本地服务异常：" + e.message, true);
  }
})();
