/* SwitchKit — 轻量内聚 i18n 引擎与 MutationObserver */
import type { LangCode } from "./types";
import { $qsa } from "./dom";
import { state } from "./state";
import { I18N_EN, I18N_LANG_KEY, I18N_PATTERNS } from "./i18n-dict";

interface TextStateRec {
  orig: string | null;
  applied: string | null;
}

interface AttrStateRec {
  orig: string;
  applied: string;
}

const I18N_SKIP_TAGS = new Set(["CODE", "PRE", "SCRIPT", "STYLE", "TEXTAREA"]);
const I18N_ATTRS = ["title", "placeholder", "aria-label"];
const i18nTextState = new WeakMap<Node, TextStateRec>();
const i18nAttrState = new WeakMap<Element, Record<string, AttrStateRec>>();
let i18nObserver: MutationObserver | null = null;
let i18nBusy = false;
let onLanguageAppliedCb: (() => void) | null = null;

export function setOnLanguageChange(cb: () => void): void {
  onLanguageAppliedCb = cb;
}

export function detectInitialLang(): LangCode {
  try {
    const saved = localStorage.getItem(I18N_LANG_KEY);
    if (saved === "zh-CN" || saved === "en") return saved;
  } catch {}
  const nav = String(
    (navigator && navigator.languages && navigator.languages[0]) ||
      (navigator && navigator.language) ||
      ""
  ).toLowerCase();
  return nav.startsWith("zh") ? "zh-CN" : "en";
}

state.lang = detectInitialLang();

export function isEn(): boolean {
  return state.lang === "en";
}

export function hasCjk(str: string): boolean {
  return /[\u3400-\u9fff]/.test(str);
}

export function t(zh: string, en: string): string {
  return isEn() ? en : zh;
}

export function matchPatternEn(text: string): string | null {
  if (!isEn()) return null;
  return matchPatternEnForced(text);
}

export function matchPatternEnForced(text: string): string | null {
  if (typeof text !== "string" || !hasCjk(text)) return null;
  for (const [zhSegs, enSegs] of I18N_PATTERNS) {
    if (zhSegs.length < 2 || enSegs.length !== zhSegs.length) continue;
    const first = zhSegs[0];
    const last = zhSegs[zhSegs.length - 1];
    if (first && !text.startsWith(first)) continue;
    if (last && !text.endsWith(last)) continue;
    let rest = text.slice(first.length, last ? text.length - last.length : text.length);
    if (rest.length < 0) continue;
    const parts: string[] = [];
    let ok = true;
    for (let i = 1; i < zhSegs.length - 1; i++) {
      const sep = zhSegs[i];
      const idx = rest.indexOf(sep);
      if (idx < 0) {
        ok = false;
        break;
      }
      parts.push(rest.slice(0, idx));
      rest = rest.slice(idx + sep.length);
    }
    if (!ok) continue;
    parts.push(rest);
    let out = enSegs[0];
    for (let i = 0; i < parts.length; i++) {
      out += translateCore(parts[i]) + enSegs[i + 1];
    }
    return out;
  }
  return null;
}

export function translateText(text: string): string {
  if (!isEn() || typeof text !== "string") return text;
  return translateTextEn(text);
}

export function translateTextEn(text: string): string {
  if (typeof text !== "string") return text;
  const trimmed = text.trim();
  if (!trimmed || !hasCjk(trimmed)) return text;
  if (Object.prototype.hasOwnProperty.call(I18N_EN, trimmed)) return I18N_EN[trimmed];
  const pat = matchPatternEnForced(trimmed);
  if (pat) return pat;
  return text;
}

export function translateCore(raw: string): string {
  if (!raw || !hasCjk(raw)) return raw;
  const lead = raw.match(/^\s*/)?.[0] ?? "";
  const tail = raw.match(/\s*$/)?.[0] ?? "";
  const core = raw.slice(lead.length, raw.length - tail.length);
  let out = core;
  if (Object.prototype.hasOwnProperty.call(I18N_EN, core)) out = I18N_EN[core];
  else {
    const pat = matchPatternEn(core);
    if (pat) out = pat;
  }
  return lead + out + tail;
}

