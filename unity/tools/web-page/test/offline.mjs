// The browser version with the network off (docs/technical/web.md, "Teste local com a rede desligada").
//   node tools/web-page/test/offline.mjs PACKAGE [PORT]
// PACKAGE is what pack.sh wrote. Needs only Node and Playwright's Chromium. Exit code 1 when a step fails.
import { createServer } from 'node:http';
import { createHash } from 'node:crypto';
import { cpSync, mkdtempSync, readFileSync, writeFileSync, appendFileSync, statSync, readdirSync, rmSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join, dirname, extname } from 'node:path';
import { fileURLToPath } from 'node:url';

const require = createRequire(import.meta.url);
const playwright = () => {
  for (const name of [process.env.PLAYWRIGHT_PATH, 'playwright', '/opt/node-tools/node_modules/playwright'])
    try { if (name) return require(name); } catch { /* the next one */ }
  throw new Error('Playwright not found: set PLAYWRIGHT_PATH');
};

const [source, port = '8765'] = process.argv.slice(2);
if (!source) { console.error('usage: node offline.mjs PACKAGE [PORT]'); process.exit(2); }
const here = dirname(fileURLToPath(import.meta.url));
const work = mkdtempSync(join(tmpdir(), 'uaifoot-offline-'));
const photos = mkdtempSync(join(tmpdir(), 'uaifoot-photos-'));
const base = `http://localhost:${port}/uaifoot/`;

// ---- a plain server in a sub-folder, that counts what it hands out and can die ----
const types = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.png': 'image/png', '.mp4': 'video/mp4',
  '.webmanifest': 'application/manifest+json' };
let server = null, folder = source, sent = 0, cut = null;
const outside = [];
function start() {
  stop();
  server = createServer((request, answer) => {
    const path = new URL(request.url, base).pathname;
    if (!path.startsWith('/uaifoot/')) { outside.push(path); answer.writeHead(404).end(); return; }
    const file = join(folder, path.slice('/uaifoot/'.length) || 'index.html');
    let body;
    try { body = readFileSync(file); } catch { answer.writeHead(404).end(); return; }
    answer.writeHead(200, { 'Content-Type': types[extname(file)] || 'text/plain', 'Content-Length': body.length,
      'Cache-Control': 'max-age=600' });
    if (cut && file.endsWith(cut)) { answer.write(body.subarray(0, body.length >> 1), () => stop()); return; }
    sent += body.length;
    answer.end(body);
  }).listen(Number(port), '127.0.0.1');
}
function stop() { server?.closeAllConnections(); server?.close(); server = null; }

// ---- other versions of the same package: another stamp ----
const files = (root, at = '') => readdirSync(join(root, at), { withFileTypes: true })
  .flatMap(e => e.isDirectory() ? files(root, at + e.name + '/') : [at + e.name]);
const sha = path => createHash('sha256').update(readFileSync(path)).digest('hex');
function stamp(name, change) {
  const out = join(work, name);
  cpSync(source, out, { recursive: true });
  writeFileSync(join(out, 'version.txt'), name);
  const page = join(out, 'offline.js');
  writeFileSync(page, readFileSync(page, 'utf8').replace(/^const UAIFOOT_VERSION = .*/m, `const UAIFOOT_VERSION = '${name}';`));
  change?.(out);
  const list = files(out).filter(f => f !== 'sw.js')
    .map(url => ({ url, size: statSync(join(out, url)).size, hash: sha(join(out, url)) }));
  const worker = join(out, 'sw.js');
  writeFileSync(worker, readFileSync(worker, 'utf8').replace(/^const VERSION = .*/m, `const VERSION = '${name}';`)
    .replace(/^const BUILD = .*/m, `const BUILD = '${name}';`).replace(/^const FILES = .*/m, () => `const FILES = ${JSON.stringify(list)};`));
  return out;
}
function switchedOff() {
  const out = join(work, 'off');
  cpSync(source, out, { recursive: true });
  cpSync(join(here, '..', 'sw-off.js'), join(out, 'sw.js'));
  const page = join(out, 'offline.js');
  writeFileSync(page, readFileSync(page, 'utf8').replace(/^const UAIFOOT_OFFLINE = .*/m, 'const UAIFOOT_OFFLINE = false;'));
  return out;
}

