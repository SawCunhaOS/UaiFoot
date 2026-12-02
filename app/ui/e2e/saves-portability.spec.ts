import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { expect, test } from '@playwright/test';

const REPO_ROOT = resolve(import.meta.dirname, '../../..');

function runCli(args: string[]): string {
  return execFileSync('cargo', ['run', '--quiet', '-p', 'uaifoot-cli', '--', ...args], {
    cwd: REPO_ROOT,
    encoding: 'utf-8',
    timeout: 120_000,
  });
}

function parseReplayHash(output: string): string {
  const match = /content_hash\s+([0-9a-f]{64})/.exec(output);
  if (!match?.[1]) {
    throw new Error(`content_hash blake3 nao encontrado na saida do CLI:\n${output}`);
  }
  return match[1];
}

test.describe('Saves no navegador e portabilidade .uaifoot (Story 6.13)', () => {
  let workDir: string;
  let desktopSavePath: string;
  let corruptedSavePath: string;
  let incompatibleSavePath: string;
  let expectedBlake3Hash: string;

  test.beforeAll(() => {
    workDir = mkdtempSync(join(tmpdir(), 'uaifoot-saves-e2e-'));
    const packPath = join(workDir, 'mini.uaipack');
    desktopSavePath = join(workDir, 'desktop-origin.uaifoot');
    corruptedSavePath = join(workDir, 'corrupted.uaifoot');
    incompatibleSavePath = join(workDir, 'incompatible-v99.uaifoot');

    runCli(['pack', 'build', 'data/mini', '-o', packPath]);
    runCli(['new', '--pack', packPath, '--seed', '42', '--out', desktopSavePath]);
    runCli(['sim', '--save', desktopSavePath, '--days', '5']);

    const replayOut = runCli(['replay', desktopSavePath]);
    expectedBlake3Hash = parseReplayHash(replayOut);

    writeFileSync(corruptedSavePath, Buffer.from('NOT_A_VALID_UAIFOOT_FILE'));

    const validBytes = Buffer.from(readFileSync(desktopSavePath));
    // Byte 8 e o varint `format_version` no cabecalho postcard logo apos os 8 bytes de MAGIC
    validBytes[8] = 99;
    writeFileSync(incompatibleSavePath, validBytes);
  });

  test.afterAll(() => {
    if (workDir) {
      rmSync(workDir, { recursive: true, force: true });
    }
  });

  test('exibe banner de persistencia negada, isola IndexedDB no Worker e garante ida/volta .uaifoot com mesmo dia e hash blake3', async ({
    page,
  }) => {
    await page.addInitScript(() => {
      (window as unknown as { __mainThreadIdbOpened: boolean }).__mainThreadIdbOpened = false;
      if (window.indexedDB && typeof window.indexedDB.open === 'function') {
        const originalOpen = window.indexedDB.open.bind(window.indexedDB);
        window.indexedDB.open = ((...args: Parameters<IDBFactory['open']>) => {
          (window as unknown as { __mainThreadIdbOpened: boolean }).__mainThreadIdbOpened = true;
          return originalOpen(...args);
        }) as IDBFactory['open'];
      }
      if (navigator.storage) {
        Object.defineProperty(navigator.storage, 'persist', {
          configurable: true,
          value: async () => false,
        });
      }
    });

    await page.goto('/saves');
    await expect(page.getByTestId('saves-screen')).toBeVisible();

    // Banner persistente quando navigator.storage.persist() retorna false
    const persistBanner = page.getByTestId('persistence-warning-banner');
    await expect(persistBanner).toBeVisible();
    await expect(persistBanner).toContainText(/apagar seus dados locais/i);
    await expect(persistBanner.getByRole('button', { name: /Exportar \.uaifoot/i })).toBeVisible();

    // 1) Importa .uaifoot gerado pelo desktop/CLI
    const [importChooser] = await Promise.all([
      page.waitForEvent('filechooser'),
      page.getByTestId('import-save-btn').click(),
    ]);
    await importChooser.setFiles(desktopSavePath);

    const importedSlot = page.getByTestId('save-slot-desktop-origin');
    await expect(importedSlot).toBeVisible();
    const importedDateText = await page
      .getByTestId('save-slot-meta-desktop-origin')
      .locator('dd')
      .nth(1)
      .innerText();
    expect(importedDateText).toMatch(/^\d{2}\/\d{2}\/\d{4}$/);

    // 2) Carrega o save importado no motor WASM dentro do Web Worker
    await page.getByTestId('save-slot-load-desktop-origin').click();
    await expect(page.getByText(/Carreira "desktop-origin" carregada/i)).toBeVisible();

    // 3) Salva um novo slot no navegador (IndexedDB exclusivo do Worker)
    await page.getByTestId('save-slot-name-input').fill('Carreira Web');
    await page.getByTestId('save-slot-submit').click();

    const webSlot = page.getByTestId('save-slot-carreira-web');
    await expect(webSlot).toBeVisible();
    const webDateText = await page
      .getByTestId('save-slot-meta-carreira-web')
      .locator('dd')
      .nth(1)
      .innerText();
    expect(webDateText).toBe(importedDateText);

    // 4) Exporta o save do navegador como .uaifoot e valida no desktop/CLI
    const [download] = await Promise.all([
      page.waitForEvent('download'),
      page.getByTestId('save-slot-export-carreira-web').click(),
    ]);
    expect(download.suggestedFilename()).toBe('carreira-web.uaifoot');
    const exportedPath = join(workDir, 'web-exported.uaifoot');
    await download.saveAs(exportedPath);

    const exportedReplayOut = runCli(['replay', exportedPath]);
    const exportedBlake3Hash = parseReplayHash(exportedReplayOut);
    expect(exportedBlake3Hash).toBe(expectedBlake3Hash);

    // 5) Arquivo corrompido e versao incompativel exibem erro tratado sem travar a UI
    const [corruptChooser] = await Promise.all([
      page.waitForEvent('filechooser'),
      page.getByTestId('import-save-btn').click(),
    ]);
    await corruptChooser.setFiles(corruptedSavePath);
    await expect(page.getByRole('alert')).toContainText(/não é um save \.uaifoot válido/i);

    const [incompatChooser] = await Promise.all([
      page.waitForEvent('filechooser'),
      page.getByTestId('import-save-btn').click(),
    ]);
    await incompatChooser.setFiles(incompatibleSavePath);
    await expect(page.getByRole('alert')).toContainText(/v99/);

    // 6) Garante que a main thread nunca abriu o IndexedDB diretamente
    const mainThreadOpenedIdb = await page.evaluate(
      () => (window as unknown as { __mainThreadIdbOpened: boolean }).__mainThreadIdbOpened,
    );
    expect(mainThreadOpenedIdb).toBe(false);
  });

  test('bloqueia segunda aba no mesmo save com Web Locks e exibe aviso claro', async ({
    context,
  }) => {
    const pageA = await context.newPage();
    await pageA.goto('/saves');
    await expect(pageA.getByTestId('saves-screen')).toBeVisible();

    const [chooser] = await Promise.all([
      pageA.waitForEvent('filechooser'),
      pageA.getByTestId('import-save-btn').click(),
    ]);
    await chooser.setFiles(desktopSavePath);
    await expect(pageA.getByTestId('save-slot-desktop-origin')).toBeVisible();

    // Aba A abre o slot e passa a deter o Web Lock exclusivo `uaifoot:save:desktop-origin`
    await pageA.getByTestId('save-slot-load-desktop-origin').click();
    await expect(pageA.getByText(/Carreira "desktop-origin" carregada/i)).toBeVisible();

    // Aba B abre no mesmo contexto e ve aviso de outra aba dona do save
    const pageB = await context.newPage();
    await pageB.goto('/saves');
    await expect(pageB.getByTestId('save-slot-desktop-origin')).toBeVisible();
    await expect(pageB.getByTestId('duplicate-tab-banner')).toBeVisible();

    // Aba B tenta carregar o mesmo slot -> bloqueado pelo Web Lock com aviso claro
    await pageB.getByTestId('save-slot-load-desktop-origin').click();
    await expect(pageB.getByRole('alert')).toContainText(/já está aberto em outra aba/i);

    // Ao fechar Aba A, Web Lock e liberado automaticamente e Aba B consegue abrir o save
    await pageA.close();
    await pageB.getByTestId('save-slot-load-desktop-origin').click();
    await expect(pageB.getByText(/Carreira "desktop-origin" carregada/i)).toBeVisible();

    await pageB.close();
  });
});
