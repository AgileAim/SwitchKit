/* SwitchKit — 全局运行时状态单例 */
import type { AppState } from "./types";

export const state: AppState = {
  lang: "zh-CN",
  vendors: [],
  slots: [],
  activePlanFile: null,
  activePlanIsExample: false,
  planObj: null,
  transportKind: "mock",
  lastDiscover: null,
  lastHealthcheck: null,
  lastApply: null,
  lastAiPlan: null,
  lastAiInvestigate: null,
  lastAiDiagnose: null,
  lastAiTranslate: null,
  lastHandoverHtml: "",
  aiSettings: { active_profile: "", profiles: [], presets: [], config_exists: false },
  updateSettings: { source: "auto", custom_mirror_prefix: "" },
  logHighlight: localStorage.getItem("switchkit_v2_log_highlight") !== "0",
  editingProfileId: null,
  importFiles: [],
  importOverrides: {},
  importPreview: null,
};
