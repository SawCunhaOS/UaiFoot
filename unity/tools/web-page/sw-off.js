'use strict';
// The way out of a bad version (pack.sh --no-offline): drops the kept game and leaves. The save is not touched.
self.addEventListener('install', () => self.skipWaiting());
self.addEventListener('activate', event => event.waitUntil((async () => {
  const names = (await caches.keys()).filter(name => name.startsWith('uaifoot-'));
  await Promise.all(names.map(name => caches.delete(name)));
  await self.registration.unregister();
  // only when there was something to drop: a clean page must not reload for ever
  if (names.length)
    for (const client of await self.clients.matchAll({ type: 'window', includeUncontrolled: true }))
      client.navigate(client.url).catch(() => {});
})()));
