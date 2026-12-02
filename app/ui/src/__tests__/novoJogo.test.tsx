import { createElement } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, fireEvent, render, renderHook, screen, waitFor } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { GameClientContext, type GameClient } from '@/client/GameClient';
import { GameClientError, randomSeed, type NewGamePreview } from '@/client/types';
import { NovoJogoWizard } from '@/screens/novo-jogo/NovoJogoWizard';
import { FichaTecnicoStep } from '@/screens/ficha-tecnico/FichaTecnicoStep';
import { useNewGamePreview } from '@/api/useNewGame';
import { INITIAL_NEW_GAME_DRAFT, useUiStore } from '@/store/uiStore';

const PREVIEW: NewGamePreview = {
  previsao: { reputacao: 1234, soma: 30 },
  competicoes: [{ id: 'serie-d', nome: 'Série D', varDisponivel: true }],
};

function makeClient(overrides: Partial<GameClient['jogo']> = {}): GameClient {
  return {
    jogo: {
      appInfo: vi.fn(),
      appInfoRaw: vi.fn(),
      newGame: vi.fn(async () => undefined),
      previewNewGame: vi.fn(async () => PREVIEW),
      send: vi.fn(),
      view: vi.fn(),
      viewRaw: vi.fn(),
      ...overrides,
    } as unknown as GameClient['jogo'],
    saves: {} as GameClient['saves'],
    settings: {} as GameClient['settings'],
  };
}

function renderWizard(client: GameClient, onCreated = vi.fn()) {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  render(
    createElement(
      QueryClientProvider,
      { client: qc },
      createElement(
        GameClientContext.Provider,
        { value: client },
        createElement(NovoJogoWizard, { FichaStep: FichaTecnicoStep, onCreated }),
      ),
    ),
  );
  return onCreated;
}

const clickText = (name: string | RegExp) =>
  fireEvent.click(screen.getByRole('button', { name }));
const setAttr = (key: string, value: string) =>
  fireEvent.change(screen.getByTestId(`attr-${key}`), { target: { value } });

async function irParaFicha() {
  await waitFor(() => expect(screen.getByLabelText('Seed')).toHaveProperty('value', '42'));
  clickText('Avançar');
}

beforeEach(() => {
  useUiStore.setState({ draft: INITIAL_NEW_GAME_DRAFT });
  vi.spyOn(crypto, 'getRandomValues').mockImplementation(((a: Uint32Array) => {
    a[0] = 0;
    a[1] = 42;
    return a;
  }) as typeof crypto.getRandomValues);
});

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

describe('seed', () => {
  it('gera a seed pelo crypto do host como u64 decimal', () => {
    expect(randomSeed()).toBe('42');
  });

  it('bloqueia seed vazia ou nao u64 com feedback inline', async () => {
    renderWizard(makeClient());
    const seed = await screen.findByLabelText('Seed');
    fireEvent.change(seed, { target: { value: '' } });
    expect(screen.getByTestId('erro-seed')).toBeTruthy();
    expect(screen.getByRole('button', { name: 'Avançar' })).toHaveProperty('disabled', true);
    fireEvent.change(seed, { target: { value: '18446744073709551616' } });
    expect(screen.getByTestId('erro-seed').textContent).toContain('Seed inválida');
    fireEvent.change(seed, { target: { value: 'abc' } });
    expect(screen.getByRole('button', { name: 'Avançar' })).toHaveProperty('disabled', true);
    fireEvent.change(seed, { target: { value: '18446744073709551615' } });
    expect(screen.queryByTestId('erro-seed')).toBeNull();
    expect(screen.getByRole('button', { name: 'Avançar' })).toHaveProperty('disabled', false);
  });

  it('copia a seed para a area de transferencia', async () => {
    const writeText = vi.fn(async () => undefined);
    Object.defineProperty(navigator, 'clipboard', { value: { writeText }, configurable: true });
    renderWizard(makeClient());
    await waitFor(() => expect(screen.getByLabelText('Seed')).toHaveProperty('value', '42'));
    clickText('Copiar seed');
    await waitFor(() => expect(writeText).toHaveBeenCalledWith('42'));
    expect(screen.getByTestId('seed-copia-status').textContent).toContain('Seed copiada');
  });
});

