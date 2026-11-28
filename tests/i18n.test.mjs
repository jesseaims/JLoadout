import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { sourceKeys } from '../scripts/i18n-keys.mjs';
import { RUNTIME_KEYS } from '../src/locales/runtime-keys.mjs';

// Every string shown by the app (t/msg in src/, plus the backend messages listed
// in src/locales/runtime-keys.mjs) must be translated in every language, with the
// same {placeholders}.
const LANGS = ['en'];
const keys = [...new Set([...sourceKeys(), ...RUNTIME_KEYS])];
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

// Italian sentences in the Rust sources (outside the test modules) are messages
// shown to the user: each must match a runtime key, placeholders aside.
test('every backend message is a runtime key', () => {
  const dir = new URL('../src-tauri/src/', import.meta.url);
  const shape = (text) => text.replace(/\{[^}]*\}/g, '{}');
  const known = new Set(RUNTIME_KEYS.map(shape));
  const missing = [];
  for (const name of fs.readdirSync(dir).filter((n) => n.endsWith('.rs'))) {
    const code = fs
      .readFileSync(new URL(name, dir), 'utf8')
      .split(/#\[cfg\(test\)\]\s*mod tests/)[0]
      .replace(/r#"[\s\S]*?"#/g, '')
      .replace(/^\s*\/\/.*$/gm, '');
    for (const [, literal] of code.matchAll(/"((?:[^"\\]|\\.)*)"/g)) {
      if (/^[A-Z][a-zà-ù]+ [a-zà-ù«(]/.test(literal) && !known.has(shape(literal))) {
        missing.push(`${name}: ${literal}`);
      }
    }
  }
  assert.deepEqual(missing, [], 'add these messages to src/locales/runtime-keys.mjs');
});
