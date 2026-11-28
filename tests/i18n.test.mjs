import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { sourceKeys } from '../scripts/i18n-keys.mjs';

// Every string shown by the app (t/msg in src/) must be translated in every
// language, with the same {placeholders}.
const LANGS = ['en'];
const keys = sourceKeys();
const placeholders = (s) => [...s.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort().join(',');

test('the sources use translatable strings', () => {
  assert.ok(keys.length > 0, 'no keys found');
});

for (const lang of LANGS) {
  test(`${lang}: complete translation with the same placeholders`, async () => {
    const { default: dictionary } = await import(new URL(`../src/locales/${lang}.ts`, import.meta.url).href);
    const missing = keys.filter((k) => typeof dictionary[k] !== 'string' || !dictionary[k].trim());
    assert.deepEqual(missing, [], `${lang}: ${missing.length} missing translations`);
    const extra = Object.keys(dictionary).filter((k) => !keys.includes(k));
    assert.deepEqual(extra, [], `${lang}: translations for strings no longer used`);
    const wrong = keys.filter((k) => placeholders(k) !== placeholders(dictionary[k]));
    assert.deepEqual(wrong, [], `${lang}: placeholders differ`);
  });
}

test('frontend and backend offer the same languages', () => {
  const frontend = fs.readFileSync(new URL('../src/i18n.ts', import.meta.url), 'utf8');
  const codes = [...frontend.matchAll(/\{ code: '(\w+)'/g)].map((m) => m[1]);
  assert.deepEqual(codes, ['it', ...LANGS]);
  const backend = fs.readFileSync(new URL('../src-tauri/src/i18n.rs', import.meta.url), 'utf8');
  const rust = /LANGS: \[&str; \d+\] = \[([^\]]+)\]/.exec(backend)[1].match(/\w+/g);
  assert.deepEqual(rust, codes);
});
