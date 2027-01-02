/* SwitchKit — 通用 UI 工具：HTML 转义、Toast、日志高亮与剪贴板 */
import { $qsa } from "./dom";
import { state } from "./state";
import { translateText } from "./i18n";

export function errMsg(err: unknown): string {
  if (err instanceof Error) return err.message;
  return String(err ?? "");
}

export function esc(val: unknown): string {
  return String(val ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

let toastTimer: ReturnType<typeof setTimeout> | null = null;

export function toast(msg: string, isError = false): void {
  const el = document.getElementById("globalToast");
  if (!el) return;
  el.textContent = translateText(msg);
  el.className = "toast-bar " + (isError ? "toast-err" : "toast-ok");
  if (toastTimer) clearTimeout(toastTimer);
  toastTimer = setTimeout(() => el.classList.add("hidden"), 5200);
}

const rawLogStore = new Map<string, string>();
let rawLogSeq = 1;

const LOG_HIGHLIGHT_RE =
  /(\b(?:err-disabled|shutdown|error|failed|fail|deny|down|err)\b)|(\b(?:warning|warn|blocking|blocked|block)\b)|(\b(?:established|passed|pass|up|ok)\b)|(\b(?:\d{1,3}\.){3}\d{1,3}\b)|(\b(?:vlanif|gigabitethernet|tengigabitethernet|fastethernet|ethernet|xge|10ge|ge|gi|fa|te|eth)\s*\d+(?:\/\d+)*(?:\.\d+)?\b)|(\bvlan\s+\d{1,4}\b)/gi;

export function formatHighlightedLog(rawText: string): string {
  const escaped = esc(rawText);
  return escaped.replace(
    LOG_HIGHLIGHT_RE,
    (m: string, gErr?: string, gWarn?: string, gOk?: string, gIp?: string, gPort?: string, gVlan?: string) => {
      if (gErr) return `<span class="hl-err">${m}</span>`;
      if (gWarn) return `<span class="hl-warn">${m}</span>`;
      if (gOk) return `<span class="hl-ok">${m}</span>`;
      if (gIp) return `<span class="hl-ip">${m}</span>`;
      if (gPort) return `<span class="hl-port">${m}</span>`;
      if (gVlan) return `<span class="hl-vlan">${m}</span>`;
      return m;
    }
  );
}

export function renderLogPreBlock(rawText: unknown): string {
  const text = String(rawText ?? "");
  const id = `log-${rawLogSeq++}`;
  rawLogStore.set(id, text);
  if (rawLogStore.size > 300) {
    const oldest = rawLogStore.keys().next().value;
    if (oldest !== undefined) rawLogStore.delete(oldest);
  }
  const content = state.logHighlight ? formatHighlightedLog(text) : esc(text);
  const toggleLabel = state.logHighlight ? "纯文本" : "高亮";
  return `
    <div class="log-block">
      <div class="log-toolbar">
        <button class="btn btn-xs" type="button" data-log-toggle="${id}">${toggleLabel}</button>
        <button class="btn btn-xs" type="button" data-log-copy="${id}">复制原文</button>
      </div>
      <pre class="cli-pre" data-log-id="${id}">${content}</pre>
    </div>
  `;
}

export function applyLogHighlightMode(enabled: boolean): void {
  state.logHighlight = !!enabled;
  try {
    localStorage.setItem("switchkit_v2_log_highlight", state.logHighlight ? "1" : "0");
  } catch {}
  $qsa("pre.cli-pre[data-log-id]").forEach((pre) => {
    const id = pre.dataset.logId;
    if (!id) return;
    const raw = rawLogStore.get(id);
    if (raw == null) return;
    pre.innerHTML = state.logHighlight ? formatHighlightedLog(raw) : esc(raw);
  });
  document.querySelectorAll("[data-log-toggle]").forEach((btn) => {
    btn.textContent = state.logHighlight ? "纯文本" : "高亮";
  });
}

export async function copyPlainText(text: unknown, okMsg = "已复制纯文本到剪贴板"): Promise<void> {
  const str = String(text ?? "");
  try {
    if (navigator.clipboard && navigator.clipboard.writeText) {
      await navigator.clipboard.writeText(str);
    } else {
      const ta = document.createElement("textarea");
      ta.value = str;
      ta.style.position = "fixed";
      ta.style.opacity = "0";
      document.body.appendChild(ta);
      ta.select();
      document.execCommand("copy");
      ta.remove();
    }
    toast(okMsg);
  } catch (e) {
    toast("复制失败：" + errMsg(e), true);
  }
}

let logEventsBound = false;

export function bindLogToolbarEvents(): void {
  if (logEventsBound) return;
  logEventsBound = true;
  document.addEventListener("click", (e) => {
    const target = e.target as HTMLElement | null;
    const toggleBtn = target?.closest?.("[data-log-toggle]") as HTMLElement | null;
    if (toggleBtn) {
      applyLogHighlightMode(!state.logHighlight);
      return;
    }
    const copyBtn = target?.closest?.("[data-log-copy]") as HTMLElement | null;
    if (copyBtn) {
      const logId = copyBtn.dataset.logCopy ?? "";
      const raw = rawLogStore.get(logId) ?? "";
      void copyPlainText(raw, "已复制原始纯文本");
    }
  });
}
