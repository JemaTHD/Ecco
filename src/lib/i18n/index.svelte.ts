// Interface language. Strings live in ./locales/<code>.ts, keyed like "nav.home".
// French is the reference: a key missing in another language falls back to it.
import fr from "./locales/fr";
import en from "./locales/en";
import es from "./locales/es";
import pt from "./locales/pt";
import ru from "./locales/ru";
import zh from "./locales/zh";
import hi from "./locales/hi";
import bn from "./locales/bn";
import ar from "./locales/ar";
import ur from "./locales/ur";

export type Dict = Record<string, string>;
export type Lang = "en" | "zh" | "hi" | "es" | "ar" | "fr" | "bn" | "pt" | "ru" | "ur";

/** Languages offered in Settings, each written in its own script. */
export const LANGUAGES: { code: Lang; name: string; english: string; rtl?: boolean }[] = [
  { code: "en", name: "English", english: "English" },
  { code: "zh", name: "中文（简体）", english: "Mandarin Chinese" },
  { code: "hi", name: "हिन्दी", english: "Hindi" },
  { code: "es", name: "Español", english: "Spanish" },
  { code: "ar", name: "العربية", english: "Arabic", rtl: true },
  { code: "fr", name: "Français", english: "French" },
  { code: "bn", name: "বাংলা", english: "Bengali" },
  { code: "pt", name: "Português", english: "Portuguese" },
  { code: "ru", name: "Русский", english: "Russian" },
  { code: "ur", name: "اردو", english: "Urdu", rtl: true },
];

const DICTS: Record<Lang, Dict> = { fr, en, es, pt, ru, zh, hi, bn, ar, ur };
/** BCP 47 tags used for dates, numbers, sorting and plural rules. */
const LOCALES: Record<Lang, string> = {
  en: "en-GB", zh: "zh-CN", hi: "hi-IN", es: "es-ES", ar: "ar", fr: "fr-FR", bn: "bn-BD", pt: "pt-PT", ru: "ru-RU", ur: "ur-PK",
};

const KEY = "ecco.lang";
const isLang = (v: unknown): v is Lang => typeof v === "string" && v in DICTS;

/** Language picked by the system, used until the user (or the installer) chooses one. */
function systemLang(): Lang {
  for (const l of navigator.languages ?? [navigator.language]) {
    const code = l.toLowerCase().split("-")[0];
    if (isLang(code)) return code;
  }
  return "en";
}

function stored(): Lang | null {
  try {
    const v = localStorage.getItem(KEY);
    return isLang(v) ? v : null;
  } catch {
    return null;
  }
}

export const i18n = $state<{ lang: Lang }>({ lang: stored() ?? systemLang() });

export const locale = () => LOCALES[i18n.lang];
export const isRtl = () => LANGUAGES.find((l) => l.code === i18n.lang)?.rtl === true;

function apply() {
  const el = document.documentElement;
  el.lang = LOCALES[i18n.lang];
  el.dir = isRtl() ? "rtl" : "ltr";
}
apply();

// Other windows (the tray mini player) follow a change made in the main window.
if (typeof window !== "undefined") {
  window.addEventListener("storage", (e) => {
    if (e.key === KEY && isLang(e.newValue)) setLang(e.newValue, false);
  });
}

export function setLang(l: Lang, remember = true) {
  if (!isLang(l)) return;
  i18n.lang = l;
  if (remember) {
    try { localStorage.setItem(KEY, l); } catch {}
  }
  apply();
}

/** True once a language was saved on this machine (by the user or taken from the installer). */
export const hasStoredLang = () => stored() !== null;
export { isLang };

/** Translate `key`, replacing {name} placeholders with `params`. */
export function t(key: string, params?: Record<string, string | number>): string {
  let s = DICTS[i18n.lang][key] ?? fr[key] ?? key;
  if (params) for (const k in params) s = s.replaceAll(`{${k}}`, fmtParam(params[k]));
  return s;
}

/**
 * Plural form: looks up `key.one`, `key.few`, `key.many`... according to the
 * language's rules, then `key.other`. {n} is the count.
 */
export function tn(key: string, n: number, params?: Record<string, string | number>): string {
  const rule = new Intl.PluralRules(LOCALES[i18n.lang]).select(n);
  const d = DICTS[i18n.lang];
  const k = d[`${key}.${rule}`] !== undefined ? `${key}.${rule}` : d[`${key}.other`] !== undefined ? `${key}.other` : fr[`${key}.${rule}`] !== undefined ? `${key}.${rule}` : `${key}.other`;
  return t(k, { n, ...params });
}

function fmtParam(v: string | number) {
  return typeof v === "number" ? v.toLocaleString(LOCALES[i18n.lang]) : v;
}

export const fmtNumber = (n: number, opts?: Intl.NumberFormatOptions) => n.toLocaleString(LOCALES[i18n.lang], opts);
export const compare = (a: string, b: string) => a.localeCompare(b, LOCALES[i18n.lang], { sensitivity: "base" });

// The backend files unknown tags under these French names.
export const UNKNOWN_ARTIST = "Artiste inconnu";
export const UNKNOWN_ALBUM = "Album inconnu";
export const isUnknownArtist = (s: string | null | undefined) => s === UNKNOWN_ARTIST || s === t("unknown.artist");
export const isUnknownAlbum = (s: string | null | undefined) => s === UNKNOWN_ALBUM || s === t("unknown.album");
/** Display name for a value that may be one of the backend's placeholders. */
export const shown = (s: string) => (s === UNKNOWN_ARTIST ? t("unknown.artist") : s === UNKNOWN_ALBUM ? t("unknown.album") : s);
