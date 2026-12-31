// Update the offline example from a local Kernel. Run from any directory.
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import assert from 'node:assert/strict';

const cli = process.env.ORGANON_TSJSON_CLI || fileURLToPath(new URL('../../../target/debug/tsjson_cli', import.meta.url));
const page = new URL('index.html', import.meta.url);
const html = readFileSync(page, 'utf8');
const cells = ['node', 'link', 'path', 'model', 'feature', 'plan', 'corpus', 'language', 'logic'];
const moments = ['concept', 'judgment', 'syllogism'];
const calls = cells.flatMap(owner => [{}, ...moments.map(moment => ({ moment }))]
  .map(program => ({ op: owner + '.collect', program })));
const source = readFileSync(new URL('providers.json', import.meta.url), 'utf8').trim();
const example = JSON.parse(source);
const { facade, user, databaseId } = example;
calls.push(example);
const input = calls.map(call => JSON.stringify({ facade, user, databaseId, ...call })).join('\n') + '\n';
const lines = execFileSync(cli, ['--session'], { input, encoding: 'utf8' }).trim().split('\n');
assert.equal(lines.length, calls.length);
const replies = lines.map((line, i) => {
  const reply = JSON.parse(line);
  assert.ok(reply.ok, line);
  assert.equal(reply.op, calls[i].op);
  return reply.data;
});

// Keep one copy of each declaration. The explorer displays the corresponding
// moment and table schemas exactly as the narrower requests returned them.
const declarations = cells.map((name, index) => {
  const offset = index * (1 + moments.length);
  const cell = replies[offset];
  assert.equal(cell.name, name);
  moments.forEach((name, i) => {
    const local = replies[offset + 1 + i];
    assert.equal(local.moments[0].name, name);
    assert.deepEqual(local.moments, [cell.moments[i]]);
    assert.deepEqual(local.tables, cell.tables.filter(t => cell.moments[i].tables.includes(t.name)));
  });
  return cell;
});
assert.deepEqual(replies.at(-1).data.rows, [{ above: 'is_proper' }, { above: 'is_common' }]);
const data = declarations.map(d => JSON.stringify(d).replaceAll('<', '\\u003c')).join(',\n');
const marker = /(<script id="declarations" type="application\/json">)[^]*?(<\/script>)/;
assert.match(html, marker);
const request = /(<script id="example" type="application\/json">)[^]*?(<\/script>)/;
assert.match(html, request);
const updated = html
  .replace(request, (_, start, end) => start + '\n' + source.replaceAll('<', '\\u003c') + '\n' + end)
  .replace(marker, (_, start, end) => start + '\n[\n' + data + '\n]\n' + end);
if (process.argv.includes('--check')) {
  assert.equal(html === updated, true, 'Stale declarations or request. Run refresh.mjs to update the page.');
} else {
  writeFileSync(page, updated);
}
console.log('Verified 9 Components, 27 moments and the inline Feature dependency query.');