function isSkippedByTag(node: Node): boolean {
  let p = node.parentElement;
  while (p) {
    if (I18N_SKIP_TAGS.has(p.tagName)) return true;
    p = p.parentElement;
  }
  return false;
}

function syncTextNode(node: Node): void {
  if (isSkippedByTag(node)) return;
  const cur = node.nodeValue;
  let st = i18nTextState.get(node);
  if (!st || cur !== st.applied) {
    st = { orig: cur, applied: cur };
    i18nTextState.set(node, st);
  }
  const want = isEn() && st.orig !== null ? translateCore(st.orig) : st.orig;
  if (cur !== want) {
    i18nBusy = true;
    try {
      node.nodeValue = want;
    } finally {
      i18nBusy = false;
    }
  }
  st.applied = want;
}

function syncAttr(el: Element, attr: string): void {
  const cur = el.getAttribute(attr);
  if (cur === null) return;
  let st = i18nAttrState.get(el);
  if (!st) {
    st = {};
    i18nAttrState.set(el, st);
  }
  let rec = st[attr];
  if (!rec || cur !== rec.applied) {
    rec = { orig: cur, applied: cur };
    st[attr] = rec;
  }
  const want = isEn() ? translateCore(rec.orig) : rec.orig;
  if (cur !== want) {
    i18nBusy = true;
    try {
      el.setAttribute(attr, want);
    } finally {
      i18nBusy = false;
    }
  }
  rec.applied = want;
}

export function translateNode(root: Node | null): void {
  if (!root || i18nBusy) return;
  if (root.nodeType === 3) {
    syncTextNode(root);
    return;
  }
  if (root.nodeType !== 1 && root.nodeType !== 9 && root.nodeType !== 11) return;

  const els: Element[] = [];
  if (root.nodeType === 1) els.push(root as Element);
  if ("querySelectorAll" in root && typeof (root as ParentNode).querySelectorAll === "function") {
    (root as ParentNode).querySelectorAll("*").forEach((el) => els.push(el));
  }
  els.forEach((el) => {
    I18N_ATTRS.forEach((attr) => {
      if (el.hasAttribute(attr)) syncAttr(el, attr);
    });
  });

  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT, {
    acceptNode(node) {
      return isSkippedByTag(node) ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_ACCEPT;
    },
  });
  const nodes: Node[] = [];
  while (walker.nextNode()) nodes.push(walker.currentNode);
  nodes.forEach(syncTextNode);
}

export function startI18nObserver(): void {
  if (i18nObserver || !document.body || typeof MutationObserver === "undefined") return;
  i18nObserver = new MutationObserver((muts) => {
    if (!isEn() || i18nBusy) return;
    muts.forEach((m) => {
      if (m.type === "childList") {
        m.addedNodes.forEach((n) => {
          if (n.isConnected) translateNode(n);
        });
      } else if (m.type === "characterData") {
        translateNode(m.target);
      } else if (m.type === "attributes") {
        translateNode(m.target);
      }
    });
  });
  i18nObserver.observe(document.body, {
    childList: true,
    subtree: true,
    characterData: true,
    attributes: true,
    attributeFilter: I18N_ATTRS,
  });
}

export function stopI18nObserver(): void {
  if (i18nObserver) {
    i18nObserver.disconnect();
    i18nObserver = null;
  }
}

export function applyLanguage(lang: string, persist = true): void {
  const target: LangCode = lang === "en" ? "en" : "zh-CN";
  state.lang = target;
  if (persist) {
    try {
      localStorage.setItem(I18N_LANG_KEY, target);
    } catch {}
  }
  document.documentElement.lang = target;
  document.title = t(
    "SwitchKit v2 — 现场多品牌交换机调试工作台",
    "SwitchKit v2 — Field Multi-Vendor Switch Debugging Workbench"
  );
  $qsa("[data-lang-pref]").forEach((btn) => {
    const active = btn.dataset.langPref === (target === "en" ? "en" : "zh");
    btn.classList.toggle("active", active);
    btn.setAttribute("aria-pressed", active ? "true" : "false");
  });
  if (target === "en") startI18nObserver();
  else stopI18nObserver();
  translateNode(document.body);
  if (onLanguageAppliedCb) onLanguageAppliedCb();
}
