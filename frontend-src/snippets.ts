/* SwitchKit — 快捷排查命令片段（8 厂商 x 5+ 高频只读场景 + 本地自定义） */
import { $qsa, $setVal, $val } from "./dom";
import { state } from "./state";
import { translateText } from "./i18n";
import { copyPlainText, esc, toast } from "./ui-utils";

export interface SnippetItem {
  label: string;
  command: string;
}

export interface ResolvedSnippetItem extends SnippetItem {
  custom: boolean;
  customIdx?: number;
}

const CUSTOM_SNIPPETS_KEY = "switchkit_v2_custom_snippets";

export const BUILTIN_SNIPPETS: Record<string, SnippetItem[]> = {
  huawei_vrp: [
    { label: "查接口状态", command: "display interface brief" },
    { label: "查光模块功率", command: "display transceiver verbose" },
    { label: "查 MAC / ARP", command: "display mac-address" },
    { label: "查生成树 / 环路", command: "display stp brief" },
    { label: "查 CPU / 内存", command: "display cpu-usage" },
  ],
  h3c_comware: [
    { label: "查接口状态", command: "display interface brief" },
    { label: "查光模块功率", command: "display transceiver diagnosis interface" },
    { label: "查 MAC / ARP", command: "display mac-address" },
    { label: "查生成树 / 环路", command: "display stp brief" },
    { label: "查 CPU / 内存", command: "display cpu-usage" },
  ],
  cisco_ios: [
    { label: "查接口状态", command: "show interfaces status" },
    { label: "查光模块功率", command: "show interfaces transceiver detail" },
    { label: "查 MAC / ARP", command: "show mac address-table" },
    { label: "查生成树 / 环路", command: "show spanning-tree summary" },
    { label: "查 CPU / 内存", command: "show processes cpu sorted" },
  ],
  ruijie_os: [
    { label: "查接口状态", command: "show interfaces status" },
    { label: "查光模块功率", command: "show interfaces transceiver" },
    { label: "查 MAC / ARP", command: "show mac-address-table" },
    { label: "查生成树 / 环路", command: "show spanning-tree summary" },
    { label: "查 CPU / 内存", command: "show cpu" },
  ],
  tplink_jetstream: [
    { label: "查接口状态", command: "show interface status" },
    { label: "查光模块功率", command: "show fiber-module ddm" },
    { label: "查 MAC / ARP", command: "show mac address-table" },
    { label: "查生成树 / 环路", command: "show spanning-tree active" },
    { label: "查 CPU / 内存", command: "show system-info" },
  ],
  zte_ros: [
    { label: "查接口状态", command: "show interface brief" },
    { label: "查光模块功率", command: "show optical-module info" },
    { label: "查 MAC / ARP", command: "show mac" },
    { label: "查生成树 / 环路", command: "show spanning-tree" },
    { label: "查 CPU / 内存", command: "show processor" },
  ],
  maipu_os: [
    { label: "查接口状态", command: "show interface brief" },
    { label: "查光模块功率", command: "show interface transceiver" },
    { label: "查 MAC / ARP", command: "show mac-address-table" },
    { label: "查生成树 / 环路", command: "show spanning-tree brief" },
    { label: "查 CPU / 内存", command: "show cpu" },
  ],
  generic_cli: [
    { label: "查接口状态", command: "show interface brief" },
    { label: "查光模块功率", command: "show transceiver" },
    { label: "查 MAC / ARP", command: "show mac address-table" },
    { label: "查生成树 / 环路", command: "show spanning-tree" },
    { label: "查 CPU / 内存", command: "show version" },
  ],
};

export function loadCustomSnippets(): Record<string, SnippetItem[]> {
  try {
    const raw: unknown = JSON.parse(localStorage.getItem(CUSTOM_SNIPPETS_KEY) || "{}");
    return raw && typeof raw === "object" && !Array.isArray(raw) ? (raw as Record<string, SnippetItem[]>) : {};
  } catch {
    return {};
  }
}

