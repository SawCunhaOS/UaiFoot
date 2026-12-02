import { resolve } from 'node:path';
import { expect, test, type Page } from '@playwright/test';
import {
  attachConsoleGuard,
  expectAxeClean,
  expectNoHorizontalOverflow,
  expectVisibleFocusRing,
  tabUntilFocused,
} from './helpers';

// Fixture deterministica gerada com data/sample/ (seed=2, offer=0, snap_day=18):
// dia 19 dispara Alerta (<50), dia 26 dispara Ultimato (<30), dia 37 dispara Demissao (<15).
const UJ3_FIXTURE_PATH = resolve(import.meta.dirname, 'fixtures/uj3-low-confidence.uaifoot');

async function importAndLoadFixture(page: Page, keyboardOnly: boolean): Promise<void> {
  await page.goto('/saves');
  await expect(page.getByTestId('saves-screen')).toBeVisible();
  await expectNoHorizontalOverflow(page);
  await expectAxeClean(page);

  const [chooser] = await Promise.all([
    page.waitForEvent('filechooser'),
    keyboardOnly
      ? (async () => {
          await tabUntilFocused(page, '[data-testid="import-save-btn"]');
          await expectVisibleFocusRing(page);
          await page.keyboard.press('Enter');
        })()
      : page.getByTestId('import-save-btn').click(),
  ]);
  await chooser.setFiles(UJ3_FIXTURE_PATH);

  const slot = page.getByTestId('save-slot-uj3-low-confidence');
  await expect(slot).toBeVisible();

  if (keyboardOnly) {
    await tabUntilFocused(page, '[data-testid="save-slot-load-uj3-low-confidence"]');
    await expectVisibleFocusRing(page);
    await page.keyboard.press('Enter');
  } else {
    await page.getByTestId('save-slot-load-uj3-low-confidence').click();
  }
  await expect(page.getByText(/Carreira "uj3-low-confidence" carregada/i)).toBeVisible();

  if (keyboardOnly) {
    await tabUntilFocused(page, '[data-testid="saves-continue-btn"]');
    await expectVisibleFocusRing(page);
    await page.keyboard.press('Enter');
  } else {
    await page.getByTestId('saves-continue-btn').click();
  }

  await expect(page).toHaveURL(/\/inicio$/);
  await expect(page.getByTestId('inicio-screen')).toBeVisible();
}

async function clearBlockingInboxItems(page: Page, keyboardOnly: boolean): Promise<void> {
  if (!page.url().includes('/caixa-entrada')) {
    if (keyboardOnly) {
      await page.keyboard.press('2');
    } else {
      await page.getByTestId('nav-item-caixa-entrada').click();
    }
    await expect(page).toHaveURL(/\/caixa-entrada$/);
  }
  await expect(page.getByTestId('inbox-screen')).toBeVisible();
  await expectNoHorizontalOverflow(page);
  await expectAxeClean(page);

  for (let i = 0; i < 10; i += 1) {
    const actionBtn = page.locator('[data-testid="inbox-screen"] article button').first();
    if (!(await actionBtn.isVisible())) {
      break;
    }
    if (keyboardOnly) {
      await tabUntilFocused(page, '[data-testid="inbox-screen"] article button');
      await expectVisibleFocusRing(page);
      await page.keyboard.press('Enter');
    } else {
      await actionBtn.click();
    }
    await page.waitForTimeout(150);
  }

  if (keyboardOnly) {
    await page.keyboard.press('1');
  } else {
    await page.getByTestId('nav-item-inicio').click();
  }
  await expect(page).toHaveURL(/\/inicio$/);
}

async function readBoardConfidenceValue(page: Page): Promise<number> {
  const raw = await page
    .getByTestId('confidence-board')
    .locator('[role="meter"]')
    .getAttribute('aria-valuenow');
  const parsed = Number(raw);
  expect(Number.isFinite(parsed)).toBe(true);
  return parsed;
}

