/* SwitchKit — 类型安全的 DOM 查询与表单读取辅助函数 */

export type FormFieldEl = HTMLInputElement | HTMLSelectElement | HTMLTextAreaElement;

export function $el<T extends HTMLElement = HTMLElement>(id: string): T | null {
  return document.getElementById(id) as T | null;
}

export function $field(id: string): FormFieldEl | null {
  return document.getElementById(id) as FormFieldEl | null;
}

export function $input(id: string): HTMLInputElement | null {
  return document.getElementById(id) as HTMLInputElement | null;
}

export function $select(id: string): HTMLSelectElement | null {
  return document.getElementById(id) as HTMLSelectElement | null;
}

export function $btn(id: string): HTMLButtonElement | null {
  return document.getElementById(id) as HTMLButtonElement | null;
}

export function $frame(id: string): HTMLIFrameElement | null {
  return document.getElementById(id) as HTMLIFrameElement | null;
}

export function $val(id: string, fallback = ""): string {
  const el = $field(id);
  return el ? el.value : fallback;
}

export function $setVal(id: string, value: string | number): void {
  const el = $field(id);
  if (el) el.value = String(value);
}

export function $checked(id: string): boolean {
  const el = $input(id);
  return el ? el.checked : false;
}

export function $setChecked(id: string, value: boolean): void {
  const el = $input(id);
  if (el) el.checked = value;
}

export function $qsa<T extends HTMLElement = HTMLElement>(
  selector: string,
  root: ParentNode = document
): T[] {
  return Array.from(root.querySelectorAll(selector)) as T[];
}
