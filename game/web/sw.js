// Service worker do UaiFoot: guarda o jogo para abrir sem rede. Cada build
// troca a versao (scripts/build-web.sh), o que joga fora o cache anterior.
// Um worker novo espera ate o jogador confirmar a recarga (AD-13, main.js).
// Cada release do Pages fica em /vX.Y.Z/ com o seu worker, e todos dividem o
// mesmo CacheStorage da origem: o nome leva o escopo, para um worker so
// apagar os caches antigos da propria versao (AD-13).
const PREFIXO = "uaifoot-" + self.registration.scope + "-";
const CACHE = PREFIXO + "__VERSION__";
const FILES = [
  "./",
  "index.html",
  "main.js",
  "uaifoot.js",
  "uaifoot_bg.wasm",
  "manifest.webmanifest",
  "icon-192.png",
  "icon-512.png",
  "assets/fonts/NotoSans-Regular.ttf",
  "assets/fonts/NotoSans-Bold.ttf",
  "assets/fonts/NotoSansDisplay-Bold.ttf",
  "assets/fonts/NotoSansMono-Bold.ttf",
  "assets/icons/buscar.png",
  "assets/icons/caixa.png",
  "assets/icons/calendario.png",
  "assets/icons/carreira.png",
  "assets/icons/check.png",
  "assets/icons/clubes.png",
  "assets/icons/competicoes.png",
  "assets/icons/configuracoes.png",
  "assets/icons/contratacoes.png",
  "assets/icons/elenco.png",
  "assets/icons/feed.png",
  "assets/icons/financas.png",
  "assets/icons/inicio.png",
  "assets/icons/mais.png",
  "assets/icons/meu-clube.png",
  "assets/icons/partidas.png",
  "assets/icons/sair.png",
  "assets/icons/saves.png",
  "assets/icons/selecao.png",
  "assets/icons/tatica.png",
  "assets/icons/tecnicos.png",
  "assets/icons/treinos.png",
];

self.addEventListener("install", (e) => {
  e.waitUntil(caches.open(CACHE).then((c) => c.addAll(FILES)));
});

// o jogador confirmou a recarga (main.js)
self.addEventListener("message", (e) => {
  if (e.data === "ativar") self.skipWaiting();
});

self.addEventListener("activate", (e) => {
  e.waitUntil(
    caches.keys()
      .then((keys) => Promise.all(keys.filter((k) => k.startsWith(PREFIXO) && k !== CACHE).map((k) => caches.delete(k))))
      .then(() => self.clients.claim()),
  );
});

// primeiro o cache; o que faltar vem da rede (e nao e guardado)
self.addEventListener("fetch", (e) => {
  if (e.request.method !== "GET") return;
  e.respondWith(caches.match(e.request, { ignoreSearch: true }).then((r) => r || fetch(e.request)));
});
