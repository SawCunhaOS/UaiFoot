import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { GameClientContext, type GameClient } from '@/client/GameClient';
import { ThemeProvider, applyThemeToDocument, useTheme } from '@/theme/ThemeProvider';
import {
  DARK_TOKENS,
  FOCUS_RING_COLOR,
  LIGHT_TOKENS,
  TARGETS,
  TYPOGRAPHY,
  clampFontScale,
  resolveThemeMode,
  themeToCssVariables,
  type SemanticTone,
} from '@/theme/tokens';

function relativeLuminance(hex: string): number {
  const clean = hex.replace('#', '');
  const parts = clean.match(/.{2}/g);
  if (!parts || parts.length !== 3) {
    throw new Error(`Cor hexadecimal invalida: ${hex}`);
  }
  const [r = 0, g = 0, b = 0] = parts.map((pair) => {
    const channel = parseInt(pair, 16) / 255;
    return channel <= 0.03928 ? channel / 12.92 : Math.pow((channel + 0.055) / 1.055, 2.4);
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrastRatio(hexA: string, hexB: string): number {
  const lumA = relativeLuminance(hexA);
  const lumB = relativeLuminance(hexB);
  const lighter = Math.max(lumA, lumB);
  const darker = Math.min(lumA, lumB);
  return (lighter + 0.05) / (darker + 0.05);
}

function ThemeConsumerProbe() {
  const { theme, fontScale, setTheme, toggleTheme, setFontScale } = useTheme();
  return (
    <div>
      <span data-testid="current-theme">{theme}</span>
      <span data-testid="current-scale">{fontScale}</span>
      <button type="button" onClick={() => setTheme('light')}>
        ir-claro
      </button>
      <button type="button" onClick={toggleTheme}>
        alternar
      </button>
      <button type="button" onClick={() => setFontScale(1.25)}>
        aumentar
      </button>
    </div>
  );
}

describe('Tokens de tema e contraste AA', () => {
  it('define exatamente a paleta do tema escuro e todos os papeis semanticos', () => {
    expect(DARK_TOKENS.bg.base).toBe('#0F1512');
    expect(DARK_TOKENS.bg.surface).toBe('#17201B');
    expect(DARK_TOKENS.bg.elevated).toBe('#1E2A23');
    expect(DARK_TOKENS.border.default).toBe('#2A3830');
    expect(DARK_TOKENS.border.subtle).toBe('#22302A');
    expect(DARK_TOKENS.text.primary).toBe('#E8EFEA');
    expect(DARK_TOKENS.text.secondary).toBe('#9FB0A5');
    expect(DARK_TOKENS.accent).toBe('#4ADE80');
    expect(DARK_TOKENS.focusRing).toBe('#4ADE80');
    expect(DARK_TOKENS.semantic).toEqual({
      success: '#4ADE80',
      warning: '#F5B841',
      danger: '#F87171',
      info: '#93C5FD',
      zonePromotion: '#4ADE80',
      zoneRelegation: '#F87171',
    });
  });

  it('anel de foco tem contraste >= 3:1 contra todos os fundos de cada tema', () => {
    for (const palette of [DARK_TOKENS, LIGHT_TOKENS]) {
      for (const bg of Object.values(palette.bg)) {
        expect(contrastRatio(palette.focusRing, bg)).toBeGreaterThanOrEqual(3);
      }
    }
    expect(contrastRatio(LIGHT_TOKENS.focusRing, '#F2F6F3')).toBeGreaterThanOrEqual(3);
    expect(contrastRatio(LIGHT_TOKENS.focusRing, '#FFFFFF')).toBeGreaterThanOrEqual(3);
  });

  it('mantem os mesmos papeis semanticos e contraste WCAG AA (>= 4.5:1) em dark e light', () => {
    const semanticKeys: SemanticTone[] = [
      'success',
      'warning',
      'danger',
      'info',
      'zonePromotion',
      'zoneRelegation',
    ];
    expect(Object.keys(LIGHT_TOKENS.semantic).sort()).toEqual([...semanticKeys].sort());
    expect(DARK_TOKENS.focusRing).toBe(FOCUS_RING_COLOR);

    for (const palette of [DARK_TOKENS, LIGHT_TOKENS]) {
      const backgrounds = [
        palette.bg.base,
        palette.bg.surface,
        palette.bg.elevated,
        palette.bg.subtle,
      ];
      const foregrounds = [
        palette.text.primary,
        palette.text.secondary,
        palette.accent,
        ...semanticKeys.map((tone) => palette.semantic[tone]),
      ];

      for (const bg of backgrounds) {
        for (const fg of foregrounds) {
          expect(contrastRatio(fg, bg)).toBeGreaterThanOrEqual(4.5);
        }
      }
      expect(contrastRatio(palette.text.onAccent, palette.accent)).toBeGreaterThanOrEqual(4.5);
    }
  });

  it('garante alvos minimos 36px/44px e fallbacks seguros para tema e escala', () => {
    expect(TARGETS.min).toBe('36px');
    expect(TARGETS.primary).toBe('44px');
    expect(resolveThemeMode('light')).toBe('light');
    expect(resolveThemeMode('dark')).toBe('dark');
    expect(resolveThemeMode('invalido')).toBe('dark');
    expect(resolveThemeMode(undefined)).toBe('dark');
    expect(clampFontScale(Number.NaN)).toBe(TYPOGRAPHY.scales.md);
    expect(clampFontScale(0.2)).toBe(TYPOGRAPHY.minScale);
    expect(clampFontScale(3)).toBe(TYPOGRAPHY.maxScale);
    expect(clampFontScale(1.15)).toBe(1.15);
  });

  it('gera variaveis CSS completas para dark e light com escala de fonte', () => {
    const darkVars = themeToCssVariables('dark', 1.15);
    expect(darkVars['--bg-base']).toBe('#0F1512');
    expect(darkVars['--bg-surface']).toBe('#17201B');
    expect(darkVars['--bg-elevated']).toBe('#1E2A23');
    expect(darkVars['--border-default']).toBe('#2A3830');
    expect(darkVars['--border-subtle']).toBe('#22302A');
    expect(darkVars['--text-primary']).toBe('#E8EFEA');
    expect(darkVars['--text-secondary']).toBe('#9FB0A5');
    expect(darkVars['--accent']).toBe('#4ADE80');
    expect(darkVars['--focus-ring']).toBe('#4ADE80');
    expect(darkVars['--font-scale']).toBe('1.15');
    expect(darkVars['--target-min']).toBe('36px');
    expect(darkVars['--target-primary']).toBe('44px');
    expect(darkVars['--font-sans']).toContain("'Inter'");
    expect(darkVars['--font-display']).toContain("'Space Grotesk'");

    const lightVars = themeToCssVariables('light', 1.25);
    expect(lightVars['--bg-base']).toBe(LIGHT_TOKENS.bg.base);
    expect(lightVars['--accent']).toBe(LIGHT_TOKENS.accent);
    expect(lightVars['--focus-ring']).toBe(LIGHT_TOKENS.focusRing);
    expect(lightVars['--font-scale']).toBe('1.25');
  });
});

describe('ThemeProvider', () => {
  afterEach(() => {
    cleanup();
    document.documentElement.removeAttribute('data-theme');
    document.documentElement.removeAttribute('style');
  });

  it('sincroniza data-theme, --font-scale e variaveis CSS no DOM sem reload', () => {
    applyThemeToDocument('dark', 1);

    render(
      <ThemeProvider initialTheme="dark" initialFontScale={1} syncWithClient={false}>
        <ThemeConsumerProbe />
      </ThemeProvider>,
    );

    expect(document.documentElement.dataset.theme).toBe('dark');
    expect(document.documentElement.style.getPropertyValue('--bg-base')).toBe('#0F1512');
    expect(document.documentElement.style.getPropertyValue('--font-scale')).toBe('1');
    expect(document.documentElement.style.getPropertyValue('--font-size-base')).toBe('14px');
    expect(document.documentElement.style.fontSize).toBe('');

    fireEvent.click(screen.getByText('ir-claro'));
    expect(screen.getByTestId('current-theme')).toHaveTextContent('light');
    expect(document.documentElement.dataset.theme).toBe('light');
    expect(document.documentElement.style.getPropertyValue('--bg-base')).toBe('#F2F6F3');

    fireEvent.click(screen.getByText('aumentar'));
    expect(screen.getByTestId('current-scale')).toHaveTextContent('1.25');
    expect(document.documentElement.style.getPropertyValue('--font-scale')).toBe('1.25');
    expect(document.documentElement.style.fontSize).toBe('');

    fireEvent.click(screen.getByText('alternar'));
    expect(document.documentElement.dataset.theme).toBe('dark');
  });

  it('carrega preferencias iniciais de GameClient.settings com fallback seguro', async () => {
    const mockClient: GameClient = {
      jogo: {
        appInfo: async () => ({ appVersion: '0.1.0', packId: null, platform: 'web' }),
        appInfoRaw: async () => '{}',
        calendar: async () => ({}) as never,
        player: async () => ({}) as never,
        newGame: async () => undefined,
        send: async () => undefined,
        view: async () => ({}) as never,
        viewRaw: async () => '{}',
      },
      saves: {
        list: async () => [],
        save: async () => ({
          id: 'slot',
          name: 'Slot',
          clubName: '',
          gameDate: '',
          appVersion: '0.1.0',
          packId: '',
          formatVersion: 0,
          isAutosave: false,
          updatedAtIso: '',
          status: 'ok',
        }),
        load: async () => undefined,
        delete: async () => undefined,
        exportSave: async () => null,
        importSave: async () => null,
        exportBytes: async () => new Uint8Array(),
      },
      settings: {
        get: async () => ({ theme: 'light', fontScale: 1.15 }),
        set: async () => undefined,
      },
    };

    render(
      <GameClientContext.Provider value={mockClient}>
        <ThemeProvider>
          <ThemeConsumerProbe />
        </ThemeProvider>
      </GameClientContext.Provider>,
    );

    await waitFor(() => {
      expect(screen.getByTestId('current-theme')).toHaveTextContent('light');
      expect(screen.getByTestId('current-scale')).toHaveTextContent('1.15');
    });
    expect(document.documentElement.dataset.theme).toBe('light');
    expect(document.documentElement.style.getPropertyValue('--font-scale')).toBe('1.15');
  });

  it('mantem fallback seguro quando settings.get() rejeita ou devolve payload invalido', async () => {
    const rejectingClient: GameClient = {
      jogo: {
        appInfo: async () => ({ appVersion: '0.1.0', packId: null, platform: 'web' }),
        appInfoRaw: async () => '{}',
        calendar: async () => ({}) as never,
        player: async () => ({}) as never,
        newGame: async () => undefined,
        send: async () => undefined,
        view: async () => ({}) as never,
        viewRaw: async () => '{}',
      },
      saves: {
        list: async () => [],
        save: async () => ({
          id: 'slot',
          name: 'Slot',
          clubName: '',
          gameDate: '',
          appVersion: '0.1.0',
          packId: '',
          formatVersion: 0,
          isAutosave: false,
          updatedAtIso: '',
          status: 'ok',
        }),
        load: async () => undefined,
        delete: async () => undefined,
        exportSave: async () => null,
        importSave: async () => null,
        exportBytes: async () => new Uint8Array(),
      },
      settings: {
        get: async () => Promise.reject(new Error('falha de leitura')),
        set: async () => undefined,
      },
    };

    render(
      <GameClientContext.Provider value={rejectingClient}>
        <ThemeProvider>
          <ThemeConsumerProbe />
        </ThemeProvider>
      </GameClientContext.Provider>,
    );

    await waitFor(() => {
      expect(document.documentElement.dataset.theme).toBe('dark');
    });
    expect(screen.getByTestId('current-theme')).toHaveTextContent('dark');
    expect(screen.getByTestId('current-scale')).toHaveTextContent('1');

    cleanup();

    const invalidPayloadClient: GameClient = {
      jogo: {
        appInfo: async () => ({ appVersion: '0.1.0', packId: null, platform: 'web' }),
        appInfoRaw: async () => '{}',
        calendar: async () => ({}) as never,
        player: async () => ({}) as never,
        newGame: async () => undefined,
        send: async () => undefined,
        view: async () => ({}) as never,
        viewRaw: async () => '{}',
      },
      saves: {
        list: async () => [],
        save: async () => ({
          id: 'slot',
          name: 'Slot',
          clubName: '',
          gameDate: '',
          appVersion: '0.1.0',
          packId: '',
          formatVersion: 0,
          isAutosave: false,
          updatedAtIso: '',
          status: 'ok',
        }),
        load: async () => undefined,
        delete: async () => undefined,
        exportSave: async () => null,
        importSave: async () => null,
        exportBytes: async () => new Uint8Array(),
      },
      settings: {
        get: async () => ({ theme: 'sepia' as unknown as 'dark', fontScale: Number.NaN }),
        set: async () => undefined,
      },
    };

    render(
      <GameClientContext.Provider value={invalidPayloadClient}>
        <ThemeProvider>
          <ThemeConsumerProbe />
        </ThemeProvider>
      </GameClientContext.Provider>,
    );

    await waitFor(() => {
      expect(document.documentElement.dataset.theme).toBe('dark');
    });
    expect(screen.getByTestId('current-theme')).toHaveTextContent('dark');
    expect(screen.getByTestId('current-scale')).toHaveTextContent('1');
  });

  it('nao sobrescreve alteracoes do usuario quando settings.get() resolve depois', async () => {
    let resolveSettings!: (value: { theme: 'dark' | 'light'; fontScale: number }) => void;
    const delayedClient: GameClient = {
      jogo: {
        appInfo: async () => ({ appVersion: '0.1.0', packId: null, platform: 'web' }),
        appInfoRaw: async () => '{}',
        calendar: async () => ({}) as never,
        player: async () => ({}) as never,
        newGame: async () => undefined,
        send: async () => undefined,
        view: async () => ({}) as never,
        viewRaw: async () => '{}',
      },
      saves: {
        list: async () => [],
        save: async () => ({
          id: 'slot',
          name: 'Slot',
          clubName: '',
          gameDate: '',
          appVersion: '0.1.0',
          packId: '',
          formatVersion: 0,
          isAutosave: false,
          updatedAtIso: '',
          status: 'ok',
        }),
        load: async () => undefined,
        delete: async () => undefined,
        exportSave: async () => null,
        importSave: async () => null,
        exportBytes: async () => new Uint8Array(),
      },
      settings: {
        get: () =>
          new Promise((resolve) => {
            resolveSettings = resolve;
          }),
        set: async () => undefined,
      },
    };

    render(
      <GameClientContext.Provider value={delayedClient}>
        <ThemeProvider>
          <ThemeConsumerProbe />
        </ThemeProvider>
      </GameClientContext.Provider>,
    );

    fireEvent.click(screen.getByText('ir-claro'));
    fireEvent.click(screen.getByText('aumentar'));

    resolveSettings({ theme: 'dark', fontScale: 1 });
    await Promise.resolve();

    expect(screen.getByTestId('current-theme')).toHaveTextContent('light');
    expect(screen.getByTestId('current-scale')).toHaveTextContent('1.25');
    expect(document.documentElement.dataset.theme).toBe('light');
    expect(document.documentElement.style.getPropertyValue('--font-scale')).toBe('1.25');
  });
});
