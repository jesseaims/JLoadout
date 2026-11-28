import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import en from './locales/en';

/*
 * Interface translations, as in Jesse's Archive.
 *
 * The Italian text is the key: `t('Impostazioni')`. Every other language maps the
 * Italian key to its translation; a missing entry falls back to Italian, and
 * `tests/i18n.test.mjs` fails if any key used in the sources is missing.
 * Variables use `{name}` placeholders: `t('File salvati: {n}', { n })`.
 * Strings in constant tables are marked with `msg()` (no-op) and translated where
 * they are rendered with `t(value)`.
 *
 * The language is a per-device preference saved by the backend (`lang` in
 * config.json); a change is broadcast to every window with `language-changed`.
 */

export const LANGUAGES = [
  { code: 'it', name: 'Italiano', locale: 'it-IT' },
  { code: 'en', name: 'English', locale: 'en-US' },
] as const;
export type Lang = (typeof LANGUAGES)[number]['code'];
export type Dictionary = Record<string, string>;

const DICTIONARIES: Record<Lang, Dictionary> = { it: {}, en };

let current: Lang = 'it';
const listeners = new Set<(lang: Lang) => void>();

export const isLang = (value: unknown): value is Lang =>
  typeof value === 'string' && LANGUAGES.some((l) => l.code === value);

/** Language from the Windows/WebView locale, used until the user picks one. */
export function detectLanguage(candidates: readonly string[] = navigator.languages || []): Lang {
  for (const tag of candidates) {
    const base = tag.toLowerCase().split(/[-_]/)[0];
    if (isLang(base)) return base;
  }
  return 'en';
}

export const getLanguage = () => current;
/** BCP 47 locale for dates and numbers in the current language. */
export const locale = () => LANGUAGES.find((l) => l.code === current)?.locale || 'it-IT';

function interpolate(text: string, vars?: Record<string, unknown>) {
  if (!vars) return text;
  return text.replace(/\{(\w+)\}/g, (match, name) =>
    name in vars ? String(vars[name] ?? '') : match,
  );
}

/** Translates an Italian source string. */
export function t(key: string, vars?: Record<string, unknown>): string {
  return interpolate(DICTIONARIES[current][key] ?? key, vars);
}

/** Marks a constant for extraction; translate it where it is shown with `t()`. */
export const msg = (key: string) => key;

// Messages produced by the Rust backend arrive already formatted (Italian). Keys
// with {placeholders} are matched as patterns to recover the variables, then the
// translated template is filled in. The keys are listed in
// src/locales/runtime-keys.mjs and checked by tests/i18n.test.mjs.
const patterns = new Map<string, RegExp>();
function pattern(key: string) {
  let re = patterns.get(key);
  if (!re) {
    const source = key
      .split(/(\{\w+\})/)
      .map((part) =>
        /^\{\w+\}$/.test(part)
          ? `(?<${part.slice(1, -1)}>[\\s\\S]*?)`
          : part.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'),
      )
      .join('');
    re = new RegExp(`^${source}$`);
    patterns.set(key, re);
  }
  return re;
}

/** Translates a message from the backend (exact or patterned). */
export function translateMessage(message: unknown): string {
  const text = String(message ?? '').replace(/^Error:\s*/, '');
  const dictionary = DICTIONARIES[current];
  if (current === 'it' || !text) return text;
  if (dictionary[text]) return dictionary[text];
  for (const [key, value] of Object.entries(dictionary)) {
    if (!key.includes('{')) continue;
    const found = pattern(key).exec(text);
    if (found) return interpolate(value, found.groups);
  }
  return text;
}

function apply(lang: Lang) {
  current = lang;
  document.documentElement.lang = lang;
  listeners.forEach((fn) => fn(lang));
}

/** Loads the saved language (or detects it) before the first render. */
export async function initLanguage() {
  let saved: unknown = null;
  try {
    saved = await invoke('language_get');
  } catch {
    // No backend (plain `vite` in a browser) or unreadable config: detect.
  }
  if (isLang(saved)) apply(saved);
  else {
    apply(detectLanguage());
    void invoke('language_set', { lang: current }).catch(() => {});
  }
  try {
    await listen<string>('language-changed', (e) => {
      if (isLang(e.payload) && e.payload !== current) apply(e.payload);
    });
  } catch {
    // No backend: single window, nothing to sync.
  }
}

/** Saves the language for this device and switches every window. */
export async function setLanguage(lang: Lang) {
  apply(lang);
  await invoke('language_set', { lang });
}

/** Re-renders the calling component (the window root) when the language changes. */
export function useLanguage(): Lang {
  const [lang, setLang] = useState(current);
  useEffect(() => {
    listeners.add(setLang);
    return () => {
      listeners.delete(setLang);
    };
  }, []);
  return lang;
}
