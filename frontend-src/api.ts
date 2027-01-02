/* SwitchKit — 本地后端 API 请求封装（自动注入界面语言） */
import { state } from "./state";

export function injectLangIntoBody(options?: RequestInit): RequestInit {
  if (!options || !options.body || typeof options.body !== "string") return options ?? {};
  const method = String(options.method || "GET").toUpperCase();
  if (!["POST", "PUT", "PATCH"].includes(method)) return options;
  try {
    const obj: unknown = JSON.parse(options.body);
    if (obj && typeof obj === "object" && !Array.isArray(obj) && !("lang" in obj)) {
      return { ...options, body: JSON.stringify({ ...(obj as Record<string, unknown>), lang: state.lang }) };
    }
  } catch {}
  return options;
}

export async function api<T = any>(url: string, options: RequestInit = {}): Promise<T> {
  const opts = injectLangIntoBody(options);
  const resp = await fetch(url, {
    headers: { "Content-Type": "application/json" },
    ...opts,
  });
  const text = await resp.text();
  try {
    return JSON.parse(text) as T;
  } catch {
    return { ok: resp.ok, error: text || `HTTP ${resp.status}` } as unknown as T;
  }
}