test.describe('UJ-3: Baixa confianca -> Alerta -> Ultimato -> Demissao -> Propostas (1366x768)', () => {
  test.use({ viewport: { width: 1366, height: 768 } });

  async function runDismissalJourney(page: Page, keyboardOnly: boolean): Promise<void> {
    const consoleGuard = attachConsoleGuard(page);

    await importAndLoadFixture(page, keyboardOnly);
    await expectNoHorizontalOverflow(page);
    await expectAxeClean(page);

    let sawAlert = false;
    let sawUltimatum = false;
    let sawDismissal = false;

    for (let step = 0; step < 30; step += 1) {
      if (page.url().includes('/demissao')) {
        sawDismissal = true;
        break;
      }

      if (page.url().includes('/caixa-entrada')) {
        await clearBlockingInboxItems(page, keyboardOnly);
      }

      if (page.url().includes('/inicio') && (await page.getByTestId('confidence-card').isVisible())) {
        const goalText = (await page.getByTestId('confidence-goal').innerText()).trim();
        const boardVal = await readBoardConfidenceValue(page);

        if (!sawAlert && /Alerta:/i.test(goalText)) {
          expect(boardVal, 'Alerta deve ocorrer com confianca da diretoria < 50').toBeLessThan(50);
          expect(sawUltimatum, 'Alerta deve preceder Ultimato').toBe(false);
          sawAlert = true;
          await expectNoHorizontalOverflow(page);
          await expectAxeClean(page);
        }

        if (!sawUltimatum && /Ultimato:/i.test(goalText)) {
          expect(sawAlert, 'Ultimato nao pode pular o estagio de Alerta').toBe(true);
          expect(boardVal, 'Ultimato deve ocorrer com confianca da diretoria < 30').toBeLessThan(
            30,
          );
          sawUltimatum = true;
          await expectNoHorizontalOverflow(page);
          await expectAxeClean(page);
        }
      }

      // Se houver itens bloqueantes na barra superior, responde na Caixa de entrada
      if (await page.getByTestId('topbar-advance-blocked').isVisible()) {
        await clearBlockingInboxItems(page, keyboardOnly);
        continue;
      }

      // Avanca ate o proximo jogo (mouse ou Espaco)
      const prevDate = (await page.getByTestId('topbar-date').innerText()).trim();
      if (keyboardOnly) {
        // Garante que o foco nao esteja em um botao/link antes de pressionar Espaco (shortcuts.ts)
        await page.evaluate(() => {
          const main = document.getElementById('main-content');
          main?.focus();
        });
        await page.keyboard.press('Space');
      } else {
        await page.getByTestId('topbar-advance-btn').click();
      }

      // Aguarda a data mudar (e avanco concluir), ou bloquear, ou transicionar para /demissao ou /caixa-entrada
      await page.waitForFunction(
        (beforeDate) => {
          if (window.location.pathname.includes('/demissao')) return true;
          if (window.location.pathname.includes('/caixa-entrada')) return true;
          if (document.querySelector('[data-testid="topbar-advance-blocked"]')) return true;
          const dateEl = document.querySelector('[data-testid="topbar-date"]');
          const btn = document.querySelector<HTMLButtonElement>('[data-testid="topbar-advance-btn"]');
          const curDate = dateEl ? (dateEl.textContent || '').trim() : '';
          return Boolean(btn && !btn.disabled && curDate && curDate !== beforeDate);
        },
        prevDate,
        { timeout: 30_000 },
      );

      if (page.url().includes('/demissao')) {
        sawDismissal = true;
        break;
      }
    }

    // Garante todos os estagios sem pular nenhum
    expect(sawAlert, 'UJ-3 deve passar pelo estagio de Alerta (<50)').toBe(true);
    expect(sawUltimatum, 'UJ-3 deve passar pelo estagio de Ultimato (<30)').toBe(true);
    expect(sawDismissal, 'UJ-3 deve chegar a tela de Demissao (<15)').toBe(true);

    // Valida tela de Demissao
    await expect(page).toHaveURL(/\/demissao$/);
    await expect(page.getByTestId('demissao-screen')).toBeVisible();
    await expect(page.getByTestId('demissao-severance')).toBeVisible();
    await expect(page.getByTestId('demissao-reputation-delta')).toBeVisible();
    await expectNoHorizontalOverflow(page);
    await expectAxeClean(page);

    // Retorna para /propostas
    if (keyboardOnly) {
      await tabUntilFocused(page, '[data-testid="demissao-go-offers"]');
      await expectVisibleFocusRing(page);
      await page.keyboard.press('Enter');
    } else {
      await page.getByTestId('demissao-go-offers').click();
    }

    await expect(page).toHaveURL(/\/propostas$/);
    await expect(page.getByTestId('propostas-screen')).toBeVisible();

    // Avanca dias sem clube ate chegarem novas propostas
    for (let i = 0; i < 20; i += 1) {
      if (await page.getByTestId('offer-compare-grid').isVisible()) {
        break;
      }
      const waitBtn = page.getByRole('button', { name: /Avançar o tempo/i });
      if (await waitBtn.isVisible()) {
        if (keyboardOnly) {
          await tabUntilFocused(page, 'main button.uaifoot-btn-primary:not([disabled])');
          await expectVisibleFocusRing(page);
          await page.keyboard.press('Enter');
        } else {
          await waitBtn.click();
        }
      }
      await page.waitForTimeout(200);
    }

    await expect(page.getByTestId('offer-compare-grid')).toBeVisible();
    const newOfferCount = await page.locator('article[data-testid^="offer-card-"]').count();
    expect(newOfferCount).toBeGreaterThanOrEqual(1);
    await expectNoHorizontalOverflow(page);
    await expectAxeClean(page);

    consoleGuard.assertClean();
  }

  test('completa UJ-3 com mouse passando por Alerta -> Ultimato -> Demissao -> novas propostas', async ({
    page,
  }) => {
    await runDismissalJourney(page, false);
  });

  test('completa UJ-3 exclusivamente por teclado com foco visivel #4ADE80 e axe AA', async ({
    page,
  }) => {
    await runDismissalJourney(page, true);
  });
});