export function saveCustomSnippets(map: Record<string, SnippetItem[]>): void {
  try {
    localStorage.setItem(CUSTOM_SNIPPETS_KEY, JSON.stringify(map));
  } catch {}
}

export function getSnippetsForVendor(vendorId: string): ResolvedSnippetItem[] {
  const vid = vendorId && BUILTIN_SNIPPETS[vendorId] ? vendorId : "huawei_vrp";
  const builtins: ResolvedSnippetItem[] = (BUILTIN_SNIPPETS[vid] || []).map((item) => ({
    ...item,
    custom: false,
  }));
  const customMap = loadCustomSnippets();
  const customs: ResolvedSnippetItem[] = (Array.isArray(customMap[vid]) ? customMap[vid] : []).map(
    (item, idx) => ({
      ...item,
      custom: true,
      customIdx: idx,
    })
  );
  return [...builtins, ...customs];
}

export function renderSnippetsBar(onSwitchView: (viewId: string) => void): void {
  const grid = document.getElementById("snippetsGrid");
  const badge = document.getElementById("snippetsVendorBadge");
  if (!grid || !badge) return;
  const vendorId = $val("hcVendorSelect", "huawei_vrp") || "huawei_vrp";
  const vendorObj = state.vendors.find((v) => v.id === vendorId);
  badge.textContent = vendorObj?.name ?? vendorId;

  const list = getSnippetsForVendor(vendorId);
  grid.innerHTML = list
    .map(
      (item, idx) => `
      <div class="snippet-chip">
        <div class="snippet-top">
          <strong>${esc(translateText(item.label))}</strong>
          ${item.custom ? `<span class="tag tag-ok">自定义</span>` : ""}
        </div>
        <div class="snippet-cmd">${esc(item.command)}</div>
        <div class="snippet-actions">
          <button class="btn btn-xs btn-primary" type="button" data-snip-use="${idx}">带入只读检查</button>
          <button class="btn btn-xs" type="button" data-snip-copy="${idx}">复制</button>
          ${item.custom ? `<button class="btn btn-xs btn-danger" type="button" data-snip-del="${item.customIdx}">删除</button>` : ""}
        </div>
      </div>`
    )
    .join("");

  $qsa("[data-snip-use]", grid).forEach((btn) => {
    btn.addEventListener("click", () => {
      const item = list[Number(btn.dataset.snipUse)];
      if (!item) return;
      $setVal("discoverExtraCmds", item.command);
      onSwitchView("connect");
      toast(`已将「${item.label}」带入只读检查输入框`);
    });
  });
  $qsa("[data-snip-copy]", grid).forEach((btn) => {
    btn.addEventListener("click", () => {
      const item = list[Number(btn.dataset.snipCopy)];
      if (item) void copyPlainText(item.command, `已复制命令：${item.command}`);
    });
  });
  $qsa("[data-snip-del]", grid).forEach((btn) => {
    btn.addEventListener("click", () => {
      const delIdx = Number(btn.dataset.snipDel);
      const map = loadCustomSnippets();
      if (!Array.isArray(map[vendorId])) return;
      map[vendorId].splice(delIdx, 1);
      saveCustomSnippets(map);
      renderSnippetsBar(onSwitchView);
      toast("已删除自定义片段");
    });
  });
}

export function addCustomSnippet(onSwitchView: (viewId: string) => void): void {
  const vendorId = $val("hcVendorSelect", "huawei_vrp") || "huawei_vrp";
  const label = $val("newSnippetLabel").trim();
  const command = $val("newSnippetCmd").trim();
  if (!label || !command) {
    toast("请填写片段名称和只读命令", true);
    return;
  }
  const map = loadCustomSnippets();
  if (!Array.isArray(map[vendorId])) map[vendorId] = [];
  map[vendorId].push({ label, command });
  saveCustomSnippets(map);
  $setVal("newSnippetLabel", "");
  $setVal("newSnippetCmd", "");
  renderSnippetsBar(onSwitchView);
  toast(`已添加到当前厂商：${label}`);
}
