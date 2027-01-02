'use strict';
// Keeps the whole game on the device and serves it from there. pack.sh fills in the next three lines.
const VERSION = 'dev';
const BUILD = 'dev';
const FILES = [];

const PREFIX = 'uaifoot-', CACHE = PREFIX + 'v-' + VERSION + '-' + BUILD, STATE = PREFIX + 'state';
const at = path => new URL(path, self.registration.scope).href;
const hex = buffer => Array.from(new Uint8Array(buffer), b => b.toString(16).padStart(2, '0')).join('');
const digest = async buffer => hex(await crypto.subtle.digest('SHA-256', buffer));

const tell = async message => {
  for (const client of await self.clients.matchAll({ includeUncontrolled: true, type: 'window' })) client.postMessage(message);
};

// The version the player said yes to. A new worker takes over by itself once every tab is closed, so the worker
// alone cannot hold the old game: this note does, until apply.
async function chosen() {
  const note = await (await caches.open(STATE)).match(at('chosen'));
  const name = note && await note.text();
  return name && await caches.has(name) ? name : CACHE;
}
const choose = async name => (await caches.open(STATE)).put(at('chosen'), new Response(name));

// the copy of an older cache when it is the same, else the network; the browser's own copy first
async function take(file, olds) {
  const url = at(file.url);
  for (const name of olds) {
    const kept = await (await caches.open(name)).match(url);
    if (!kept) continue;
    const body = await kept.arrayBuffer();
    if (body.byteLength === file.size && await digest(body) === file.hash) return [body, kept.headers.get('Content-Type')];
  }
  for (const cache of ['force-cache', 'reload']) {
    const answer = await fetch(url, { cache });
    if (!answer.ok) continue;
    const body = await answer.arrayBuffer();
    if (body.byteLength === file.size && await digest(body) === file.hash) return [body, answer.headers.get('Content-Type')];
  }
  throw new Error('UaiFoot: ' + file.url + ' did not arrive whole');
}

async function fill() {
  const olds = (await caches.keys()).filter(name => name.startsWith(PREFIX + 'v-') && name !== CACHE);
  // a worker whose files are already the chosen ones has nothing to fetch, and must not touch them
  const cache = await caches.open(CACHE);
  const total = FILES.reduce((sum, file) => sum + file.size, 0);
  let done = 0;
  // one at a time, small ones first, the films last
  const film = file => file.url.endsWith('.mp4') ? 1 : 0;
  for (const file of [...FILES].sort((a, b) => film(a) - film(b) || a.size - b.size)) {
    const [body, type] = await take(file, [CACHE, ...olds]);
    await cache.put(at(file.url), new Response(body, { headers: { 'Content-Type': type || 'application/octet-stream' } }));
    done += file.size;
    await tell({ kind: 'progress', done, total });
  }
}

self.addEventListener('install', event => event.waitUntil(fill().catch(async error => {
  if (await chosen() !== CACHE || !self.registration.active) await caches.delete(CACHE);
  await tell({ kind: 'failed', full: error.name === 'QuotaExceededError' });
  throw error;
})));

self.addEventListener('activate', event => event.waitUntil((async () => {
  const keep = await chosen();
  await choose(keep);
  for (const name of await caches.keys())
    if (name.startsWith(PREFIX) && ![keep, CACHE, STATE].includes(name)) await caches.delete(name);
  await self.clients.claim();
})()));

self.addEventListener('message', event => {
  const port = event.ports[0];
  if (!port) return;
  event.waitUntil((async () => {
    if (event.data === 'apply') {
      await choose(CACHE);
      for (const name of await caches.keys())
        if (name.startsWith(PREFIX + 'v-') && name !== CACHE) await caches.delete(name);
      await self.skipWaiting();
    }
    port.postMessage({ version: VERSION, newer: await chosen() !== CACHE });
  })());
});

// a film is asked for in pieces: Safari plays nothing from a whole answer
async function piece(request, whole) {
  const asked = /^bytes=(\d*)-(\d*)$/.exec(request.headers.get('Range'));
  if (!asked || !(asked[1] || asked[2])) return whole;
  const body = await whole.blob(), size = body.size;
  const start = asked[1] ? Number(asked[1]) : Math.max(0, size - Number(asked[2]));
  const end = asked[1] && asked[2] ? Math.min(size - 1, Number(asked[2])) : size - 1;
  if (start > end) return new Response(null, { status: 416, headers: { 'Content-Range': 'bytes */' + size } });
  return new Response(body.slice(start, end + 1), { status: 206, headers: {
    'Content-Type': whole.headers.get('Content-Type'), 'Content-Length': String(end - start + 1),
    'Content-Range': 'bytes ' + start + '-' + end + '/' + size, 'Accept-Ranges': 'bytes' } });
}

self.addEventListener('fetch', event => {
  const request = event.request;
  if (request.method !== 'GET' || !request.url.startsWith(self.registration.scope)) return;
  event.respondWith((async () => {
    let kept;
    try {
      const url = request.mode === 'navigate' || request.url === self.registration.scope ? at('index.html') : request.url;
      kept = await (await caches.open(await chosen())).match(url, { ignoreSearch: true });
    } catch { /* storage refused: the network then */ }
    if (!kept) return fetch(request);
    return request.headers.has('Range') ? piece(request, kept) : kept;
  })());
});
