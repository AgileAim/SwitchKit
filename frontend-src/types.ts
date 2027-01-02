/* SwitchKit — 前端核心类型定义（阶段 2） */

export type LangCode = "zh-CN" | "en";
export type TransportKind = "mock" | "serial" | "ssh";
export type UpdateSource = "auto" | "github" | "custom";

export interface VendorItem {
  id: string;
  name?: string;
  display_name?: string;
  [key: string]: any;
}

export interface PlanSlot {
  file: string;
  project?: string;
  site?: string;
  is_example?: boolean;
  [key: string]: any;
}

export interface PlanVlan {
  id: number;
  name: string;
  subnet: string;
  gateway: string;
  note?: string;
  [key: string]: any;
}

export interface PlanDevice {
  id: string;
  hostname: string;
  role: string;
  vendor: string;
  model: string;
  mgmt_ip: string;
  mgmt_mask?: string;
  default_gw?: string;
  baud?: number;
  [key: string]: any;
}

export interface PlanObj {
  project?: string;
  site?: string;
  management_vlan?: number;
  updated?: string;
  vlans?: PlanVlan[];
  devices?: PlanDevice[];
  [key: string]: any;
}

export interface AiProfile {
  id: string;
  name?: string;
  provider?: string;
  base_url?: string;
  model?: string;
  timeout_sec?: number;
  allow_empty_key?: boolean;
  has_key?: boolean;
  api_key?: string;
  clear_key?: boolean;
  keep_existing_key?: boolean;
  [key: string]: any;
}

export interface AiSettings {
  active_profile: string;
  profiles: AiProfile[];
  presets: AiProfile[];
  config_exists: boolean;
}

export interface UpdateSettings {
  source: UpdateSource | string;
  custom_mirror_prefix: string;
}

export interface HandoverMeta {
  project_name?: string;
  report_header?: string;
  client_name?: string;
  contractor_name?: string;
  operator?: string;
  acceptance_date?: string;
  notes?: string;
  show_footer_brand?: boolean;
}

export interface AiTestPayload {
  profile_id: string | null;
  base_url: string;
  model: string;
  timeout_sec: number;
  allow_empty_key: boolean;
  api_key?: string;
}

export interface AppState {
  lang: LangCode;
  vendors: VendorItem[];
  slots: PlanSlot[];
  activePlanFile: string | null;
  activePlanIsExample: boolean;
  planObj: PlanObj | null;
  transportKind: TransportKind;
  lastDiscover: any;
  lastHealthcheck: any;
  lastApply: any;
  lastAiPlan: any;
  lastAiInvestigate: any;
  lastAiDiagnose: any;
  lastAiTranslate: any;
  lastHandoverHtml: string;
  aiSettings: AiSettings;
  updateSettings: UpdateSettings;
  logHighlight: boolean;
  editingProfileId: string | null;
  importFiles: any[];
  importOverrides: Record<string, string>;
  importPreview: any;
}
