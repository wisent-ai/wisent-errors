// The version a dependent resolves is the one every manifest of this package
// states. Stado's queue cuts the tag from package.json's version
// (.wisent-release.json version_source); npm's #semver: range then checks the
// installed package.json against the range, kompilator reads the rust
// package's version from pakiety.json at the git source, and pip reads
// python/pyproject.toml's. A manifest left at another version makes every
// dependent of that resolver refuse the tag, or install it as invalid.
//
//   node --test tests/version/manifests.mjs
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const read = (path) => readFileSync(join(ROOT, path), 'utf8');

/** The `version = "…"` of the first table `table` opens in the TOML at `path`. */
function tomlVersion(path, table) {
  const text = read(path);
  const opened = text.indexOf(`[${table}]`);
  assert.notEqual(opened, -1, `${path} opens no [${table}] table`);
  const body = text.slice(opened + table.length + 2).split(/^\[/mu)[0];
  const found = /^version\s*=\s*"([^"]+)"\s*$/mu.exec(body);
  assert.ok(found, `${path} [${table}] states no version`);
  return found[1];
}

test('every_manifest_states_the_version_package_json_states_which_the_tags_are_cut_from', () => {
  const release = JSON.parse(read('.wisent-release.json'));
  assert.deepEqual(release.version_source, { kind: 'json', path: 'package.json', pointer: '/version' });
  const version = JSON.parse(read('package.json')).version;
  assert.match(version, /^\d+\.\d+\.\d+$/u, `package.json version ${version} is no <major>.<minor>.<patch> tag`);
  const planned = JSON.parse(read('pakiety.json')).packages
    .find((entry) => entry.member === true && entry.source?.path === 'rust')?.version;
  assert.deepEqual(
    { 'pakiety.json rust': planned, 'python/pyproject.toml': tomlVersion('python/pyproject.toml', 'project') },
    { 'pakiety.json rust': version, 'python/pyproject.toml': version },
  );
});
