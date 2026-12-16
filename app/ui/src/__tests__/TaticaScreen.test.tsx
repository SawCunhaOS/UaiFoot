import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import {
  RouterProvider,
  createMemoryHistory,
  createRootRoute,
  createRoute,
  createRouter,
} from '@tanstack/react-router';
import { GameClientContext, type GameClient } from '@/client/GameClient';
import type { HomeView, TacticsBoardView, UserCommand } from '@/client/types';
import { InicioScreen } from '@/screens/inicio/InicioScreen';
import { TaticaScreen } from '@/screens/tatica/TaticaScreen';

const player = (id: number, name: string, condition: number, col: number | null) => ({
  id,
  name,
  shirtNumber: null,
  pos: 'MEI',
  condition,
  block: null,
  slot:
    col === null
      ? null
      : { cell: { col, row: 0 }, pos: 'ZAG', familiarity: 'natural' as const, lossPercent: 0 },
});

const view: TacticsBoardView = {
  clubId: 0,
  grid: [['ZAG', 'ZAG']],
  players: [player(1, 'Cansado', 55, 0), player(2, 'Firme', 90, 1), player(3, 'Novo', 95, null)],
  panel: {
    formationId: '4-3-3',
    formations: ['4-3-3', '4-4-2'],
    posture: 'equilibrada',
    styles: ['marcacaoAlta'],
    strength: { overall: 61, defense: 60, midfield: 62, attack: 63 },
    captainId: 1,
    freeKickTakerId: 2,
    cornerTakerId: null,
    penaltyOrder: [1, 2],
    starters: [
      { playerId: 1, role: 'padrao', stance: null, markId: null },
      { playerId: 2, role: 'armador', stance: null, markId: null },
    ],
    markTargets: [{ id: 9, name: 'Rival', pos: 'CA' }],
    autoPreview: [],
    rotationPreview: [{ outId: 1, inId: 3, tired: false }],
    rotationThreshold: 70,
  },
  suggestions: [],
  problems: [],
};

let sent: UserCommand[];
let current: TacticsBoardView;

function renderApp(initial: '/' | '/tatica') {
  const home: HomeView = {
    currentDate: '2026-11-29',
    club: null,
    nextMatch: {
      matchId: 9,
      date: '2026-12-02',
      home: true,
      opponent: {
        id: 2,
        name: 'Vale Azul',
        escudo: {
          type: 'gerado',
          data: { cores: { primaria: '#0000aa', secundaria: '#ffffff' }, padrao: 'faixa' },
        },
      },
      stadium: null,
      competition: null,
      round: null,
    },
    confidence: null,
    mainStandings: null,
    feed: [],
  };
  const client = {
    jogo: {
      view: async (key: string) => structuredClone(key === 'home' ? home : current),
      send: async (cmd: UserCommand) => {
        sent.push(cmd);
      },
    },
  } as unknown as GameClient;
  const root = createRootRoute();
  const router = createRouter({
    routeTree: root.addChildren([
      createRoute({ getParentRoute: () => root, path: '/', component: InicioScreen }),
      createRoute({ getParentRoute: () => root, path: '/tatica', component: TaticaScreen }),
    ]),
    history: createMemoryHistory({ initialEntries: [initial] }),
  });
  render(
    <QueryClientProvider client={new QueryClient()}>
      <GameClientContext.Provider value={client}>
        <RouterProvider router={router} />
      </GameClientContext.Provider>
    </QueryClientProvider>,
  );
}

const open = async () => {
  renderApp('/tatica');
  await screen.findByRole('grid');
};
const change = (data: unknown) => ({ type: 'definirTatica', data: { change: data } });
const expectSent = (...cmds: unknown[]) => waitFor(() => expect(sent).toEqual(cmds));
const click = (name: string) => fireEvent.click(screen.getByRole('button', { name }));

beforeEach(() => {
  sent = [];
  current = structuredClone(view);
});
afterEach(cleanup);