describe('ficha do tecnico', () => {
  it('mostra pontos restantes, limita 1-20 e bloqueia soma acima de 30', async () => {
    renderWizard(makeClient());
    await irParaFicha();
    fireEvent.change(screen.getByLabelText('Nome do técnico'), { target: { value: 'Tite' } });
    expect(screen.getByTestId('pontos-restantes').textContent).toContain('0 de 30');

    setAttr('tatica', '99');
    expect(screen.getByTestId('attr-tatica')).toHaveProperty('value', '20');
    expect(screen.getByTestId('erro-soma')).toBeTruthy();
    expect(screen.getByRole('button', { name: 'Avançar' })).toHaveProperty('disabled', true);

    setAttr('tatica', '0');
    expect(screen.getByTestId('attr-tatica')).toHaveProperty('value', '1');
    expect(screen.getByTestId('pontos-restantes').textContent).toContain('4 de 30');
  });

  it('exibe a PrevisaoReputacao do motor e so avanca com previa valida', async () => {
    const client = makeClient();
    renderWizard(client);
    await irParaFicha();
    expect(screen.getByRole('button', { name: 'Avançar' })).toHaveProperty('disabled', true);
    fireEvent.change(screen.getByLabelText('Nome do técnico'), { target: { value: 'Tite' } });
    await waitFor(() =>
      expect(screen.getByTestId('previsao-reputacao').textContent).toContain('1234'),
    );
    await waitFor(() =>
      expect(client.jogo.previewNewGame).toHaveBeenCalledWith(
        expect.objectContaining({
          modo: 'carreira',
          coach: expect.objectContaining({ nome: 'Tite' }),
        }),
      ),
    );
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Avançar' })).toHaveProperty('disabled', false),
    );
  });
});

describe('navegacao e criacao', () => {
  it('voltar preserva pack, seed, nome, atributos e opcoes', async () => {
    renderWizard(makeClient());
    await irParaFicha();
    fireEvent.change(screen.getByLabelText('Nome do técnico'), { target: { value: 'Tite' } });
    setAttr('tatica', '6');
    setAttr('negociacao', '4');
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Avançar' })).toHaveProperty('disabled', false),
    );
    clickText('Avançar');
    fireEvent.change(await screen.findByLabelText(/Nível de caos/), { target: { value: '77' } });
    clickText('Voltar');
    expect(screen.getByLabelText('Nome do técnico')).toHaveProperty('value', 'Tite');
    expect(screen.getByTestId('attr-tatica')).toHaveProperty('value', '6');
    clickText('Avançar');
    expect(screen.getByLabelText(/Nível de caos/)).toHaveProperty('value', '77');
    clickText('Voltar');
    clickText('Voltar');
    expect(screen.getByLabelText('Pack')).toHaveProperty('value', 'sample-2027');
    expect(screen.getByLabelText('Seed')).toHaveProperty('value', '42');
  });

  it('cria o jogo via GameClient e navega para as propostas', async () => {
    const client = makeClient();
    const onCreated = renderWizard(client);
    await irParaFicha();
    fireEvent.change(screen.getByLabelText('Nome do técnico'), { target: { value: 'Tite' } });
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Avançar' })).toHaveProperty('disabled', false),
    );
    clickText('Avançar');
    clickText('Avançar');
    clickText('Criar carreira');
    await waitFor(() => expect(onCreated).toHaveBeenCalled());
    expect(client.jogo.newGame).toHaveBeenCalledWith(
      expect.objectContaining({
        packId: 'sample-2027',
        seed: '42',
        modo: 'carreira',
        coach: expect.objectContaining({ nome: 'Tite' }),
        options: expect.objectContaining({ caos: 50, autosaveDias: 7 }),
      }),
    );
  });

  it('falha ao carregar o pack mostra erro e mantem os dados preenchidos', async () => {
    const newGame = vi.fn(async () => {
      throw new GameClientError('engine', 'pack `sample-2027` ausente ou ilegivel');
    });
    renderWizard(makeClient({ newGame }));
    await irParaFicha();
    fireEvent.change(screen.getByLabelText('Nome do técnico'), { target: { value: 'Tite' } });
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Avançar' })).toHaveProperty('disabled', false),
    );
    clickText('Avançar');
    clickText('Avançar');
    clickText('Criar carreira');
    const alerta = await screen.findByTestId('erro-criar');
    expect(alerta.textContent).toContain('pack');
    expect(screen.queryByTestId('progress-modal')).toBeNull();
    expect(screen.getByTestId('criar-step').textContent).toContain('Tite');
    expect(useUiStore.getState().draft.coachName).toBe('Tite');
  });
});

