import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import {
  RouterProvider,
  createMemoryHistory,
  createRootRoute,
  createRouter,
} from '@tanstack/react-router';
import { GameClientContext, type GameClient } from '@/client/GameClient';
import type { TacticsBoardView, TacticsPlayerDto, UserCommand } from '@/client/types';
import { TaticaScreen } from '@/screens/tatica/TaticaScreen';

const player = (
  id: number,
  name: string,
  extra: Partial<TacticsPlayerDto> = {},
): TacticsPlayerDto => ({
  id,
  name,
  shirtNumber: null,
  pos: 'MEI',
  condition: 90,
  block: null,
  slot: null,
  ...extra,
});

const view: TacticsBoardView = {
  clubId: 0,
  panel: null,
  suggestions: [],
  problems: [],
  grid: [
    ['LD', 'ZAG'],
    ['PD', 'MEI'],
  ],
  players: [
    player(1, 'Goleiro', {
      slot: { cell: null, pos: 'GOL', familiarity: 'natural', lossPercent: 0 },
    }),
    player(2, 'Meia', {
      slot: { cell: { col: 0, row: 1 }, pos: 'PD', familiarity: 'improvisado', lossPercent: 25 },
    }),
    player(3, 'Beque', {
      slot: { cell: { col: 1, row: 0 }, pos: 'ZAG', familiarity: 'adaptado', lossPercent: 10 },
    }),
    player(4, 'Reserva'),
    player(5, 'Gancho', { block: { type: 'suspenso', data: { jogos: 2 } } }),
    player(6, 'Machucado', { block: { type: 'lesionado', data: { dias: 12 } } }),
  ],
};

let sent: UserCommand[];
let current: TacticsBoardView;
let reads: number;
let onSend: () => void;

async function renderScreen() {
  const client = {
    jogo: {
      view: async () => {
        reads += 1;
        return structuredClone(current);
      },
      send: async (cmd: UserCommand) => {
        sent.push(cmd);
        onSend();
      },
    },
  } as unknown as GameClient;
  const router = createRouter({
    routeTree: createRootRoute({ component: TaticaScreen }),
    history: createMemoryHistory(),
  });
  render(
    <QueryClientProvider client={new QueryClient()}>
      <GameClientContext.Provider value={client}>
        <RouterProvider router={router} />
      </GameClientContext.Provider>
    </QueryClientProvider>,
  );
  await screen.findByRole('grid');
}

const cell = (key: string) => screen.getByTestId(`cell-${key}`);
const bench = (id: number) => screen.getByTestId(`bench-${id}`);
const command = (playerId: number, to: { col: number; row: number } | null) => ({
  type: 'definirEscalacao',
  data: { playerId, cell: to },
});
const expectSent = (...cmds: unknown[]) => waitFor(() => expect(sent).toEqual(cmds));
// a mutacao so chama o motor num proximo tick
const flush = () => act(() => new Promise<void>((done) => setTimeout(done, 0)));

beforeEach(() => {
  sent = [];
  current = structuredClone(view);
  reads = 0;
  onSend = () => undefined;
});
afterEach(cleanup);

