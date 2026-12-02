import { createServer, type Server } from 'node:http';
import { existsSync, readFileSync, statSync } from 'node:fs';
import { extname, join, resolve } from 'node:path';
import { expect, test } from '@playwright/test';

const UI_DIR = resolve(import.meta.dirname, '..');
const DIST_DIR = resolve(UI_DIR, 'dist');
const TAURI_CONF_PATH = resolve(UI_DIR, '../src-tauri/tauri.conf.json');

const MIME_TYPES: Record<string, string> = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'application/javascript; charset=utf-8',
  '.mjs': 'application/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.woff2': 'font/woff2',
  '.wasm': 'application/wasm',
  '.uaipack': 'application/octet-stream',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
};

interface VersionedServerHandle {
  baseUrl: string;
  setV010PatchRevision: (rev: string | null) => void;
  close: () => Promise<void>;
}

async function startVersionedStaticServer(): Promise<VersionedServerHandle> {
  if (!existsSync(join(DIST_DIR, 'index.html'))) {
    throw new Error(
      `Build ausente em ${DIST_DIR}. Execute \`pnpm --dir app/ui build\` antes de rodar offline-csp.spec.ts.`,
    );
  }

  let v010PatchRevision: string | null = null;

  const server: Server = createServer((req, res) => {
    const rawUrl = req.url ?? '/';
    const urlPath = rawUrl.split('?')[0] ?? '/';

    const versionMatch = urlPath.match(/^\/(v0\.1\.0|v0\.1\.1)(\/.*)?$/);
    if (!versionMatch) {
      res.writeHead(404, { 'Content-Type': 'text/plain; charset=utf-8' });
      res.end('Not found');
      return;
    }

    const versionPrefix = versionMatch[1]!;
    const subPath = versionMatch[2] ?? '/';
    const relPath = subPath === '/' ? 'index.html' : subPath.replace(/^\/+/, '');
    let filePath = resolve(DIST_DIR, relPath);

    // SPA fallback dentro do prefixo /vX.Y.Z/
    if (!filePath.startsWith(DIST_DIR) || !existsSync(filePath) || statSync(filePath).isDirectory()) {
      filePath = join(DIST_DIR, 'index.html');
    }

    const ext = extname(filePath).toLowerCase();
    const contentType = MIME_TYPES[ext] ?? 'application/octet-stream';

    if (relPath === 'sw.js' || relPath === 'precache-manifest.json') {
      let text = readFileSync(filePath, 'utf-8');
      if (versionPrefix === 'v0.1.1') {
        text = text
          .replace(/const SW_VERSION = '[^']+';/, "const SW_VERSION = '0.1.1';")
          .replace(/const SW_REVISION = '[^']+';/, "const SW_REVISION = 'v011build0001';")
          .replace(/"version": "[^"]+"/, '"version": "0.1.1"')
          .replace(/"revision": "[^"]+"/, '"revision": "v011build0001"');
      } else if (versionPrefix === 'v0.1.0' && v010PatchRevision) {
        text = text
          .replace(/const SW_REVISION = '[^']+';/, `const SW_REVISION = '${v010PatchRevision}';`)
          .replace(/"revision": "[^"]+"/, `"revision": "${v010PatchRevision}"`);
      }

      res.writeHead(200, {
        'Content-Type': contentType,
        'Cache-Control': 'no-cache, no-store, must-revalidate',
      });
      res.end(text);
      return;
    }

    const body = readFileSync(filePath);
    res.writeHead(200, { 'Content-Type': contentType });
    res.end(body);
  });

  await new Promise<void>((resolveListen) => {
    server.listen(0, '127.0.0.1', () => resolveListen());
  });

  const addr = server.address();
  if (!addr || typeof addr === 'string') {
    throw new Error('Nao foi possivel resolver porta do servidor estatico versionado');
  }

  return {
    baseUrl: `http://127.0.0.1:${addr.port}`,
    setV010PatchRevision(rev) {
      v010PatchRevision = rev;
    },
    close() {
      return new Promise<void>((resolveClose, rejectClose) => {
        server.close((err) => (err ? rejectClose(err) : resolveClose()));
      });
    },
  };
}

function extractScriptSrcDirective(csp: string): string {
  const match = csp.match(/(?:^|;)\s*script-src\s+([^;]+)/i);
  return match?.[1]?.trim() ?? '';
}