describe('TaticaScreen', () => {
  it('mostra os paineis com a forca vinda do motor', async () => {
    await open();
    for (const name of [
      'Formação e estilo',
      'Postura',
      'Marcação',
      'Concentrar ataques',
      'Capitão e cobradores',
      'Jogador selecionado',
      'Banco e reservas',
    ]) {
      expect(screen.getByRole('heading', { name })).toBeInTheDocument();
    }
    expect(screen.getByTestId('strength-overall')).toHaveTextContent('61');
    expect(screen.getByLabelText('Linha de marcação')).toHaveValue('marcacaoAlta');
  });

  it('reordena os penaltis num so comando', async () => {
    await open();
    click('Descer Cansado nos pênaltis');
    await expectSent(change({ type: 'penaltis', data: { playerIds: [2, 1] } }));
  });

  it.each([
    ['Capitão: Firme', { type: 'capitao', data: { playerId: 2 } }],
    ['Cobrador de falta: Firme', { type: 'falta', data: { playerId: null } }],
    ['Cobrador de escanteio: Firme', { type: 'escanteio', data: { playerId: 2 } }],
  ])('%s', async (name, expected) => {
    await open();
    click(name);
    await expectSent(change(expected));
  });

  it('muda a funcao do atleta escolhido na grade', async () => {
    await open();
    fireEvent.click(screen.getByTestId('cell-1-0'));
    fireEvent.change(screen.getByLabelText('Função'), { target: { value: 'marcador' } });
    await expectSent(change({ type: 'funcao', data: { playerId: 2, role: 'marcador' } }));
  });

  it('desliga o estilo ligado ao escolher sem preferencia', async () => {
    await open();
    fireEvent.change(screen.getByLabelText('Linha de marcação'), { target: { value: '' } });
    await expectSent(change({ type: 'estilo', data: { style: 'marcacaoAlta', active: false } }));
  });

  it.each([
    ['Instrução', 'subirAoAtaque', { stance: 'subirAoAtaque', markId: 9 }],
    ['Marcar adversário', '', { stance: 'ficarNaDefesa', markId: null }],
  ])('mudar %s mantem o resto da instrucao', async (label, value, expected) => {
    Object.assign(current.panel!.starters[1]!, { stance: 'ficarNaDefesa', markId: 9 });
    await open();
    fireEvent.click(screen.getByTestId('cell-1-0'));
    fireEvent.change(screen.getByLabelText(label), { target: { value } });
    await expectSent(change({ type: 'instrucoes', data: { playerId: 2, ...expected } }));
  });

  it.each([
    ['Formação', '4-4-2', { type: 'formacao', data: { formationId: '4-4-2' } }],
    ['Postura do time', 'ofensiva', { type: 'postura', data: { posture: 'ofensiva' } }],
    ['Saída de bola', 'bolaLonga', { type: 'estilo', data: { style: 'bolaLonga', active: true } }],
    [
      'Corredor',
      'atacarPeloMeio',
      { type: 'estilo', data: { style: 'atacarPeloMeio', active: true } },
    ],
  ])('%s envia o comando', async (label, value, expected) => {
    await open();
    fireEvent.change(screen.getByLabelText(label), { target: { value } });
    await expectSent(change(expected));
  });

  it('contra-ataque envia o comando', async () => {
    await open();
    fireEvent.click(screen.getByRole('checkbox', { name: 'Contra-ataque' }));
    await expectSent(change({ type: 'estilo', data: { style: 'contraAtaque', active: true } }));
  });

  it('a previa avisa quem segue titular abaixo da condicao', async () => {
    current.panel!.rotationPreview = [{ outId: 1, inId: null, tired: true }];
    await open();
    click('Sugestão de rodízio');
    const dialog = screen.getByTestId('confirm-dialog');
    expect(dialog).toHaveTextContent('Cansado (55%) segue titular');
    expect(dialog).toHaveTextContent('vaga abaixo de 70%');
  });

  it.each([
    ['Sugestão de rodízio', 'aplicarRodizio', 'Sai Cansado (55%), entra Novo (95%)'],
    ['Escalação automática', 'aplicarEscalacaoAutomatica', 'Os titulares não mudam'],
  ])('%s so aplica depois de confirmar', async (button, type, preview) => {
    await open();
    click(button);
    expect(screen.getByTestId('confirm-dialog')).toHaveTextContent(preview);
    fireEvent.click(screen.getByTestId('confirm-dialog-cancel'));
    expect(screen.queryByTestId('confirm-dialog')).toBeNull();
    expect(sent).toEqual([]);
    click(button);
    fireEvent.click(within(screen.getByTestId('confirm-dialog')).getByText('Aplicar'));
    await expectSent({ type });
    await waitFor(() => expect(screen.queryByTestId('confirm-dialog')).toBeNull());
  });

  it('o Inicio leva a Tatica num clique', async () => {
    renderApp('/');
    fireEvent.click(await screen.findByRole('link', { name: 'Ajustar tática' }));
    expect(await screen.findByRole('grid')).toBeInTheDocument();
  });
});