// ---- the page ----
const sleep = ms => new Promise(done => setTimeout(done, ms));
const check = (truth, words) => { if (!truth) throw new Error(words); };
async function until(what, words, seconds = 60) {
  for (const end = Date.now() + seconds * 1000; Date.now() < end; await sleep(250))
    try { if (await what()) return; } catch { /* the page is between two loads */ }
  throw new Error('timed out: ' + words);
}
const state = page => page.evaluate(() => window.uaifoot);
// a slow machine with no graphics card takes long to open the game
const opened = page => page.waitForSelector('#load', { state: 'detached', timeout: 180000 });
const reload = async page => { await page.reload(); await opened(page); };
const kept = page => page.evaluate(async () => (await caches.keys()).filter(name => name.startsWith('uaifoot-v-')));
const save = page => page.evaluate(() => new Promise((done, failed) => {
  const open = indexedDB.open('/idbfs');
  open.onerror = () => failed(open.error);
  open.onsuccess = () => {
    const db = open.result;
    if (!db.objectStoreNames.contains('FILE_DATA')) { db.close(); done(''); return; }
    const cursor = db.transaction('FILE_DATA').objectStore('FILE_DATA').openCursor();
    cursor.onsuccess = () => {
      const at = cursor.result;
      if (!at) { db.close(); done(''); return; }
      if (String(at.key).endsWith('slot1.sav')) { db.close(); done(Array.from(at.value.contents).join(',')); return; }
      at.continue();
    };
  };
}));
const photo = (page, name) => page.screenshot({ path: join(photos, name + '.png') });
async function tap(page, x, y, seconds) { await page.mouse.click(x, y, { delay: 120 }); await sleep(seconds * 1000); }

// through the films to a new career in slot 1, by the places of the buttons at 1280x720
async function startCareer(page) {
  await sleep(6000);
  await tap(page, 640, 360, 8);
  await tap(page, 640, 360, 6);
  await tap(page, 528, 536, 4);   // Nova carreira
  await tap(page, 268, 533, 5);   // Espaço 1
  await tap(page, 640, 489, 6);   // Seguir
  await tap(page, 236, 240, 8);   // the first offer
  await until(async () => (await save(page)) !== '', 'no career was saved: did a button move?', 30);
}

const chromium = playwright().chromium;
const args = ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'];
const browser = await chromium.launch({ args });
const elsewhere = [], errors = [];
async function newPage(context) {
  const page = await context.newPage();
  page.on('request', r => { const url = r.url(); if (/^https?:/.test(url) && !url.startsWith(base)) elsewhere.push(url); });
  page.on('pageerror', e => errors.push(String(e).slice(0, 200)));
  return page;
}
const size = { viewport: { width: 1280, height: 720 } };
let failed = 0;
async function step(name, act) {
  try {
    const note = await act();
    console.log(`ok    ${name}${note ? ': ' + note : ''}`);
  } catch (error) {
    failed++;
    console.log(`FAIL  ${name}: ${error.message.split('\n')[0]}`);
  }
}

start();

await step('0. where no service worker is allowed the game opens as before', async () => {
  for (const [options, init] of [[{ serviceWorkers: 'block' }, null],
    [{}, () => Object.defineProperty(Navigator.prototype, 'serviceWorker', { get() { throw new DOMException('no', 'SecurityError'); } })]]) {
    const context = await browser.newContext({ ...size, ...options });
    if (init) await context.addInitScript(init);
    const page = await newPage(context);
    errors.length = 0;
    await page.goto(base);
    await opened(page);
    await sleep(3000);
    const now = await state(page);
    check(now.offline !== 100 && now.update === '', 'it says it is kept: ' + JSON.stringify(now));
    check(!errors.length, 'page errors: ' + errors[0]);
    await context.close();
  }
});

// a profile on disk, as a visitor has: a private window keeps no big file and downloads them twice
const context = await chromium.launchPersistentContext(join(work, 'profile'), { args, ...size });
const page = await newPage(context);
const first = readFileSync(join(source, 'version.txt'), 'utf8');
let career = '';

