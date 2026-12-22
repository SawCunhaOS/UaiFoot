// Service worker do UaiFoot: guarda o jogo para abrir sem rede. Cada build
// troca a versao (scripts/build-web.sh), o que joga fora o cache anterior.
// Um worker novo espera ate o jogador confirmar a recarga (AD-13, main.js).
// Cada release do Pages fica em /vX.Y.Z/ com o seu worker, e todos dividem o
// mesmo CacheStorage da origem: o nome leva o escopo, para um worker so
// apagar os caches antigos da propria versao (AD-13).
const PREFIXO = "uaifoot-" + self.registration.scope + "-";
const CACHE = PREFIXO + "__VERSION__";
// a lista é conferida por `assets_testes::sw_guarda_todos_os_assets`: um
// arquivo que falta derruba a instalação e o jogo não abre sem rede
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

// Um arquivo por vez no cache, e nao `addAll`: na rede do celular uma queda no
// meio dos ~14 MB jogava tudo fora. O que ja entrou fica, e a proxima
// tentativa so baixa o que falta.
const baixar = async (cache, arquivo) => {
  if (await cache.match(arquivo)) return;
  for (let tentativa = 1; ; tentativa++) {
    try {
      const r = await fetch(arquivo);
      if (!r.ok) throw new Error(`${arquivo}: HTTP ${r.status}`);
      return await cache.put(arquivo, r);
    } catch (e) {
      if (tentativa === 3) throw e;
      await new Promise((ok) => setTimeout(ok, 1000 * tentativa));
    }
  }
};

self.addEventListener("install", (e) => {
  e.waitUntil((async () => {
    const cache = await caches.open(CACHE);
    const fila = FILES.filter((f) => f !== "./");
    const baixa = async () => {
      while (fila.length) await baixar(cache, fila.shift());
    };
    await Promise.all([baixa(), baixa(), baixa(), baixa()]);
    // o "./" entra por ultimo: com ele, a versao esta completa, e e isso que o
    // worker da raiz (web-raiz/sw.js) confere
    await baixar(cache, "./");
  })());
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

// Primeiro o cache desta versao; o que faltar vem da rede (e nao e guardado).
// Sem rede, o que falta responde 404 em vez de falhar: o Bevy trata um arquivo
// opcional ausente (`.meta`) como normal, mas um erro de rede o faz desistir da
// fonte ou do icone (o jogo abria sem nenhum texto).
self.addEventListener("fetch", (e) => {
  if (e.request.method !== "GET") return;
  e.respondWith((async () => {
    const cache = await caches.open(CACHE);
    const guardado = await cache.match(e.request, { ignoreSearch: true });
    if (guardado) return guardado;
    try {
      return await fetch(e.request);
    } catch {
      return new Response("", { status: 404, statusText: "Sem rede" });
    }
  })());
});
