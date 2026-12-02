import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { expect, test, type Page } from '@playwright/test';
import {
  attachConsoleGuard,
  expectAxeClean,
  expectNoHorizontalOverflow,
  expectVisibleFocusRing,
  tabUntilFocused,
} from './helpers';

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

async function startCareerToInicio(page: Page, seed: string): Promise<string> {
  await page.goto('/novo-jogo');
  await expect(page.getByTestId('pack-step')).toBeVisible();
  await page.getByLabel(/^Seed$/i).fill(seed);
  await page.getByRole('button', { name: /^Avançar$/i }).click();

  await expect(page.getByTestId('ficha-step')).toBeVisible();
  await page.getByLabel(/Nome do técnico/i).fill('Tecnico UJ5');
  await expect(page.getByTestId('previsao-reputacao')).toContainText(/\d+/);
  await page.getByRole('button', { name: /^Avançar$/i }).click();

  await expect(page.getByTestId('opcoes-step')).toBeVisible();
  await page.getByRole('button', { name: /^Avançar$/i }).click();

  await expect(page.getByTestId('criar-step')).toBeVisible();
  await page.getByRole('button', { name: /Criar carreira/i }).click();

  await expect(page).toHaveURL(/\/propostas$/);
  for (let i = 0; i < 6; i += 1) {
    if (await page.getByTestId('offer-compare-grid').isVisible()) {
      break;
    }
    const waitBtn = page.getByRole('button', { name: /Avançar o tempo/i });
    if (await waitBtn.isVisible()) {
      await waitBtn.click();
    }
    await page.waitForTimeout(250);
  }

  await expect(page.getByTestId('offer-compare-grid')).toBeVisible();
  const firstOffer = page.locator('article[data-testid^="offer-card-"]').first();
  const clubName = (await firstOffer.locator('h3').innerText()).trim();
  await firstOffer.getByRole('button', { name: /Aceitar/i }).click();
  await page.getByRole('dialog').getByRole('button', { name: /Assinar|Confirmar|Aceitar/i }).click();

  await expect(page).toHaveURL(/\/inicio$/);
  await expect(page.getByTestId('inicio-screen')).toBeVisible();
  await expect(page.getByTestId('topbar-club-name')).toHaveText(clubName);
  return clubName;
}