await step('1. first visit opens and keeps everything', async () => {
  sent = 0;
  await page.goto(base);
  await opened(page);
  let last = 0;
  await until(async () => {
    const { offline } = await state(page);
    check(offline === -1 || offline >= last, `progress went back from ${last} to ${offline}`);
    last = Math.max(last, offline);
    return offline === 100;
  }, 'never reached 100', 120);
  const whole = files(source).reduce((sum, f) => sum + statSync(join(source, f)).size, 0);
  check(sent <= 1.5 * whole, `${sent} bytes served for a package of ${whole}`);
  await photo(page, '1-kept');
  return `${(sent / whole).toFixed(2)} times the package served`;
});

await step('2. with the server dead the career starts again', async () => {
  await startCareer(page);
  career = await save(page);
  stop();
  await reload(page);
  await sleep(6000);
  await tap(page, 640, 360, 8);
  await tap(page, 640, 360, 6);
  await photo(page, '2-home-offline');
  check((await save(page)) === career, 'the save changed');
  await tap(page, 528, 536, 8);   // Continuar
  await photo(page, '2-continued-offline');
});

await step('3. a piece of the film with no server', async () => {
  const whole = statSync(join(source, 'StreamingAssets/Video/abertura.mp4')).size;
  const got = await page.evaluate(async () => {
    const answer = await fetch('StreamingAssets/Video/abertura.mp4', { headers: { Range: 'bytes=100-199' } });
    return [answer.status, (await answer.arrayBuffer()).byteLength, answer.headers.get('Content-Range')];
  });
  check(got[0] === 206 && got[1] === 100 && got[2] === `bytes 100-199/${whole}`, 'got ' + got.join(' | '));
});

await step('4. a new version is announced and waits', async () => {
  folder = stamp('v2');
  sent = 0;
  start();
  await reload(page);
  await until(async () => (await state(page)).update === 'v2', 'the update was not announced');
  await reload(page);
  check((await state(page)).version === first, 'a reload changed the version');
  // every tab closed: the new worker takes over, the old game stays
  await page.goto('about:blank');
  await sleep(2000);
  await page.goto(base);
  await opened(page);
  await until(async () => (await state(page)).update === 'v2', 'the update was forgotten');
  check((await state(page)).version === first, 'closing the tab changed the version');
  await photo(page, '4-later');
  return `${sent} bytes served to fetch it`;
});

await step('5. accepted: the new version, the same career, one cache', async () => {
  await page.evaluate(() => { window.uaifoot.apply(); });
  await until(async () => (await state(page)).version === 'v2', 'the new version did not open');
  await opened(page);
  const names = await kept(page);
  check(names.length === 1, 'caches: ' + names.join(' '));
  check((await save(page)) === career, 'the save changed');
  await photo(page, '5-updated');
});

await step('6. an update cut in the middle leaves the old one whole', async () => {
  folder = stamp('v3', out => appendFileSync(join(out, 'StreamingAssets/Video/abertura.mp4'), Buffer.alloc(16)));
  cut = 'abertura.mp4';
  await reload(page);
  await until(() => server === null, 'the film was never asked for');
  cut = null;
  await sleep(3000);
  await reload(page);
  const now = await state(page);
  check(now.version === 'v2' && now.update === '', JSON.stringify(now));
  const names = await kept(page);
  check(names.length === 1, 'caches: ' + names.join(' '));
  check((await save(page)) === career, 'the save changed');
});

await step('7. the --no-offline package drops the caches and keeps the save', async () => {
  folder = switchedOff();
  start();
  await page.reload();
  await until(async () => (await kept(page)).length === 0
    && await page.evaluate(async () => !(await navigator.serviceWorker.getRegistration())), 'the worker stayed', 240);
  await opened(page);
  check((await save(page)) === career, 'the save changed');
});

await step('all. no request left the folder', () => {
  check(!outside.length && !elsewhere.length, 'outside: ' + [...outside, ...elsewhere].slice(0, 3).join(' '));
});

await context.close();
await browser.close();
stop();
rmSync(work, { recursive: true, force: true });
console.log('photos in ' + photos);
process.exit(failed ? 1 : 0);