async function irParaCriarLivre() {
  await waitFor(() => expect(screen.getByLabelText('Seed')).toHaveProperty('value', '42'));
  fireEvent.click(screen.getByLabelText(/Livre/));
  clickText('Avançar');
}

describe('modo livre, opcoes e erros', () => {
  it('modo livre envia newGame sem coach e com VAR e interrupcao marcados', async () => {
    const client = makeClient();
    const onCreated = renderWizard(client);
    await irParaCriarLivre();
    fireEvent.click(await screen.findByLabelText('Série D'));
    fireEvent.click(screen.getByLabelText('Início de mês'));
    clickText('Avançar');
    clickText('Criar carreira');
    await waitFor(() => expect(onCreated).toHaveBeenCalled());
    const req = vi.mocked(client.jogo.newGame).mock.calls[0]![0];
        expect(req).not.toHaveProperty('coach');
    expect(req.modo).toBe('livre');
    expect(req.options?.varPorCompeticao).toEqual([{ competicaoId: 'serie-d', ativo: false }]);
    expect(req.options?.interrupcoes).toEqual(['mesIniciado']);
  });

  it('so trata como pack ausente a mensagem "ausente ou ilegivel"', async () => {
    const newGame = vi.fn(async () => {
      throw new GameClientError('engine', 'pack `x` com formato invalido');
    });
    renderWizard(makeClient({ newGame }));
    await irParaCriarLivre();
    clickText('Avançar');
    clickText('Criar carreira');
    const alerta = await screen.findByTestId('erro-criar');
    expect(alerta.textContent).toContain('Não deu pra concluir');
    expect(alerta.textContent).not.toContain('Não achei o pack');
    // mudar de etapa descarta o erro de criacao
    clickText('Voltar');
    await waitFor(() => expect(screen.queryByTestId('erro-criar')).toBeNull());
  });

  it('trocar para modo livre estando na ficha volta para a etapa de pack', async () => {
    renderWizard(makeClient());
    await irParaFicha();
    expect(screen.getByLabelText('Nome do técnico')).toBeTruthy();
    act(() => useUiStore.getState().patchDraft({ mode: 'livre' }));
    expect(await screen.findByTestId('pack-step')).toBeTruthy();
  });

  it('trocar o pack limpa as escolhas de VAR', () => {
    useUiStore.getState().patchDraft({
      options: { ...INITIAL_NEW_GAME_DRAFT.options, varPorCompeticao: { 'serie-d': false } },
    });
    useUiStore.getState().patchDraft({ packId: 'outro' });
    expect(useUiStore.getState().draft.options.varPorCompeticao).toEqual({});
  });
});

describe('useNewGamePreview', () => {
  it('debounce do nome: varias teclas geram uma unica chamada', async () => {
    vi.useFakeTimers();
    try {
      const client = makeClient();
      const qc = new QueryClient();
      const wrapper = ({ children }: { children: React.ReactNode }) =>
        createElement(
          QueryClientProvider,
          { client: qc },
          createElement(GameClientContext.Provider, { value: client }, children),
        );
      const base = { ...INITIAL_NEW_GAME_DRAFT, seed: '1' };
      const { rerender } = renderHook(
        ({ nome }) => useNewGamePreview({ ...base, coachName: nome }, true),
        { wrapper, initialProps: { nome: 'T' } },
      );
      for (const nome of ['Ti', 'Tit', 'Tite']) {
        rerender({ nome });
        await act(async () => {
          await vi.advanceTimersByTimeAsync(50);
        });
      }
      await act(async () => {
        await vi.advanceTimersByTimeAsync(400);
      });
      const nomes = vi
        .mocked(client.jogo.previewNewGame!)
        .mock.calls.map((c) => c[0].coach?.nome);
      expect(nomes).toEqual(['T', 'Tite']);
    } finally {
      vi.useRealTimers();
    }
  });
});
