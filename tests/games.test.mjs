import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';

// Checks every game definition in games/ against the rules of docs/PLAN.md §4–5:
// known roots only, relative paths that cannot leave their root, explicit
// excludes, no file known to hold credentials, notes in every language.
const dir = new URL('../games/', import.meta.url);
const files = fs.readdirSync(dir).filter((name) => name.endsWith('.json'));

const ROOTS = ['appdata', 'localappdata', 'documents', 'saved_games', 'steam_userdata'];
const ROOT_PATTERNS = [/^steam_app:\d+$/, /^install:[\w\\.-]+$/];
const LANGS = ['it', 'en'];
const KEYS = ['id', 'name', 'verified', 'process', 'detect', 'files', 'exclude', 'notes'];
// Files that hold logins, tokens or sessions: never part of a snapshot.
const FORBIDDEN = [/^loginusers\.vdf$/i, /^config\.vdf$/i, /credential/i, /token/i, /cookie/i];

const isRoot = (root) => ROOTS.includes(root) || ROOT_PATTERNS.some((re) => re.test(root));

function checkPath(where, value) {
  assert.equal(typeof value, 'string', `${where}: path must be a string`);
  assert.ok(value.length > 0, `${where}: empty path`);
  assert.ok(!value.includes('\\'), `${where}: use / as separator`);
  assert.ok(!value.startsWith('/') && !/^[a-z]:/i.test(value), `${where}: absolute path`);
  for (const segment of value.split('/')) {
    assert.ok(segment && segment !== '.' && segment !== '..', `${where}: invalid segment "${segment}"`);
    assert.ok(!/[<>:"|?*]/.test(segment), `${where}: invalid characters in "${segment}"`);
    if (segment.includes('{')) assert.equal(segment, '{account}', `${where}: unknown placeholder`);
  }
}

function checkPattern(where, value) {
  assert.equal(typeof value, 'string', `${where}: pattern must be a string`);
  assert.ok(value && !/[\\/]/.test(value) && value !== '..', `${where}: a file name, not a path`);
}

test('there are game definitions', () => {
  assert.ok(files.length > 0);
});

for (const name of files) {
  test(`games/${name}`, () => {
    const game = JSON.parse(fs.readFileSync(new URL(name, dir), 'utf8'));
    assert.deepEqual(Object.keys(game).sort(), [...KEYS].sort(), 'unexpected or missing fields');
    assert.match(game.id, /^[a-z0-9]+(-[a-z0-9]+)*$/);
    assert.equal(`${game.id}.json`, name, 'file name must be <id>.json');
    assert.ok(typeof game.name === 'string' && game.name.trim());
    assert.equal(typeof game.verified, 'boolean');

    assert.ok(Array.isArray(game.process) && game.process.length > 0);
    for (const exe of game.process) assert.match(exe, /^[\w .-]+\.exe$/i);

    assert.ok(Array.isArray(game.detect) && game.detect.length > 0);
    for (const [i, rule] of game.detect.entries()) {
      assert.deepEqual(Object.keys(rule).sort(), ['path', 'root'], `detect[${i}]`);
      assert.ok(isRoot(rule.root), `detect[${i}]: unknown root ${rule.root}`);
      checkPath(`detect[${i}]`, rule.path);
    }

    assert.ok(Array.isArray(game.files) && game.files.length > 0);
    for (const [i, entry] of game.files.entries()) {
      assert.deepEqual(Object.keys(entry).sort(), ['include', 'path', 'root'], `files[${i}]`);
      assert.ok(isRoot(entry.root), `files[${i}]: unknown root ${entry.root}`);
      checkPath(`files[${i}]`, entry.path);
      assert.ok(Array.isArray(entry.include) && entry.include.length > 0, `files[${i}]: include`);
      for (const pattern of entry.include) {
        checkPattern(`files[${i}].include`, pattern);
        assert.ok(!FORBIDDEN.some((re) => re.test(pattern)), `files[${i}]: ${pattern} may hold credentials`);
      }
    }

    assert.ok(Array.isArray(game.exclude) && game.exclude.length > 0, 'exclude is required');
    for (const pattern of game.exclude) checkPattern('exclude', pattern);

    assert.deepEqual(Object.keys(game.notes).sort(), [...LANGS].sort());
    for (const lang of LANGS) assert.ok(game.notes[lang].trim(), `notes.${lang}`);
  });
}

test('the checks reject unsafe paths', () => {
  for (const bad of ['../x', 'a/../b', '/abs', 'C:/x', 'a\\b', 'a//b', 'a/{user}']) {
    assert.throws(() => checkPath('t', bad), undefined, bad);
  }
  assert.ok(!isRoot('programfiles'));
});
