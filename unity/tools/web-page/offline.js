'use strict';
// What the page knows about playing with no network and installing, for the game to read (window.uaifoot).
// Where a service worker is refused (a sandboxed viewer, a private tab) it stays quiet and the game opens as ever.
// pack.sh fills in the next two lines.
const UAIFOOT_VERSION = 'dev';
const UAIFOOT_OFFLINE = true;
(() => {
  const page = window.uaifoot = {
    version: UAIFOOT_VERSION,
    offline: -1,      // -2 did not fit, -1 not possible, 0..99 downloading, 100 ready
    update: '',       // "" or the version waiting
    install: 0,       // 0 cannot, 1 the browser offers it, 2 iPhone: show how, 3 already installed
    ask: () => { try { installWindow(); } catch (error) { console.warn('UaiFoot:', error); } },
    apply,
  };
  let registration = null, offered = null;
  const quiet = error => console.warn('UaiFoot: no offline copy here:', error && error.message || error);

  try {
    const standalone = navigator.standalone === true || matchMedia('(display-mode: standalone)').matches
      || (matchMedia('(display-mode: fullscreen)').matches && !document.fullscreenElement);
    const apple = /iPhone|iPad|iPod/.test(navigator.userAgent)
      || (navigator.platform === 'MacIntel' && navigator.maxTouchPoints > 1);
    page.install = standalone ? 3 : apple ? 2 : 0;
    addEventListener('beforeinstallprompt', event => { event.preventDefault(); offered = event; page.install = 1; });
    addEventListener('appinstalled', () => { offered = null; page.install = 3; });
  } catch (error) { quiet(error); }

  function say(worker, message) {
    return new Promise((done, failed) => {
      const channel = new MessageChannel();
      channel.port1.onmessage = event => done(event.data);
      setTimeout(() => failed(new Error('the worker did not answer')), 5000);
      worker.postMessage(message, [channel.port2]);
    });
  }

  // a newer version kept whole, whether its worker waits or has taken over already
  async function look() {
    const worker = registration.waiting || registration.active;
    if (!worker) return;
    const answer = await say(worker, 'version');
    if (registration.active) page.offline = 100;
    page.update = answer.newer ? answer.version : '';
  }

  function follow(worker) {
    worker?.addEventListener('statechange', () => {
      if (worker.state === 'installed' || worker.state === 'activated') look().catch(quiet);
      // refused before saying why
      if (worker.state === 'redundant' && !registration.active && page.offline >= 0) page.offline = -1;
    });
  }

  async function register() {
    try {
      // a sandbox throws on the very name
      const workers = navigator.serviceWorker;
      if (!workers) return;
      if (!UAIFOOT_OFFLINE) { await leave(workers); return; }
      workers.addEventListener('message', ({ data }) => {
        if (data.kind === 'progress' && page.offline !== 100)
          page.offline = Math.min(99, Math.floor(100 * data.done / data.total));
        if (data.kind === 'failed' && page.offline !== 100) page.offline = data.full ? -2 : -1;
      });
      workers.startMessages();
      registration = await workers.register('sw.js', { updateViaCache: 'none' });
      page.offline = registration.active ? 100 : 0;
      registration.addEventListener('updatefound', () => follow(registration.installing));
      follow(registration.installing);
      // a registration that already exists is not checked again by register
      registration.update().catch(quiet);
      await look();
    } catch (error) {
      page.offline = -1;
      quiet(error);
    }
  }

  // The --no-offline package: fetch its worker while something is kept, and take the empty one off after.
  async function leave(workers) {
    const old = await workers.getRegistration();
    // another game of the same site is not ours to remove
    if (!old || old.scope !== new URL('./', location.href).href) return;
    if ((await caches.keys()).some(name => name.startsWith('uaifoot-'))) await old.update();
    else await old.unregister();
  }

  // only the tab that asked reloads
  async function apply() {
    try {
      if (registration) await say(registration.waiting || registration.active, 'apply');
    } catch (error) { quiet(error); }
    location.reload();
  }

  // after the game is up: a first visit does not wait for the copy
  addEventListener('uaifoot:open', register, { once: true });

  // The browser only installs from a real touch on a real button, so this is the page's window, not the game's.
  function installWindow() {
    if (document.getElementById('install') || (page.install !== 1 && page.install !== 2)) return;
    const cover = document.createElement('div');
    cover.id = 'install';
    cover.style.cssText = 'position:fixed;inset:0;z-index:1000;display:flex;align-items:center;justify-content:center;'
      + 'padding:12px;background:rgba(8,34,47,.85);touch-action:auto;overflow:auto';
    const box = document.createElement('div');
    box.style.cssText = 'background:#ebd999;color:#08222f;border:4px solid #0c1f28;padding:16px;max-width:520px;'
      + 'display:flex;flex-direction:column;gap:12px;text-align:center;margin:auto';
    const words = text => { const p = document.createElement('p'); p.textContent = text; box.append(p); };
    const button = (text, colours, act) => {
      const made = document.createElement('button');
      made.textContent = text;
      made.style.cssText = 'min-height:48px;padding:6px 18px;font:600 18px sans-serif;border:3px solid #0c1f28;' + colours;
      made.onclick = act;
      box.append(made);
      return made;
    };
    const close = () => cover.remove();
    words('Instalar o UaiFoot');
    let first;
    if (page.install === 1) {
      words('Ele ganha um ícone, abre em tela cheia e o aparelho guarda melhor o save.');
      first = button('Instalar', 'background:#b85e00;color:#fbf4d8', () => { offered?.prompt(); offered = null; page.install = 0; close(); });
    } else {
      const drawing = document.createElement('div');
      // Safari's share button, then the "add" square
      drawing.innerHTML = '<svg width="180" height="64" viewBox="0 0 180 64" fill="none" stroke="#08222f" stroke-width="4">'
        + '<path d="M18 26H10v32h36V26h-8M28 40V6M18 16L28 6l10 10"/><path d="M70 32h30M90 22l10 10-10 10"/>'
        + '<rect x="130" y="12" width="40" height="40"/><path d="M150 22v20M140 32h20"/></svg>';
      box.append(drawing);
      words('1. Toque em Compartilhar.');
      words('2. Escolha "Adicionar à Tela de Início".');
      words('Instale antes de começar uma carreira, ou leve o arquivo do save: o app da tela de início não vê o que o Safari guardou.');
    }
    const back = button('Agora não', 'background:#fbf4d8;color:#08222f', close);
    // the game listens to every key of the page
    for (const type of ['keydown', 'keyup', 'keypress'])
      cover.addEventListener(type, event => { event.stopPropagation(); if (type === 'keydown' && event.key === 'Escape') close(); });
    cover.append(box);
    document.body.append(cover);
    (first || back).focus();
  }
})();
