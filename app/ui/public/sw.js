/* global self, caches, fetch, URL, Response, Request */

const SW_VERSION = '__UAIFOOT_SW_VERSION__';
const SW_REVISION = '__UAIFOOT_SW_REVISION__';
const CACHE_PREFIX = 'uaifoot-precache';

function getScopePathname() {
  return new URL(self.registration.scope).pathname;
}

function getScopeCachePrefix() {
  return `${CACHE_PREFIX}::${getScopePathname()}::`;
}

function getCacheName() {
  return `${getScopeCachePrefix()}${SW_VERSION}::${SW_REVISION}`;
}

function resolveScopedUrl(relativePath) {
  return new URL(relativePath, self.registration.scope).href;
}

async function loadPrecacheUrls() {
  const manifestUrl = resolveScopedUrl('./precache-manifest.json');
  const response = await fetch(manifestUrl, { cache: 'no-cache' });
  if (!response.ok) {
    throw new Error(`Falha ao carregar precache-manifest.json (${response.status})`);
  }
  const manifest = await response.json();
  if (!manifest || !Array.isArray(manifest.assets)) {
    throw new Error('precache-manifest.json invalido');
  }
  const urls = new Set([resolveScopedUrl('./'), resolveScopedUrl('./index.html')]);
  for (const asset of manifest.assets) {
    if (typeof asset === 'string' && asset.length > 0) {
      urls.add(resolveScopedUrl(asset));
    }
  }
  return Array.from(urls);
}

async function notifyOfflineResourceError(url) {
  const clients = await self.clients.matchAll({ type: 'window', includeUncontrolled: true });
  for (const client of clients) {
    client.postMessage({
      type: 'OFFLINE_RESOURCE_ERROR',
      url,
    });
  }
}

self.addEventListener('install', (event) => {
  // Nunca chamar self.skipWaiting() automaticamente na instalacao.
  event.waitUntil(
    (async () => {
      const urls = await loadPrecacheUrls();
      const cache = await caches.open(getCacheName());
      await cache.addAll(urls.map((url) => new Request(url, { cache: 'reload' })));
    })(),
  );
});

self.addEventListener('message', (event) => {
  if (event.data && event.data.type === 'SKIP_WAITING') {
    self.skipWaiting();
  }
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    (async () => {
      const currentCache = getCacheName();
      const scopePrefix = getScopeCachePrefix();
      const keys = await caches.keys();

      // Remove apenas caches antigos do mesmo escopo (/vX.Y.Z/), preservando outras versoes.
      await Promise.all(
        keys
          .filter((key) => key.startsWith(scopePrefix) && key !== currentCache)
          .map((key) => caches.delete(key)),
      );

      await self.clients.claim();
    })(),
  );
});

self.addEventListener('fetch', (event) => {
  const { request } = event;
  if (request.method !== 'GET') {
    return;
  }

  const requestUrl = new URL(request.url);
  if (requestUrl.origin !== self.location.origin) {
    return;
  }

  const scopePathname = getScopePathname();
  if (!requestUrl.pathname.startsWith(scopePathname)) {
    return;
  }

  // Nao intercepta o proprio script do SW nem o manifesto de precache para permitir deteccao de atualizacao.
  if (
    requestUrl.pathname === `${scopePathname}sw.js` ||
    requestUrl.pathname === `${scopePathname}precache-manifest.json`
  ) {
    return;
  }

  event.respondWith(
    (async () => {
      const cache = await caches.open(getCacheName());

      if (request.mode === 'navigate') {
        const indexUrl = resolveScopedUrl('./index.html');
        const cachedIndex = (await cache.match(request)) || (await cache.match(indexUrl));
        if (cachedIndex) {
          return cachedIndex;
        }
        try {
          return await fetch(request);
        } catch {
          await notifyOfflineResourceError(request.url);
          return new Response('Aplicacao indisponivel offline.', {
            status: 503,
            statusText: 'Service Unavailable',
            headers: { 'Content-Type': 'text/plain; charset=utf-8' },
          });
        }
      }

      const cached = await cache.match(request);
      if (cached) {
        return cached;
      }

      let networkResponse;
      try {
        networkResponse = await fetch(request);
      } catch {
        await notifyOfflineResourceError(request.url);
        return new Response('Recurso indisponivel offline.', {
          status: 503,
          statusText: 'Service Unavailable',
          headers: { 'Content-Type': 'text/plain; charset=utf-8' },
        });
      }

      const contentType = networkResponse.headers.get('content-type') || '';
      if (
        networkResponse.status === 200 &&
        networkResponse.type === 'basic' &&
        !contentType.toLowerCase().includes('text/html')
      ) {
        cache.put(request, networkResponse.clone()).catch(() => {});
      }
      return networkResponse;
    })(),
  );
});
