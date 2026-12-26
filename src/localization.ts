import en from "./locales/en.json";
import ar from "./locales/ar.json";

export type Locale = "en" | "ar";
export type MessageKey = keyof typeof en;

const catalogs: Record<Locale, Record<MessageKey, string>> = { en, ar };
const STORAGE_KEY = "4utools.locale";

export function loadLocale(): Locale {
  try {
    return window.localStorage.getItem(STORAGE_KEY) === "ar" ? "ar" : "en";
  } catch {
    return "en";
  }
}

export function saveLocale(locale: Locale): void {
  try {
    window.localStorage.setItem(STORAGE_KEY, locale);
  } catch {
    // The session still switches language when local storage is unavailable.
  }
}

export function applyLocale(locale: Locale): void {
  document.documentElement.lang = locale;
  document.documentElement.dir = locale === "ar" ? "rtl" : "ltr";
}

export function hasMessageKey(key: string): key is MessageKey {
  return Object.prototype.hasOwnProperty.call(catalogs.en, key);
}

export function t(locale: Locale, key: MessageKey, values: Record<string, string | number> = {}): string {
  return catalogs[locale][key].replace(/\{([a-zA-Z0-9_]+)\}/g, (_, name: string) => String(values[name] ?? `{${name}}`));
}

export function formatNumber(locale: Locale, value: number): string {
  return new Intl.NumberFormat(locale === "ar" ? "ar" : "en").format(value);
}

export function formatDate(locale: Locale, value: Date): string {
  return new Intl.DateTimeFormat(locale === "ar" ? "ar" : "en", { dateStyle: "medium" }).format(value);
}
