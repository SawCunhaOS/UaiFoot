// The browser version on a phone lying down (docs/technical/web.md): size of the picture, zoom, sound, memory.
//   node tools/web-page/test/phone.mjs PACKAGE [PORT]
// PACKAGE is what pack.sh wrote. Needs only Node and Playwright's Chromium. Exit code 1 when a step fails.
// Near taps and the keyboard box depend on where the game draws its buttons: they are tried by hand.
import { createServer } from 'node:http';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { join, extname } from 'node:path';

const require = createRequire(import.meta.url);
const playwright = () => {
  for (const name of [process.env.PLAYWRIGHT_PATH, 'playwright', '/opt/node-tools/node_modules/playwright'])
    try { if (name) return require(name); } catch { /* the next one */ }
  throw new Error('Playwright not found: set PLAYWRIGHT_PATH');
};

const [source, port = '8766'] = process.argv.slice(2);
if (!source) { console.error('usage: node phone.mjs PACKAGE [PORT]'); process.exit(2); }
const types = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.png': 'image/png', '.mp4': 'video/mp4' };
const server = createServer((request, answer) => {
  const path = new URL(request.url, 'http://localhost/').pathname.slice(1);
  try {
    const body = readFileSync(join(source, path || 'index.html'));
    answer.writeHead(200, { 'Content-Type': types[extname(path || 'index.html')] || 'text/plain', 'Content-Length': body.length }).end(body);
  } catch { answer.writeHead(404).end(); }
}).listen(Number(port), '127.0.0.1');

const check = (truth, words) => { if (!truth) throw new Error(words); };
const sleep = ms => new Promise(done => setTimeout(done, ms));

const browser = await playwright().chromium.launch({
  args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'],
});
let failed = false;
for (const [width, height, ratio] of [[844, 390, 3], [914, 411, 2.625]]) {
  const size = `${width}x${height}`;
  const context = await browser.newContext({ viewport: { width, height }, deviceScaleFactor: ratio, isMobile: true, hasTouch: true,
    serviceWorkers: 'block' });
  try {
    const page = await context.newPage(), errors = [];
    page.on('pageerror', error => errors.push(error.message));
    await page.goto(`http://localhost:${port}/`);
    await page.waitForSelector('#load', { state: 'detached', timeout: 180000 });
    await sleep(3000);
    const pixels = await page.evaluate(() => { const c = document.getElementById('game'); return c.width * c.height; });
    check(pixels <= 4.01e6, 'the canvas holds ' + pixels + ' pixels');

    const devtools = await context.newCDPSession(page);
    const touch = (type, points, timestamp) => devtools.send('Input.dispatchTouchEvent',
      { type, touchPoints: points.map(([x, y], id) => ({ x, y, id })), ...(timestamp && { timestamp }) });
    const shown = () => page.evaluate(() => { const r = document.getElementById('game').getBoundingClientRect();
      return { x: r.x, width: r.width }; });
    const x = width / 2, y = height / 2;
    await touch('touchStart', [[x - 40, y], [x + 40, y]]);
    for (let gap = 50; gap <= 80; gap += 10) await touch('touchMove', [[x - gap, y], [x + gap, y]]);
    await touch('touchEnd', []);
    const zoomed = await shown();
    check(Math.abs(zoomed.width - width * 2) < 2, 'two fingers did not double the picture: ' + zoomed.width);
    await touch('touchStart', [[x, y]]);
    for (let step = 1; step <= 5; step++) await touch('touchMove', [[x + step * 20, y]]);
    await touch('touchEnd', []);
    check((await shown()).x > zoomed.x + 50, 'one finger did not move the zoomed picture');
    // the empty corner: a double tap there only goes back. Its times are given: a machine with no graphics card
    // draws too slowly for two quick taps
    const now = Date.now() / 1000;
    for (const at of [0, .15]) {
      await touch('touchStart', [[4, height - 4]], now + at);
      await touch('touchEnd', [], now + at + .05);
    }
    await sleep(200);
    check(Math.abs((await shown()).width - width) < 2, 'a double tap did not end the zoom');

    const state = await page.evaluate(() => ({ memory: window.uaifootPlayer.Module.HEAPU32?.buffer.byteLength,
      sound: window.uaifootSounds[0]?.state }));
    check(state.memory <= 512 * 1024 * 1024, 'memory in the menu: ' + state.memory);
    check(state.sound === 'running', 'sound after a touch: ' + state.sound);
    check(errors.length === 0, 'page errors: ' + errors.join('; '));
    console.log(`ok   ${size}: ${pixels} pixels, ${Math.round(state.memory / 1048576)} MB, sound ${state.sound}`);
  } catch (error) {
    failed = true;
    console.log(`FAIL ${size}: ${error.message}`);
  } finally {
    await context.close();
  }
}
await browser.close();
server.close();
process.exit(failed ? 1 : 0);
