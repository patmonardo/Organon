import assert from 'node:assert/strict';
import test from 'node:test';
import { renderToStaticMarkup } from 'react-dom/server';
import { documents, example, exemplar, fixture, guide, index, listings, readDocument, results, types } from './library.js';
import { Reader } from './reader.js';
import { Study } from './study.js';

const paths = documents();

test('the first Dataset study connects the source, fixture, results and Type System', () => {
  const page = renderToStaticMarkup(<>
    <Study path={exemplar} />
    <Reader path={exemplar} text={readDocument(exemplar)} paths={paths} />
  </>);
  for (const path of [exemplar, example, fixture]) assert.ok(paths.has(path));
  for (const path of [example, fixture, results, types]) assert.ok(page.includes('href="' + path + '"'));
  assert.ok(page.includes('action="' + results + '"'));
  assert.ok(page.includes('href="/schemas/BaseFrame/node/properties?view=data"'));
  assert.ok(page.includes('href="/schemas/BaseFrame/link/properties?view=data"'));
});

test('the Organon guide opens its sources and section anchors', () => {
  const text = guide(readDocument(index));
  assert.match(text, /BaseFrame/);
  assert.doesNotMatch(text, /## Method and history/);
  const html = renderToStaticMarkup(<Reader path={index} text={text} paths={paths} />);
  assert.match(html, /href="\/examples\/dataset_directory.rs"/);
  assert.match(html, /href="\/fixtures\/collections\/dataset\/directory\/README.md"/);
  for (const [, href] of html.matchAll(/href="([^"]+)"/g)) {
    const [path, fragment] = href.split('#');
    assert.ok(paths.has(path), path);
    const document = renderToStaticMarkup(<Reader path={path} text={readDocument(path)} paths={paths} />);
    if (fragment) assert.ok(document.includes('id="' + decodeURIComponent(fragment) + '"'), href);
  }
});

test('every Doctrine text is listed once and search includes body text', () => {
  const listed = ['/organon', '/exemplars', '/references', '/notes'].flatMap(section => listings(paths, section, '').map(entry => entry.path));
  assert.deepEqual(listed.sort(), [...paths].filter(path => path.startsWith('/Doctrine/')).sort());
  assert.ok(listings(paths, '/', 'gdslazyframe').some(entry => entry.path.includes('baseframe')));
});

test('archive links and raw HTML stay inactive', () => {
  const text = '[Recording](../fixtures.old/test.json)\n\n<script>alert(1)</script>';
  const html = renderToStaticMarkup(<Reader path={index} text={text} paths={paths} />);
  assert.match(html, /Recording/);
  assert.doesNotMatch(html, /href=|<script/);
});

test('Doctrine renders TeX without turning equations into headings or prices into math', () => {
  function render(path: string) {
    return renderToStaticMarkup(<Reader path={path} text={readDocument(path)} paths={paths} />);
  }
  const oculus = render('/Doctrine/ORGANON/Oculus.md');
  assert.equal(oculus.match(/<h1\b/g)?.length, 1);
  assert.equal(oculus.match(/<math [^>]*display="block"/g)?.length, 24);
  assert.doesNotMatch(oculus, /katex-error|\$\$/);
  assert.match(oculus, /<mtext>OrganonDataset<\/mtext><mo>=<\/mo><mtext>Dataset<\/mtext><mo>\+<\/mo><mtext>OculusFeature<\/mtext>/);
  const gql = render('/Doctrine/EXEMPLARS/dataset/034-baseframe-gql.md');
  assert.match(gql, /<mi>w<\/mi>/);
  assert.match(gql, /<mfrac>/);
  const prices = render('/Doctrine/EXEMPLARS/dataframe/042-type-judgment.md');
  assert.doesNotMatch(prices, /<math\b/);
  assert.match(prices, /costs \$2/);
});