describe('TacticalGrid', () => {
  it('no banco as setas andam entre os reservas, e `Enter` leva o foco ao campo', async () => {
    await renderScreen();
    act(() => bench(4).focus());
    fireEvent.keyDown(bench(4), { key: 'ArrowDown' });
    expect(document.activeElement).toBe(bench(5));
    fireEvent.keyDown(bench(5), { key: 'ArrowUp' });
    expect(document.activeElement).toBe(bench(4));
    // fora de um item do banco a seta segue com o navegador
    const name = screen.getByRole('button', { name: 'Reserva' });
    expect(fireEvent.keyDown(name, { key: 'ArrowDown' })).toBe(true);
    fireEvent.click(bench(4));
    expect((document.activeElement as HTMLElement).dataset.testid).toMatch(/^cell-/);
  });

  it('mostra a posicao da celula e a familiaridade vinda do motor', async () => {
    await renderScreen();
    expect(cell('0-1').textContent).toContain('PD');
    expect(cell('0-1').textContent).toContain('improvisado −25%');
    expect(cell('1-0').textContent).toContain('adaptado −10%');
  });

  it('permuta dois titulares por clique origem→destino num so comando', async () => {
    await renderScreen();
    fireEvent.click(cell('0-1'));
    fireEvent.click(cell('1-0'));
    await expectSent(command(2, { col: 1, row: 0 }));
  });

  it('arrasta um reserva para o lugar de um titular', async () => {
    await renderScreen();
    fireEvent.dragStart(bench(4));
    fireEvent.drop(cell('0-1'));
    await expectSent(command(4, { col: 0, row: 1 }));
  });

  it('navega por setas e confirma origem e destino', async () => {
    await renderScreen();
    cell('gk').focus();
    fireEvent.keyDown(cell('gk'), { key: 'ArrowUp' });
    expect(document.activeElement).toBe(cell('1-0'));
    fireEvent.keyDown(cell('1-0'), { key: 'ArrowUp' });
    fireEvent.keyDown(cell('1-1'), { key: 'ArrowLeft' });
    expect(document.activeElement).toBe(cell('0-1'));
    // `Enter` num botao vira clique no navegador
    fireEvent.click(cell('0-1'));
    fireEvent.keyDown(cell('0-1'), { key: 'ArrowRight' });
    fireEvent.click(cell('1-1'));
    await expectSent(command(2, { col: 1, row: 1 }));
  });

  it.each([
    [5, 'suspenso (2 jogos)'],
    [6, 'lesionado 12 dias'],
  ])('bloqueia o atleta %i com o motivo', async (id, reason) => {
    await renderScreen();
    expect(bench(id).getAttribute('aria-disabled')).toBe('true');
    expect(bench(id).textContent).toContain(reason);
    fireEvent.click(bench(id));
    expect(screen.getByRole('alert').textContent).toContain(reason);
    fireEvent.click(cell('0-1'));
    // a celula so foi escolhida como origem: nada foi enviado
    fireEvent.keyDown(cell('0-1'), { key: 'Escape' });
    expect(fireEvent.dragStart(bench(id))).toBe(false);
    fireEvent.drop(cell('0-1'));
    await flush();
    expect(sent).toEqual([]);
  });

  it('nao deixa reserva em celula vazia nem o gol vazio', async () => {
    await renderScreen();
    fireEvent.click(bench(4));
    fireEvent.click(cell('0-0'));
    expect(screen.getByRole('alert').textContent).toContain('lugar de um titular');
    fireEvent.click(cell('gk'));
    fireEvent.click(cell('0-0'));
    expect(screen.getByRole('alert').textContent).toContain('gol');
    await flush();
    expect(sent).toEqual([]);
  });

  it('rotula o banco e as celulas com o que esta visivel', async () => {
    await renderScreen();
    expect(bench(4).getAttribute('aria-label')).toBe(
      'Escolher Reserva, sem número, MEI, condição 90%',
    );
    expect(cell('0-1').getAttribute('aria-label')).toContain('Meia, sem número');
    expect(cell('0-0').hasAttribute('aria-pressed')).toBe(false);
  });

  it('esquece o arrasto cancelado', async () => {
    await renderScreen();
    fireEvent.dragStart(bench(4));
    fireEvent.dragEnd(bench(4));
    fireEvent.drop(cell('0-1'));
    await flush();
    expect(sent).toEqual([]);
  });

  it('Esc cancela a origem escolhida', async () => {
    await renderScreen();
    fireEvent.click(cell('0-1'));
    expect(cell('0-1').getAttribute('aria-pressed')).toBe('true');
    fireEvent.keyDown(cell('0-1'), { key: 'Escape' });
    expect(cell('0-1').getAttribute('aria-pressed')).toBe('false');
    fireEvent.click(cell('1-0'));
    expect(cell('1-0').getAttribute('aria-pressed')).toBe('true');
    await flush();
    expect(sent).toEqual([]);
  });

  it('mostra a view nova depois do envio', async () => {
    onSend = () => {
      const meia = current.players.find((p) => p.id === 2);
      if (meia?.slot) meia.slot.cell = { col: 1, row: 1 };
    };
    await renderScreen();
    fireEvent.click(cell('0-1'));
    fireEvent.click(cell('1-1'));
    await waitFor(() => expect(cell('1-1').getAttribute('aria-label')).toContain('Meia'));
    expect(cell('0-1').getAttribute('aria-label')).not.toContain('Meia');
  });

  it('avisa a recusa do motor e rele a view', async () => {
    onSend = () => {
      throw new Error('recusado');
    };
    await renderScreen();
    const antes = reads;
    fireEvent.click(cell('0-1'));
    fireEvent.click(cell('1-0'));
    expect(await screen.findByText('Escalação não alterada')).toBeTruthy();
    await waitFor(() => expect(reads).toBeGreaterThan(antes));
  });
});
