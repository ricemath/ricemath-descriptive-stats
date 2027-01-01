// Offline add-in assets, derived from the local TypeScript documentation.
import { readFileSync, writeFileSync, readdirSync, mkdirSync, copyFileSync, existsSync } from 'node:fs';
import { dirname, resolve, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';
const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const read = path => readFileSync(join(root, path), 'utf8');
const fail = message => { throw new Error(message); };
const metadataPath = 'excel/generated/functions.json';
function shape(type) {
  if (!/^(number|string|boolean)(\[\]\[\])?$/.test(type)) fail(`unsupported type: ${type}`);
  return { type: type.replaceAll('[]', ''), dimensionality: type.endsWith('[][]') ? 'matrix' : 'scalar' };
}
function metadata(check) {
  const functions = [];
  for (const file of readdirSync(join(root, 'excel/src')).filter(f => f.endsWith('.ts')).sort()) {
    for (const match of read(`excel/src/${file}`).matchAll(/\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\s*\(([^)]*)\)\s*:\s*([\w\[\]]+)/g)) {
      const [, block, name, signature, result] = match;
      if (!block.includes('@customfunction')) continue;
      const lines = block.split('\n').map(line => line.replace(/^\s*\*?\s?/, '').trim());
      const id = lines.find(line => line.startsWith('@customfunction'))?.split(/\s+/)[1];
      if (!id || functions.some(fn => fn.id === id)) fail(`${name}: missing or duplicate id`);
      const description = lines.slice(0, lines.findIndex(line => line.startsWith('@'))).join(' ').trim();
      if (!description) fail(`${id}: missing description`);
      const parameters = signature.split(',').map(p => p.trim()).filter(Boolean).map(param => {
        const [written, type] = param.split(/\s*:\s*/);
        const optional = written.endsWith('?');
        const parameter = optional ? written.slice(0, -1) : written;
        const doc = lines.find(line => line.startsWith(`@param ${parameter} `))?.slice(parameter.length + 8).trim();
        if (!doc) fail(`${id}: @param ${parameter} needs text`);
        return { name: parameter, description: doc, ...shape(type), ...(optional ? { optional: true } : {}) };
      });
      functions.push({ id, name: id, description, parameters, result: shape(result) });
    }
  }
  functions.sort((a, b) => a.id < b.id ? -1 : a.id > b.id ? 1 : 0);
  const expected = JSON.stringify({ functions }, null, 2) + '\n';
  if (!check) {
    mkdirSync(join(root, 'excel/generated'), { recursive: true });
    writeFileSync(join(root, metadataPath), expected);
  } else {
    const actual = read(metadataPath).split('\n');
    const lines = expected.split('\n');
    const index = lines.findIndex((line, i) => line !== actual[i]);
    if (index !== -1 || actual.length !== lines.length) {
      const line = index === -1 ? lines.length : index;
      const id = [...lines.slice(0, line + 1)].reverse().find(text => text.includes('"id":')) ?? '';
      fail(`functions.json line ${line + 1} differs ${id.trim()}`);
    }
  }
}
// A deliberately small XML reader: no DTD, external entities, or processing instructions.
function xml(source) {
  const stack = [], nodes = [];
  let roots = 0;
  const tokens = source.match(/<!--[\s\S]*?-->|<\?xml[^?]*\?>|<[^>]*>|[^<]+/g) ?? [];
  if (tokens.join('') !== source) fail('XML malformed content');
  for (const token of tokens) {
    if (token.startsWith('<!--') || token.startsWith('<?xml')) continue;
    if (/&(?!amp;|lt;|gt;|quot;|apos;|#\d+;|#x[\da-fA-F]+;)/.test(token)) fail('XML entity');
    if (!token.startsWith('<')) {
      if (!stack.length && token.trim()) fail('XML outside root');
      if (stack.length) stack.at(-1).text += token;
      continue;
    }
    if (token.startsWith('</')) {
      if (token !== `</${stack.pop()?.tag}>`) fail('XML closing tag');
      continue;
    }
    const match = /^<([\w:.-]+)((?:\s+[\w:.-]+\s*=\s*(?:"[^"<]*"|'[^'<]*'))*)\s*(\/?)>$/.exec(token);
    if (!match) fail('XML malformed tag');
    const attrs = {};
    for (const attr of match[2].matchAll(/([\w:.-]+)\s*=\s*(["'])(.*?)\2/g)) {
      if (Object.hasOwn(attrs, attr[1])) fail('XML duplicate attribute');
      attrs[attr[1]] = attr[3];
    }
    const node = { tag: match[1], attrs, text: '' };
    if (!stack.length && ++roots > 1) fail('XML multiple roots');
    nodes.push(node);
    if (!match[3]) stack.push(node);
  }
  if (stack.length || roots !== 1) fail('XML incomplete document');
  return nodes;
}
const assets = ['excel/src/functions.html', 'excel/src/register.js', metadataPath];
function manifest() {
  const nodes = xml(read('excel/manifest.xml'));
  const text = tag => nodes.find(n => n.tag === tag)?.text.trim();
  if (!/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i.test(text('Id') ?? '')) fail('manifest Id must be a GUID');
  if (text('Version') !== JSON.parse(read('excel/package.json')).version + '.0') fail('manifest Version');
  const strings = nodes.filter(n => n.tag === 'bt:String');
  const namespace = nodes.find(n => n.tag === 'Namespace')?.attrs.resid;
  if (!namespace || !strings.some(n => n.attrs.id === namespace && n.attrs.DefaultValue === 'STATS')) fail('manifest namespace must be STATS');
  const resources = nodes.filter(n => n.tag === 'bt:Url');
  for (const node of nodes.filter(n => n.attrs.resid)) {
    if (![...resources, ...strings].some(r => r.attrs.id === node.attrs.resid)) fail(`missing resource ${node.attrs.resid}`);
  }
  const urls = [...resources, ...nodes.filter(n => n.tag === 'SourceLocation' && n.attrs.DefaultValue)];
  for (const { attrs: { DefaultValue: value } } of urls) {
    if (!value.startsWith('https://localhost:3000/') || !assets.includes(value.slice(23))) fail(`manifest missing build resource: ${value}`);
  }
  for (const asset of assets) {
    if (!resources.some(n => n.attrs.DefaultValue === `https://localhost:3000/${asset}`)) fail(`manifest missing resource: ${asset}`);
    const source = asset.endsWith('.js') ? asset.slice(0, -3) + '.ts' : asset;
    if (!existsSync(join(root, source))) fail(`manifest missing file: ${source}`);
  }
}
function build(output) {
  if (!output) fail('build needs an output directory');
  metadata(true);
  manifest();
  const out = resolve(output);
  const result = spawnSync('tsc', ['-p', join(root, 'excel/tsconfig.json'), '--noEmit', 'false', '--rootDir', root, '--outDir', out], { stdio: 'inherit' });
  if (result.error || result.status !== 0) fail('tsc failed');
  for (const asset of ['wasm/js/stats.js', 'wasm/js/number-forms.js', 'wasm/js/package.json', 'excel/package.json', ...assets.filter(p => !p.endsWith('.js')), 'excel/manifest.xml']) {
    mkdirSync(dirname(join(out, asset)), { recursive: true });
    copyFileSync(join(root, asset), join(out, asset));
  }
  const wasm = join(root, 'target/wasm32-unknown-unknown/release/ricemath_descriptive_stats_wasm.wasm');
  if (existsSync(wasm)) copyFileSync(wasm, join(out, 'excel/src/ricemath_descriptive_stats_wasm.wasm'));
  else console.log('SKIPPED: wasm module has not been built');
}
try {
  const [command, arg, ...extra] = process.argv.slice(2);
  if (extra.length) fail('too many arguments');
  if (command === 'functions-json' && (!arg || arg === '--check')) metadata(arg === '--check');
  else if (command === 'check-manifest' && !arg) manifest();
  else if (command === 'build') build(arg);
  else fail('usage: addin.mjs functions-json [--check] | check-manifest | build <out>');
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
