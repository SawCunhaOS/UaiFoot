// Service worker da raiz do site (AD-13). A raiz so redireciona para a release
// mais nova, e cada release tem o proprio worker em /vX.Y.Z/. Sem este aqui,
// quem guarda o endereco da raiz fica sem o jogo quando esta sem rede. Com
// rede, a raiz responde como sempre; sem ela, este worker leva a versao mais
// nova que esta inteira no aparelho. Registrado pelo main.js de cada release.
const RAIZ = self.registration.scope;
// Espera pela rede antes de abrir a versao guardada (sinal fraco no celular).
const ESPERA_MS = 4000;

self.addEventListener("install", () => self.skipWaiting());
self.addEventListener("activate", (e) => e.waitUntil(self.clients.claim()));

// a versao completa mais nova: o "./" e o ultimo arquivo que o worker dela guarda
const guardada = async () => {
  const prefixo = `uaifoot-${RAIZ}v`;
  const versoes = [];
  for (const nome of await caches.keys()) {
    const v = nome.startsWith(prefixo) && /^(\d+)\.(\d+)\.(\d+)\/-/.exec(nome.slice(prefixo.length));
    if (!v) continue;
    const url = `${RAIZ}v${v[1]}.${v[2]}.${v[3]}/`;
    if (await (await caches.open(nome)).match(url)) versoes.push([v.slice(1).map(Number), url]);
  }
  versoes.sort(([a], [b]) => b[0] - a[0] || b[1] - a[1] || b[2] - a[2]);
  return versoes[0]?.[1];
};

self.addEventListener("fetch", (e) => {
  const url = new URL(e.request.url);
  const raiz = new URL(RAIZ).pathname;
  // so a pagina da raiz: o resto segue direto para a rede
  if (e.request.mode !== "navigate" || (url.pathname !== raiz && url.pathname !== raiz + "index.html")) return;
  e.respondWith((async () => {
    const rede = fetch(e.request);
    const demorou = new Promise((ok) => setTimeout(ok, ESPERA_MS));
    const r = await Promise.race([rede, demorou]).catch(() => undefined);
    if (r) return r;
    const versao = await guardada();
    return versao ? Response.redirect(versao) : rede;
  })());
});