test.describe('Story 6.17: Site offline, seguro (CSP) e versionado (/vX.Y.Z/)', () => {
  let serverHandle: VersionedServerHandle;

  test.beforeAll(async () => {
    serverHandle = await startVersionedStaticServer();
  });

  test.afterAll(async () => {
    await serverHandle.close();
  });

  test.beforeEach(() => {
    serverHandle.setV010PatchRevision(null);
  });

  test('aplica CSP estrita no build web e no Tauri, bloqueia script inline e fetch externo sem vazar rede', async ({
    page,
  }) => {
    // 1. Verifica CSP espelhada no tauri.conf.json
    const tauriConf = JSON.parse(readFileSync(TAURI_CONF_PATH, 'utf-8')) as {
      app?: { security?: { csp?: string } };
    };
    const tauriCsp = tauriConf.app?.security?.csp ?? '';
    const tauriScriptSrc = extractScriptSrcDirective(tauriCsp);
    expect(tauriScriptSrc).toContain("'self'");
    expect(tauriScriptSrc).toContain("'wasm-unsafe-eval'");
    expect(tauriScriptSrc).not.toContain("'unsafe-inline'");
    expect(tauriScriptSrc).not.toContain("'unsafe-eval'");
    expect(tauriCsp).toContain("connect-src 'self'");
    expect(tauriCsp).toContain("form-action 'self'");

    // 2. Monitora todas as requisicoes na carga de /v0.1.0/sobre
    const externalRequests: string[] = [];
    page.on('request', (req) => {
      const url = new URL(req.url());
      if (
        (url.protocol === 'http:' || url.protocol === 'https:') &&
        url.hostname !== '127.0.0.1' &&
        url.hostname !== 'localhost'
      ) {
        externalRequests.push(req.url());
      }
    });

    await page.goto(`${serverHandle.baseUrl}/v0.1.0/sobre`);
    await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
    await page.evaluate(async () => {
      await document.fonts.ready;
    });

    expect(externalRequests).toEqual([]);

    // 3. Verifica <meta http-equiv="Content-Security-Policy"> no HTML publicado
    const metaCsp = await page
      .locator('meta[http-equiv="Content-Security-Policy"]')
      .getAttribute('content');
    expect(metaCsp).toBeTruthy();
    const webScriptSrc = extractScriptSrcDirective(metaCsp ?? '');
    expect(webScriptSrc).toContain("'self'");
    expect(webScriptSrc).toContain("'wasm-unsafe-eval'");
    expect(webScriptSrc).not.toContain("'unsafe-inline'");
    expect(webScriptSrc).not.toContain("'unsafe-eval'");
    expect(metaCsp).toContain("connect-src 'self'");
    expect(metaCsp).toContain("form-action 'self'");
    expect(metaCsp).toBe(tauriCsp);

    // 4. Script inline deve ser bloqueado pela CSP e registrar securitypolicyviolation localmente
    const inlineExecuted = await page.evaluate(async () => {
      const script = document.createElement('script');
      script.textContent = 'window.__uaifootInlineTest = true;';
      document.head.appendChild(script);
      await new Promise((r) => setTimeout(r, 100));
      return Boolean((window as unknown as { __uaifootInlineTest?: boolean }).__uaifootInlineTest);
    });
    expect(inlineExecuted).toBe(false);

    // 5. Fetch externo deve ser bloqueado pela CSP
    const externalFetchBlocked = await page.evaluate(async () => {
      try {
        await fetch('https://example.com/uaifoot-csp-probe');
        return false;
      } catch {
        return true;
      }
    });
    expect(externalFetchBlocked).toBe(true);

    // 6. Eventos securitypolicyviolation registrados localmente
    await expect
      .poll(async () => {
        return page.evaluate(() => {
          const list = (
            window as unknown as {
              __uaifootCspViolations?: Array<{ effectiveDirective: string }>;
            }
          ).__uaifootCspViolations;
          return (list ?? []).map((v) => v.effectiveDirective);
        });
      })
      .toEqual(expect.arrayContaining(['script-src-elem', 'connect-src']));
  });

  test('pre-cacheia ativos versionados na primeira visita e reabre normalmente offline', async ({
    page,
    context,
  }) => {
    await page.goto(`${serverHandle.baseUrl}/v0.1.0/sobre`);
    await expect(page.getByRole('heading', { level: 1 })).toBeVisible();

    // Aguarda SW instalado, ativo e controlando a pagina
    await page.evaluate(async () => {
      await navigator.serviceWorker.ready;
    });
    await expect
      .poll(async () => page.evaluate(() => Boolean(navigator.serviceWorker.controller)))
      .toBe(true);

    // Verifica que o cache versionado contem HTML, JS, CSS, worker e fontes locais
    const cachedPaths = await page.evaluate(async () => {
      const keys = await caches.keys();
      const v010Key = keys.find((k) => k.startsWith('uaifoot-precache::/v0.1.0/::'));
      if (!v010Key) return { cacheKey: null, urls: [] as string[] };
      const cache = await caches.open(v010Key);
      const requests = await cache.keys();
      return {
        cacheKey: v010Key,
        urls: requests.map((r) => new URL(r.url).pathname),
      };
    });

    expect(cachedPaths.cacheKey).toMatch(/^uaifoot-precache::\/v0\.1\.0\/::0\.1\.0::/);
    expect(cachedPaths.urls).toContain('/v0.1.0/index.html');
    expect(cachedPaths.urls.some((u) => u.startsWith('/v0.1.0/assets/index-') && u.endsWith('.js'))).toBe(true);
    expect(cachedPaths.urls.some((u) => u.startsWith('/v0.1.0/assets/index-') && u.endsWith('.css'))).toBe(true);
    expect(cachedPaths.urls.some((u) => u.startsWith('/v0.1.0/assets/worker-') && u.endsWith('.js'))).toBe(true);
    expect(cachedPaths.urls).toContain('/v0.1.0/fonts/Inter/inter-latin-wght-normal.woff2');
    expect(cachedPaths.urls).toContain(
      '/v0.1.0/fonts/SpaceGrotesk/space-grotesk-latin-wght-normal.woff2',
    );

    // Desliga a rede e reabre /v0.1.0/sobre totalmente offline
    await context.setOffline(true);
    await page.reload({ waitUntil: 'domcontentloaded' });
    await expect(page.getByRole('heading', { level: 1, name: 'Sobre o UaiFoot' })).toBeVisible();

    // Recurso nao cacheado offline retorna 503 e exibe banner discreto
    const uncachedStatus = await page.evaluate(async () => {
      const res = await fetch('/v0.1.0/assets/uncached-missing.bin');
      return res.status;
    });
    expect(uncachedStatus).toBe(503);
    await expect(page.getByTestId('sw-offline-error-banner')).toBeVisible();

    await context.setOffline(false);
  });

  test('exibe banner para nova versao, so ativa no reload confirmado e preserva versao antiga', async ({
    page,
    context,
  }) => {
    await page.goto(`${serverHandle.baseUrl}/v0.1.0/`);
    await expect(page.getByTestId('novo-jogo-screen')).toBeVisible();

    await page.evaluate(async () => {
      await navigator.serviceWorker.ready;
    });
    await expect
      .poll(async () => page.evaluate(() => Boolean(navigator.serviceWorker.controller)))
      .toBe(true);

    // Publica atualizacao em /v0.1.0/ sem ativar automaticamente
    serverHandle.setV010PatchRevision('patched00001');
    await page.evaluate(async () => {
      const reg = await navigator.serviceWorker.getRegistration();
      await reg?.update();
    });

    // Banner aparece e SW novo fica em estado waiting (nao auto-ativado)
    const banner = page.getByTestId('sw-update-banner');
    await expect(banner).toBeVisible();
    const hasWaitingBeforeConfirm = await page.evaluate(async () => {
      const reg = await navigator.serviceWorker.getRegistration();
      return Boolean(reg?.waiting);
    });
    expect(hasWaitingBeforeConfirm).toBe(true);

    // Usuario pode adiar reload sem perder estado nem ativar SW novo
    await page.evaluate(() => {
      (window as unknown as { __uaifootSessionMarker?: string }).__uaifootSessionMarker = 'alive';
    });
    await banner.getByRole('button', { name: 'Depois' }).click();
    await expect(banner).toBeHidden();
    const markerStillAlive = await page.evaluate(
      () => (window as unknown as { __uaifootSessionMarker?: string }).__uaifootSessionMarker,
    );
    expect(markerStillAlive).toBe('alive');

    // Publica segunda atualizacao e confirma reload explicito
    serverHandle.setV010PatchRevision('patched00002');
    await page.evaluate(async () => {
      const reg = await navigator.serviceWorker.getRegistration();
      await reg?.update();
    });
    await expect(banner).toBeVisible();

    await Promise.all([
      page.waitForNavigation({ waitUntil: 'domcontentloaded' }),
      banner.getByRole('button', { name: 'Recarregar agora' }).click(),
    ]);

    await expect(page.getByTestId('novo-jogo-screen')).toBeVisible();

    // Confirma que a nova revisao esta ativa no cache de /v0.1.0/
    const activeV010Caches = await page.evaluate(async () => {
      const keys = await caches.keys();
      return keys.filter((k) => k.startsWith('uaifoot-precache::/v0.1.0/::'));
    });
    expect(activeV010Caches).toEqual(['uaifoot-precache::/v0.1.0/::0.1.0::patched00002']);

    // Visita /v0.1.1/sobre e verifica que o cache de /v0.1.0/ NAO foi apagado
    await page.goto(`${serverHandle.baseUrl}/v0.1.1/sobre`);
    await expect(page.getByRole('heading', { level: 1, name: 'Sobre o UaiFoot' })).toBeVisible();
    await page.evaluate(async () => {
      await navigator.serviceWorker.ready;
    });
    await expect
      .poll(async () => {
        const keys = await page.evaluate(async () => caches.keys());
        return {
          hasV010: keys.some((k) => k.startsWith('uaifoot-precache::/v0.1.0/::')),
          hasV011: keys.some((k) => k.startsWith('uaifoot-precache::/v0.1.1/::0.1.1::')),
        };
      })
      .toEqual({ hasV010: true, hasV011: true });

    // Versao antiga /v0.1.0/ segue acessivel offline em seu caminho proprio
    await context.setOffline(true);
    await page.goto(`${serverHandle.baseUrl}/v0.1.0/sobre`, { waitUntil: 'domcontentloaded' });
    await expect(page.getByRole('heading', { level: 1, name: 'Sobre o UaiFoot' })).toBeVisible();

    await context.setOffline(false);
  });
});