test.describe('UJ-5: Avancar ate proximo jogo, salvar e exportar .uaifoot portavel (1366x768)', () => {
  test.use({ viewport: { width: 1366, height: 768 } });

  let workDir: string;

  test.beforeAll(() => {
    workDir = mkdtempSync(join(tmpdir(), 'uaifoot-uj5-e2e-'));
  });

  test.afterAll(() => {
    if (workDir) {
      rmSync(workDir, { recursive: true, force: true });
    }
  });

  test('avanca ate proximo jogo, salva, exporta .uaifoot com hash blake3 integro e reabre no mesmo dia', async ({
    page,
  }, testInfo) => {
    const consoleGuard = attachConsoleGuard(page);

    const clubName = await startCareerToInicio(page, '202705');
    await expectNoHorizontalOverflow(page);
    await expectAxeClean(page);

    const initialDate = (await page.getByTestId('topbar-date').innerText()).trim();
    expect(initialDate).toMatch(/^\d{2}\/\d{2}\/\d{4}$/);

    // Avanca ate o proximo jogo usando o botao principal da barra superior
    await page.getByTestId('topbar-advance-btn').click();
    await page.waitForFunction(
      (beforeDate) => {
        if (window.location.pathname.includes('/caixa-entrada')) return true;
        const btn = document.querySelector<HTMLButtonElement>('[data-testid="topbar-advance-btn"]');
        const dateEl = document.querySelector('[data-testid="topbar-date"]');
        const curDate = dateEl ? (dateEl.textContent || '').trim() : '';
        return Boolean(btn && !btn.disabled && curDate && curDate !== beforeDate);
      },
      initialDate,
      { timeout: 30_000 },
    );

    // Se interrompeu em Caixa de entrada, volta para Inicio
    if (page.url().includes('/caixa-entrada')) {
      await expectNoHorizontalOverflow(page);
      await expectAxeClean(page);
      await page.getByTestId('nav-item-inicio').click();
      await expect(page).toHaveURL(/\/inicio$/);
    }

    const advancedDate = (await page.getByTestId('topbar-date').innerText()).trim();
    expect(advancedDate).toMatch(/^\d{2}\/\d{2}\/\d{4}$/);
    expect(advancedDate).not.toBe(initialDate);
    await expectNoHorizontalOverflow(page);
    await expectAxeClean(page);

    // Navega para /saves via link da topbar (sem recarregar o Worker)
    await page.getByTestId('topbar-saves-link').click();
    await expect(page).toHaveURL(/\/saves$/);
    await expect(page.getByTestId('saves-screen')).toBeVisible();
    await expectNoHorizontalOverflow(page);
    await expectAxeClean(page);

    await page.getByTestId('save-slot-name-input').fill('UJ5 Portabilidade');
    await page.getByTestId('save-slot-submit').click();

    const slotCard = page.getByTestId('save-slot-uj5-portabilidade');
    await expect(slotCard).toBeVisible();
    const slotDate = (
      await page.getByTestId('save-slot-meta-uj5-portabilidade').locator('dd').nth(1).innerText()
    ).trim();
    expect(slotDate).toBe(advancedDate);

    const [download] = await Promise.all([
      page.waitForEvent('download'),
      page.getByTestId('save-slot-export-uj5-portabilidade').click(),
    ]);
    expect(download.suggestedFilename()).toBe('uj5-portabilidade.uaifoot');

    const exportedPath = join(workDir, 'uj5-portabilidade.uaifoot');
    await download.saveAs(exportedPath);

    // Valida integridade deterministica e hash blake3 pelo motor nativo (CLI)
    const replayOut = runCli(['replay', exportedPath]);
    const blake3Hash = parseReplayHash(replayOut);
    expect(blake3Hash).toMatch(/^[0-9a-f]{64}$/);

    // Grava artefato + metadados de handoff atomicamente (somente no projeto chromium para evitar corrida)
    const handoffDir = process.env.UAIFOOT_UJ5_HANDOFF_DIR;
    if (handoffDir && testInfo.project.name === 'chromium') {
      mkdirSync(handoffDir, { recursive: true });
      const handoffSaveTmp = join(handoffDir, `.uj5-browser-export.${process.pid}.tmp.uaifoot`);
      const handoffSave = join(handoffDir, 'uj5-browser-export.uaifoot');
      await download.saveAs(handoffSaveTmp);
      renameSync(handoffSaveTmp, handoffSave);

      const handoffMetaTmp = join(handoffDir, `.uj5-browser-export.${process.pid}.tmp.json`);
      const handoffMeta = join(handoffDir, 'uj5-browser-export.json');
      writeFileSync(
        handoffMetaTmp,
        JSON.stringify(
          {
            clubName,
            gameDateBr: advancedDate,
            blake3Hash,
          },
          null,
          2,
        ),
        'utf-8',
      );
      renameSync(handoffMetaTmp, handoffMeta);
    }

    // Recarrega a pagina (sessao limpa na memoria) e valida reabertura do slot no mesmo dia e clube
    await page.reload();
    await expect(page.getByTestId('save-slot-uj5-portabilidade')).toBeVisible();
    await page.getByTestId('save-slot-load-uj5-portabilidade').click();
    await expect(page.getByText(/Carreira "UJ5 Portabilidade" carregada/i)).toBeVisible();
    await page.getByTestId('saves-continue-btn').click();

    await expect(page).toHaveURL(/\/inicio$/);
    await expect(page.getByTestId('topbar-club-name')).toHaveText(clubName);
    await expect(page.getByTestId('topbar-date')).toHaveText(advancedDate);
    await expectNoHorizontalOverflow(page);
    await expectAxeClean(page);

    consoleGuard.assertClean();
  });

  test('executa UJ-5 exclusivamente por teclado (Espaco para avancar, Tab/Enter em saves)', async ({
    page,
  }) => {
    const consoleGuard = attachConsoleGuard(page);

    const clubName = await startCareerToInicio(page, '202706');
    const initialDate = (await page.getByTestId('topbar-date').innerText()).trim();

    // Move foco fora de controles interativos antes de pressionar Espaco (src/shortcuts.ts)
    await page.evaluate(() => {
      document.getElementById('main-content')?.focus();
    });
    await page.keyboard.press('Space');
    await page.waitForFunction(
      (beforeDate) => {
        if (window.location.pathname.includes('/caixa-entrada')) return true;
        const btn = document.querySelector<HTMLButtonElement>('[data-testid="topbar-advance-btn"]');
        const dateEl = document.querySelector('[data-testid="topbar-date"]');
        const curDate = dateEl ? (dateEl.textContent || '').trim() : '';
        return Boolean(btn && !btn.disabled && curDate && curDate !== beforeDate);
      },
      initialDate,
      { timeout: 30_000 },
    );

    if (page.url().includes('/caixa-entrada')) {
      await page.keyboard.press('1');
      await expect(page).toHaveURL(/\/inicio$/);
    }

    const advancedDate = (await page.getByTestId('topbar-date').innerText()).trim();
    expect(advancedDate).not.toBe(initialDate);

    // Navega para /saves usando apenas teclado (Tab ate link Saves + Enter)
    await tabUntilFocused(page, '[data-testid="topbar-saves-link"]');
    await expectVisibleFocusRing(page);
    await page.keyboard.press('Enter');
    await expect(page).toHaveURL(/\/saves$/);
    await expect(page.getByTestId('saves-screen')).toBeVisible();
    await tabUntilFocused(page, '[data-testid="save-slot-name-input"]');
    await expectVisibleFocusRing(page);
    await page.keyboard.type('UJ5 Teclado');

    await tabUntilFocused(page, '[data-testid="save-slot-submit"]');
    await expectVisibleFocusRing(page);
    await page.keyboard.press('Enter');

    await expect(page.getByTestId('save-slot-uj5-teclado')).toBeVisible();
    await tabUntilFocused(page, '[data-testid="save-slot-export-uj5-teclado"]');
    await expectVisibleFocusRing(page);

    const [download] = await Promise.all([
      page.waitForEvent('download'),
      page.keyboard.press('Enter'),
    ]);
    expect(download.suggestedFilename()).toBe('uj5-teclado.uaifoot');
    const exportedPath = join(workDir, 'uj5-teclado.uaifoot');
    await download.saveAs(exportedPath);
    expect(parseReplayHash(runCli(['replay', exportedPath]))).toMatch(/^[0-9a-f]{64}$/);

    // Recarrega e reabre o slot usando apenas teclado (Tab + Enter em Carregar e Continuar carreira)
    await page.reload();
    await expect(page.getByTestId('save-slot-uj5-teclado')).toBeVisible();
    await tabUntilFocused(page, '[data-testid="save-slot-load-uj5-teclado"]');
    await expectVisibleFocusRing(page);
    await page.keyboard.press('Enter');
    await expect(page.getByText(/Carreira "UJ5 Teclado" carregada/i)).toBeVisible();

    await tabUntilFocused(page, '[data-testid="saves-continue-btn"]');
    await expectVisibleFocusRing(page);
    await page.keyboard.press('Enter');

    await expect(page).toHaveURL(/\/inicio$/);
    await expect(page.getByTestId('topbar-club-name')).toHaveText(clubName);
    await expect(page.getByTestId('topbar-date')).toHaveText(advancedDate);
    await expectNoHorizontalOverflow(page);
    await expectAxeClean(page);
    consoleGuard.assertClean();
  });
});
