// Service worker do UaiFoot: guarda o jogo para abrir sem rede. Cada build
// troca a versao (scripts/build-web.sh), o que joga fora o cache anterior.
const CACHE = "uaifoot-__VERSION__";
const FILES = [
  "./",
  "index.html",
  "uaifoot.js",
  "uaifoot_bg.wasm",
  "manifest.webmanifest",
  "icon-192.png",
  "icon-512.png",
  "assets/fonts/NotoSans-Regular.ttf",
  "assets/fonts/NotoSans-Bold.ttf",
  "assets/fonts/NotoSansDisplay-Bold.ttf",
  "assets/fonts/NotoSansMono-Bold.ttf",
  "assets/fonts/NotoSansSymbols2-Regular.ttf",
];

self.addEventListener("install", (e) => {
  e.waitUntil(caches.open(CACHE).then((c) => c.addAll(FILES)).then(() => self.skipWaiting()));
});

self.addEventListener("activate", (e) => {
  e.waitUntil(
    caches.keys()
      .then((keys) => Promise.all(keys.filter((k) => k !== CACHE).map((k) => caches.delete(k))))
      .then(() => self.clients.claim()),
  );
});

// primeiro o cache; o que faltar vem da rede (e nao e guardado)
self.addEventListener("fetch", (e) => {
  if (e.request.method !== "GET") return;
  e.respondWith(caches.match(e.request, { ignoreSearch: true }).then((r) => r || fetch(e.request)));
});
