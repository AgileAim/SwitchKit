let activeFile = null;
let cachedSlots = [];

function esc(value) {
  return String(value ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function setStatus(msg, isError = false) {
  const el = document.getElementById("planStatus");
  el.textContent = msg;
  el.className = "status-bar " + (isError ? "status-err" : "status-ok");
}

async function api(url, options = {}) {
  const resp = await fetch(url, {
    headers: { "Content-Type": "application/json" },
    ...options,
  });
  return resp.json();
}

function applyTheme(theme) {
  document.documentElement.setAttribute("data-theme", theme);
  localStorage.setItem("switchkit_v2_theme", theme);
  document.getElementById("themeBtn").textContent = theme === "dark" ? "浅色主题" : "深色主题";
}

async function loadHealth() {
  const h = await api("/api/health");
  const modeLabel = h.mode === "desktop" ? "桌面模式" : "网页模式";
  document.getElementById("modeBadge").textContent = modeLabel;
  const metaEl = document.getElementById("serverMeta");
  metaEl.textContent = h.compat_notice ? h.compat_notice : `本地服务：${h.url}`;
  metaEl.title = `本地服务：${h.url}`;
  document.getElementById("dataDirVal").textContent = h.data_dir || "-";
  document.getElementById("plansCountVal").textContent = String(h.plans_count ?? 0);
  document.getElementById("vendorsCountVal").textContent = String(h.vendors_count ?? 0);
  document.getElementById("healthStatusVal").textContent = h.ok ? `v${h.version} · 正常` : "异常";
}

function renderSlots() {
  const grid = document.getElementById("slotsGrid");
  if (!cachedSlots.length) {
    grid.innerHTML = `<div class="muted">当前 plans/ 目录尚无规划文件。</div>`;
    return;
  }
  grid.innerHTML = cachedSlots
    .map((s) => {
      const cls = s.file === activeFile ? "slot-card active" : "slot-card";
      const badge = s.is_example ? `<span class="tag">示例</span>` : `<span class="tag ok">项目</span>`;
      return `
        <div class="${cls}" data-file="${esc(s.file)}">
          <div class="slot-title"><span>${esc(s.project)}</span>${badge}</div>
          <div class="muted">${esc(s.site || "未填站点")} · ${s.devices} 台设备 · ${s.vlans} 个 VLAN</div>
          <div class="muted mono">${esc(s.file)}</div>
        </div>
      `;
    })
    .join("");

  grid.querySelectorAll(".slot-card").forEach((card) => {
    card.addEventListener("click", () => openPlan(card.dataset.file));
  });
}

function renderPreview(text) {
  const pane = document.getElementById("planPreview");
  try {
    const obj = JSON.parse(text);
    const vlans = Array.isArray(obj.vlans) ? obj.vlans : [];
    const devices = Array.isArray(obj.devices) ? obj.devices : [];
    const vlanRows = vlans
      .map((v) => `<tr><td>${esc(v.id)}</td><td>${esc(v.name)}</td><td>${esc(v.subnet || "-")}</td></tr>`)
      .join("");
    const devRows = devices
      .map((d) => `<tr><td>${esc(d.hostname || d.id)}</td><td>${esc(d.vendor || "-")}</td><td>${esc(d.mgmt_ip || "-")}</td></tr>`)
      .join("");
    pane.innerHTML = `
      <h4>基本信息</h4>
      <div class="kv-line">项目：<strong>${esc(obj.project || "-")}</strong> · 站点：${esc(obj.site || "-")} · 管理 VLAN：${esc(obj.management_vlan ?? "-")}</div>
      <h4>VLAN 列表 (${vlans.length})</h4>
      <table><thead><tr><th>ID</th><th>名称</th><th>网段</th></tr></thead><tbody>${vlanRows || "<tr><td colspan='3'>无</td></tr>"}</tbody></table>
      <h4>设备清单 (${devices.length})</h4>
      <table><thead><tr><th>主机名</th><th>品牌方言</th><th>管理 IP</th></tr></thead><tbody>${devRows || "<tr><td colspan='3'>无</td></tr>"}</tbody></table>
    `;
  } catch (e) {
    pane.innerHTML = `<div class="status-err">JSON 解析失败：${esc(e.message)}</div>`;
  }
}

async function openPlan(file) {
  const res = await api("/api/plan?file=" + encodeURIComponent(file));
  if (!res.ok) {
    setStatus(res.error || "加载方案失败", true);
    return;
  }
  activeFile = res.file;
  document.getElementById("activePlanTitle").textContent = res.file;
  const slot = cachedSlots.find((s) => s.file === res.file);
  document.getElementById("activePlanMeta").textContent = slot && slot.is_example ? "（受保护示例模板，不可删除）" : "";
  document.getElementById("planEditor").value = res.text;
  document.getElementById("savePlanBtn").disabled = false;
  document.getElementById("deletePlanBtn").disabled = !!(slot && slot.is_example);
  renderSlots();
  renderPreview(res.text);
  setStatus(`已加载 ${res.file}`);
}

async function loadPlans(keepActive = true) {
  const res = await api("/api/plans");
  cachedSlots = res.slots || [];
  renderSlots();
  if (keepActive && activeFile && cachedSlots.some((s) => s.file === activeFile)) {
    return;
  }
  if (cachedSlots.length > 0) {
    await openPlan(cachedSlots[0].file);
  } else {
    activeFile = null;
    document.getElementById("activePlanTitle").textContent = "未选择方案";
    document.getElementById("planEditor").value = "";
    document.getElementById("savePlanBtn").disabled = true;
    document.getElementById("deletePlanBtn").disabled = true;
  }
}

async function loadVendors() {
  const res = await api("/api/vendors");
  const list = document.getElementById("vendorsList");
  const vendors = res.vendors || [];
  if (!vendors.length) {
    list.innerHTML = `<div class="muted">未在 vendors/ 目录加载到品牌规则包。</div>`;
    return;
  }
  list.innerHTML = vendors
    .map((v) => {
      const ap = v.activation_policy || {};
      const actions = (ap.device_actions || [])
        .map((a) => `<code>${esc(a.command)}</code>(${esc(a.stage)})`)
        .join("、");
      const viewRules = (ap.view_rules || [])
        .map((r) => `${esc(r.scope)}: ${(r.required_actions || []).map((c) => `<code>${esc(c)}</code>`).join("/")}`)
        .join("；");
      const promptSignals = (ap.unapplied_signals?.prompt_patterns || []).length;
      const outSignals = (ap.unapplied_signals?.output_patterns || []).length;
      const verifyCmd = ap.post_apply_verify?.fetch_running_cmd || "-";
      const phaseTag = ap.two_phase_commit
        ? `<span class="tag warn">两阶段提交</span>`
        : `<span class="tag ok">常规/按视图生效</span>`;
      return `
        <div class="vendor-card">
          <div class="vendor-head">
            <span class="vendor-name">${esc(v.name)}</span>
            ${phaseTag}
          </div>
          <div class="vendor-meta mono">${esc(v.id)} · cli_family=${esc(v.cli_family)} · baud=${esc(v.default_baud)}</div>
          <div class="vendor-summary">${esc(ap.summary || "")}</div>
          <div class="kv-line"><strong>设备级动作：</strong>${actions || "无"}</div>
          <div class="kv-line"><strong>子视图规则：</strong>${viewRules || "无"}</div>
          <div class="kv-line"><strong>未生效监测：</strong>提示符规则 ${promptSignals} 条 / 回显规则 ${outSignals} 条</div>
          <div class="kv-line"><strong>改后核验：</strong><code>${esc(verifyCmd)}</code></div>
        </div>
      `;
    })
    .join("");
}

async function saveCurrentPlan() {
  if (!activeFile) return;
  const text = document.getElementById("planEditor").value;
  const res = await api("/api/plans", {
    method: "POST",
    body: JSON.stringify({ file: activeFile, text }),
  });
  if (!res.ok) {
    setStatus(res.error || "保存失败", true);
    return;
  }
  renderPreview(text);
  await loadHealth();
  await loadPlans(true);
  setStatus(`已保存 ${res.file}`);
}

async function createBlankPlan() {
  let name = document.getElementById("newPlanName").value.trim();
  if (!name) {
    setStatus("请先输入新方案文件名，例如 site_a.json", true);
    return;
  }
  if (!name.toLowerCase().endsWith(".json")) name += ".json";
  const blank = {
    project: name.replace(/\.json$/i, ""),
    site: "待填写",
    updated: new Date().toISOString().slice(0, 10),
    management_vlan: 99,
    vlans: [],
    devices: [],
    links: [],
  };
  const res = await api("/api/plans", {
    method: "POST",
    body: JSON.stringify({ file: name, plan: blank }),
  });
  if (!res.ok) {
    setStatus(res.error || "创建失败", true);
    return;
  }
  document.getElementById("newPlanName").value = "";
  activeFile = res.file;
  await loadHealth();
  await loadPlans(true);
  await openPlan(res.file);
}

async function deleteCurrentPlan() {
  if (!activeFile) return;
  if (!confirm(`确定删除 ${activeFile} ？`)) return;
  const res = await api("/api/plan/delete", {
    method: "POST",
    body: JSON.stringify({ file: activeFile }),
  });
  if (!res.ok) {
    setStatus(res.error || "删除失败", true);
    return;
  }
  activeFile = null;
  await loadHealth();
  await loadPlans(false);
  setStatus(`已删除 ${res.file}`);
}

async function importJsonFile(fileObj) {
  if (!fileObj) return;
  const text = await fileObj.text();
  const res = await api("/api/plans", {
    method: "POST",
    body: JSON.stringify({ file: fileObj.name, text }),
  });
  if (!res.ok) {
    setStatus(res.error || "导入失败", true);
    return;
  }
  activeFile = res.file;
  await loadHealth();
  await loadPlans(true);
  await openPlan(res.file);
  setStatus(`已导入 ${res.file}`);
}

document.getElementById("openBrowserBtn").addEventListener("click", async () => {
  const res = await api("/api/open-browser", { method: "POST" });
  if (res.ok) {
    setStatus(`已在系统默认浏览器打开：${res.url}`);
  } else {
    setStatus(res.error || "打开浏览器失败", true);
  }
});

document.getElementById("refreshBtn").addEventListener("click", async () => {
  await Promise.all([loadHealth(), loadPlans(true), loadVendors()]);
  setStatus("已刷新数据");
});

document.getElementById("themeBtn").addEventListener("click", () => {
  const cur = document.documentElement.getAttribute("data-theme") || "light";
  applyTheme(cur === "dark" ? "light" : "dark");
});

document.getElementById("savePlanBtn").addEventListener("click", saveCurrentPlan);
document.getElementById("createPlanBtn").addEventListener("click", createBlankPlan);
document.getElementById("deletePlanBtn").addEventListener("click", deleteCurrentPlan);
document.getElementById("importJsonInput").addEventListener("change", (ev) => {
  const f = ev.target.files?.[0];
  importJsonFile(f);
  ev.target.value = "";
});

(async () => {
  applyTheme(localStorage.getItem("switchkit_v2_theme") || "light");
  try {
    await Promise.all([loadHealth(), loadPlans(false), loadVendors()]);
  } catch (e) {
    setStatus("初始化加载失败：" + e.message, true);
  }
})();
