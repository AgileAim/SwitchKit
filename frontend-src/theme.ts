/* SwitchKit — 三态主题管理（默认跟随系统 prefers-color-scheme） */
import { $qsa } from "./dom";

export type ThemePref = "system" | "light" | "dark";
export type EffectiveTheme = "light" | "dark";

const THEME_PREF_KEY = "switchkit_v2_theme_pref";
const darkMedia = window.matchMedia("(prefers-color-scheme: dark)");

export function resolveEffectiveTheme(pref: string): EffectiveTheme {
  if (pref === "light" || pref === "dark") return pref;
  return darkMedia.matches ? "dark" : "light";
}

export function setThemePreference(pref: string): void {
  const validPref: ThemePref = pref === "light" || pref === "dark" || pref === "system" ? pref : "system";
  localStorage.setItem(THEME_PREF_KEY, validPref);
  document.documentElement.setAttribute("data-theme", resolveEffectiveTheme(validPref));
  $qsa(".seg-btn[data-theme-pref]").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.themePref === validPref);
  });
}

let watcherBound = false;

export function initThemeWatcher(): void {
  if (watcherBound) return;
  watcherBound = true;
  darkMedia.addEventListener("change", () => {
    const pref = localStorage.getItem(THEME_PREF_KEY) || "system";
    if (pref === "system") {
      document.documentElement.setAttribute("data-theme", resolveEffectiveTheme("system"));
    }
  });
}
