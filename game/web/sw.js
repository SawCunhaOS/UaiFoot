// Service worker do UaiFoot: guarda o jogo para abrir sem rede. Cada build
// troca a versao (scripts/build-web.sh), o que joga fora o cache anterior.
// Um worker novo espera ate o jogador confirmar a recarga (AD-13, main.js).
// Cada release do Pages fica em /vX.Y.Z/ com o seu worker, e todos dividem o
// mesmo CacheStorage da origem: o nome leva o escopo, para um worker so
// apagar os caches antigos da propria versao (AD-13).
const PREFIXO = "uaifoot-" + self.registration.scope + "-";
const CACHE = PREFIXO + "__VERSION__";
// a lista é conferida por `assets_testes::sw_guarda_todos_os_assets`: um
// arquivo que falta derruba o `addAll` e o jogo não abre sem rede
const FILES = [
  "./",
  "index.html",
  "main.js",
  "uaifoot.js",
  "uaifoot_bg.wasm",
  "manifest.webmanifest",
  "favicon.svg",
  "favicon-32.png",
  "icon-192.png",
  "icon-512.png",
  "icon-maskable-192.png",
  "icon-maskable-512.png",
  "assets/fonts/Inter-Bold.ttf",
  "assets/fonts/Inter-Regular.ttf",
  "assets/fonts/InterDisplay-ExtraBold.ttf",
  "assets/fonts/NotoSansMono-Bold.ttf",
  "assets/campo/camisa-contorno.png",
  "assets/campo/camisa.png",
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
  "assets/sfx/apito.ogg",
  "assets/sfx/avanco.ogg",
  "assets/sfx/cancelar.ogg",
  "assets/sfx/cartao-vermelho.ogg",
  "assets/sfx/cartao.ogg",
  "assets/sfx/clique.ogg",
  "assets/sfx/confirmar.ogg",
  "assets/sfx/conquista.ogg",
  "assets/sfx/erro.ogg",
  "assets/sfx/fim.ogg",
  "assets/sfx/gol-adversario.ogg",
  "assets/sfx/gol.ogg",
  "assets/sfx/intervalo.ogg",
  "assets/sfx/lesao.ogg",
  "assets/sfx/mensagem.ogg",
  "assets/sfx/substituicao.ogg",
  "assets/sfx/toast.ogg",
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
