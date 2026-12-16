import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { RouterProvider, createMemoryHistory } from '@tanstack/react-router';
import { GameClientContext, type GameClient } from '@/client/GameClient';
import type {
  LiveCommandDto,
  LivePlayerDto,
  LiveTeamDto,
  MatchLiveDto,
  MatchStepUntilDto,
  UserCommand,
} from '@/client/types';
import { createAppRouter } from '@/router';
import { useSessionStore } from '@/state/sessionStore';
import { useUiStore } from '@/store/uiStore';

const club = (id: number, name: string) => ({
  id,
  name,
  escudo: {
    type: 'gerado' as const,
    data: { cores: { primaria: '#0000aa', secundaria: '#ffffff' }, padrao: 'faixa' as const },
  },
});

const side = (id: number, name: string) => ({ club: club(id, name), isUser: id === 1, goals: 0, scorers: [], sentOff: [] });
const zero = { possession: 50, shots: 0, onTarget: 0, corners: 0, fouls: 0, yellowCards: 0, redCards: 0 };

const player = (id: number, name: string, cell: { col: number; row: number } | null | undefined): LivePlayerDto => ({
  player: {
    id,
    name,
    shirtNumber: id,
    pos: 'ZAG',
    condition: 80,
    block: null,
    slot: cell === undefined ? null : { cell, pos: cell ? 'ZAG' : 'GOL', familiarity: 'natural', lossPercent: 0 },
  },
  strength: 70,
  goals: 0,
  yellowCards: 0,
  inTreatment: false,
  playingHurt: false,
  fits: cell === undefined ? [{ cell: null, pos: 'ZAG', familiarity: 'improvisado', lossPercent: 25 }] : [],
  bestReserve: null,
});

const team = (): LiveTeamDto => ({
  grid: [['ZAG', 'ZAG']],
  formations: ['4-4-2', '4-3-3'],
  formationId: '4-4-2',
  posture: 'equilibrada',
  players: [
    player(1, 'Goleiro', null),
    player(2, 'Beto', { col: 0, row: 0 }),
    player(3, 'Caio', { col: 1, row: 0 }),
    player(12, 'Reserva', undefined),
  ],
  substitutions: {
    used: 1,
    max: 5,
    windowsUsed: 1,
    windowsMax: 3,
    freeWindow: false,
    canSubstitute: true,
    extraTimeSubs: 1,
    extraTimeWindows: 1,
    halfTimeCountsWindow: false,
    minPlayers: 7,
  },
  canIntervene: true,
  injury: null,
  halfTime: null,
  shootoutTakers: [],
  suggestions: [],
  blockedSwaps: [],
});

let current: MatchLiveDto;
let sent: LiveCommandDto[];
let steps: MatchStepUntilDto[];
let onSend: (command: LiveCommandDto) => void;

const base = (): MatchLiveDto => ({
  matchId: 9,
  date: '2026-03-04',
  competitionName: 'Liga Mineira',
  started: true,
  finished: false,
  userMatch: { matchId: 9, minute: 30, stoppage: 0, phase: 'firstHalf', shootout: null, home: side(1, 'Jatobá'), away: side(2, 'Vale Azul') },
  events: [],
  stats: { home: zero, away: zero },
  parallelMatches: [],
  userTeam: team(),
});

function open() {
  const client = {
    jogo: {
      view: async (key: string) => {
        if (key === 'matchLive') return structuredClone(current);
        throw new Error('fora do teste');
      },
      send: async (cmd: UserCommand) => {
        if (cmd.type !== 'aoVivo') throw new Error('fora do teste');
        onSend(cmd.data.command);
        sent.push(cmd.data.command);
      },
      matchStep: async (until: MatchStepUntilDto) => {
        steps.push(until);
        current.userTeam!.injury = null;
        current.userTeam!.halfTime = null;
        return { type: 'played' as const };
      },
      player: () => new Promise(() => undefined),
    },
    settings: { get: async () => ({}) },
    saves: {},
  } as unknown as GameClient;
  const router = createAppRouter({ history: createMemoryHistory({ initialEntries: ['/partida/9'] }) });
  render(
    <GameClientContext.Provider value={client}>
      <QueryClientProvider client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}>
        <RouterProvider router={router} />
      </QueryClientProvider>
    </GameClientContext.Provider>,
  );
}

const openPanel = async () => {
  open();
  fireEvent.click(await screen.findByRole('button', { name: 'Substituições e tática' }));
  return screen.getByRole('dialog');
};

const swap = { type: 'substituir', data: { outId: 2, inId: 12 } };

describe('Substituições e intervalo', () => {
  beforeEach(() => {
    current = base();
    sent = [];
    steps = [];
    onSend = () => undefined;
    useSessionStore.setState({ hasSave: true, activeClub: { id: '1', name: 'Jatobá' } });
    useUiStore.setState({ playerTrigger: null, playerFailed: false });
  });
  afterEach(() => {
    vi.useRealTimers();
    vi.restoreAllMocks();
    cleanup();
    useSessionStore.getState().resetSession();
  });

  it('mostra regras e contadores e troca arrastando o reserva sobre o titular', async () => {
    const dialog = await openPanel();
    expect(dialog).toHaveTextContent('Trocas: 1 de 5');
    expect(dialog).toHaveTextContent('Paradas: 1 de 3');
    expect(dialog).toHaveTextContent('Quem sai não volta');
    expect(within(dialog).getByTestId('card-12')).toHaveTextContent('⚡80%');
    fireEvent.dragStart(within(dialog).getByTestId('bench-12'));
    fireEvent.drop(within(dialog).getByTestId('cell-0-0').parentElement!);
    await waitFor(() => expect(sent).toEqual([swap]));
    expect(await within(dialog).findByText(/Troca feita: saiu Beto, entrou Reserva/)).toBeInTheDocument();
    expect(steps).toEqual([]);
  });

  it('escolhido quem sai, mostra o encaixe do motor e fecha a troca no banco', async () => {
    const dialog = await openPanel();
    fireEvent.click(within(dialog).getByTestId('cell-0-0'));
    expect(within(dialog).getByTestId('sub-out')).toHaveTextContent('SAINDO Beto');
    expect(within(dialog).getByTestId('card-12')).toHaveTextContent('improvisado −25%');
    fireEvent.click(within(dialog).getByTestId('bench-12'));
    await waitFor(() => expect(sent).toEqual([swap]));
  });

  it('pelo teclado: escolhe no banco, anda com as setas até o titular', async () => {
    const dialog = await openPanel();
    // `Enter` no reserva leva o foco ao campo
    fireEvent.click(within(dialog).getByTestId('bench-12'));
    expect(document.activeElement).toBe(within(dialog).getByTestId('cell-gk'));
    fireEvent.keyDown(document.activeElement!, { key: 'ArrowUp' });
    const target = document.activeElement as HTMLElement;
    expect(target.dataset.testid).toMatch(/^cell-\d-0$/);
    // `Enter` num botao dispara o clique
    fireEvent.click(target);
    await waitFor(() => expect(sent).toHaveLength(1));
    expect(sent[0]).toMatchObject({ type: 'substituir', data: { inId: 12 } });
  });

  it('esgotadas as paradas, recusa com o motivo e não envia', async () => {
    Object.assign(current.userTeam!.substitutions, { windowsUsed: 3, canSubstitute: false });
    const dialog = await openPanel();
    fireEvent.click(within(dialog).getByTestId('bench-12'));
    fireEvent.click(within(dialog).getByTestId('cell-0-0'));
    expect(within(dialog).getAllByText(/as 3 paradas já foram usadas/).length).toBeGreaterThan(0);
    expect(sent).toEqual([]);
  });

  it('a recusa do motor aparece e o time fica como estava', async () => {
    onSend = () => {
      throw new Error('substituicao.limite_atingido');
    };
    const dialog = await openPanel();
    fireEvent.click(within(dialog).getByTestId('bench-12'));
    fireEvent.click(within(dialog).getByTestId('cell-0-0'));
    expect(await within(dialog).findByText(/O motor recusou a mudança/)).toBeInTheDocument();
  });

  it('formação e postura vão para o motor', async () => {
    const dialog = await openPanel();
    fireEvent.change(within(dialog).getByLabelText('Formação'), { target: { value: '4-3-3' } });
    await waitFor(() => expect(sent).toHaveLength(1));
    await waitFor(() => expect(within(dialog).getByLabelText('Postura do time')).toBeEnabled());
    fireEvent.change(within(dialog).getByLabelText('Postura do time'), { target: { value: 'ofensiva' } });
    await waitFor(() =>
      expect(sent).toEqual([
        { type: 'formacao', data: { formationId: '4-3-3' } },
        { type: 'postura', data: { posture: 'ofensiva' } },
      ]),
    );
  });

  it('no intervalo, a preleção não solta a bola; o 2º tempo só no confirmar', async () => {
    current.userMatch.phase = 'halfTime';
    current.userTeam!.halfTime = { talk: null, reactions: [] };
    onSend = () => {
      current.userTeam!.halfTime = {
        talk: 'pedirCalma',
        reactions: [{ playerId: 2, playerName: 'Beto', reaction: 'animado', effectPercent: 4 }],
      };
    };
    open();
    const dialog = await screen.findByRole('dialog', { name: 'Vestiário: intervalo' });
    expect(within(dialog).getByTestId('half-summary')).toHaveTextContent('Estatísticas');
    expect(screen.getByRole('button', { name: 'Iniciar' })).toBeDisabled();
    expect(screen.getByRole('button', { name: 'Pular para o resultado' })).toBeDisabled();
    fireEvent.click(within(dialog).getByRole('button', { name: 'Pedir calma' }));
    expect(await within(dialog).findByTestId('talk-reactions')).toHaveTextContent('Betosaiu animado (+4% no rendimento)');
    expect(within(dialog).getByRole('button', { name: 'Pedir calma' })).toHaveAttribute('aria-pressed', 'true');
    expect(within(dialog).getByRole('button', { name: 'Elogiar' })).toBeDisabled();
    fireEvent.click(within(dialog).getByRole('button', { name: 'Minimizar vestiário' }));
    expect(screen.queryByRole('dialog')).toBeNull();
    fireEvent.click(screen.getByRole('button', { name: 'Voltar ao vestiário' }));
    expect(steps).toEqual([]);
    fireEvent.click(screen.getByRole('button', { name: 'Confirmar e Iniciar 2º Tempo' }));
    await waitFor(() => expect(steps[0]).toEqual({ type: 'minutes', data: 1 }), { timeout: 3000 });
  });

  const injured = (canSubstitute: boolean) => {
    current.userTeam!.canIntervene = false;
    current.userTeam!.injury = {
      playerId: 2,
      playerName: 'Beto',
      days: 10,
      canSubstitute,
      sacrificeLossPercent: 40,
    };
  };

  it.each([
    ['Seguir no sacrifício (−40%)', 'seguirNoSacrificio'],
    ['Ficar com um a menos', 'sairSemReposicao'],
  ])('lesão sem trocas: o diálogo é obrigatório e "%s" decide', async (label, type) => {
    injured(false);
    open();
    const dialog = await screen.findByRole('dialog', { name: 'Beto se lesionou' });
    fireEvent.keyDown(document, { key: 'Escape' });
    fireEvent.click(screen.getByTestId('confirm-dialog-backdrop'));
    expect(sent).toEqual([]);
    expect(screen.getByRole('button', { name: 'Iniciar' })).toBeDisabled();
    expect(screen.getByRole('button', { name: 'Pular para o resultado' })).toBeDisabled();
    fireEvent.click(within(dialog).getByRole('button', { name: label }));
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
    expect(sent).toEqual([{ type, data: { playerId: 2 } }]);
    expect(steps).toEqual([{ type: 'minutes', data: 1 }]);
  });

  it('lesão com troca: só o lesionado sai, e o minuto roda em seguida', async () => {
    injured(true);
    open();
    const dialog = await screen.findByRole('dialog', { name: 'Beto se lesionou' });
    fireEvent.click(within(dialog).getByTestId('bench-12'));
    fireEvent.click(within(dialog).getByTestId('cell-1-0'));
    expect(within(dialog).getByText(/só Beto pode sair agora/)).toBeInTheDocument();
    fireEvent.click(within(dialog).getByTestId('bench-12'));
    fireEvent.click(within(dialog).getByTestId('cell-0-0'));
    await waitFor(() => expect(steps).toEqual([{ type: 'minutes', data: 1 }]));
    expect(sent).toEqual([swap]);
  });

  it('abrir as substituições segura o relógio; fechar o solta', async () => {
    open();
    await screen.findByTestId('live-match-view');
    vi.useFakeTimers();
    fireEvent.click(screen.getByRole('button', { name: 'Iniciar' }));
    fireEvent.click(screen.getByRole('button', { name: 'Substituições e tática' }));
    await act(() => vi.advanceTimersByTimeAsync(5000));
    expect(steps).toEqual([]);
    fireEvent.click(screen.getByRole('button', { name: 'Voltar à partida' }));
    await act(() => vi.advanceTimersByTimeAsync(1000));
    expect(steps).toEqual([{ type: 'minutes', data: 1 }]);
  });

  it('a lesão sem trocas mostra o prazo e não foca nenhuma escolha', async () => {
    injured(false);
    open();
    const dialog = await screen.findByRole('dialog', { name: 'Beto se lesionou' });
    expect(dialog).toHaveTextContent('Previsão de 10 dias fora.');
    expect(document.activeElement).toBe(dialog);
  });

  it.each([
    ['Seguir no sacrifício (−40%)', 'seguirNoSacrificio'],
    ['Ficar com um a menos', 'sairSemReposicao'],
  ])('lesão com troca disponível: "%s" decide uma vez só', async (label, type) => {
    injured(true);
    open();
    const dialog = await screen.findByRole('dialog', { name: 'Beto se lesionou' });
    expect(dialog).toHaveTextContent('Previsão de 10 dias fora.');
    const button = within(dialog).getByRole('button', { name: label });
    fireEvent.click(button);
    for (const other of ['Seguir no sacrifício (−40%)', 'Ficar com um a menos']) {
      expect(within(dialog).getByRole('button', { name: other })).toBeDisabled();
    }
    fireEvent.click(button);
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
    expect(sent).toEqual([{ type, data: { playerId: 2 } }]);
    expect(steps).toEqual([{ type: 'minutes', data: 1 }]);
  });

  it('o lesionado em atendimento ainda pode ser trocado', async () => {
    injured(true);
    current.userTeam!.players[1]!.inTreatment = true;
    open();
    const dialog = await screen.findByRole('dialog', { name: 'Beto se lesionou' });
    fireEvent.click(within(dialog).getByTestId('bench-12'));
    fireEvent.click(within(dialog).getByTestId('cell-0-0'));
    await waitFor(() => expect(sent).toEqual([swap]));
  });

  it.each([true, false])('a decisão recusada avisa do mesmo jeito (com troca: %s)', async (canSubstitute) => {
    vi.spyOn(console, 'error').mockImplementation(() => undefined);
    injured(canSubstitute);
    onSend = () => {
      throw new Error('motivo cru do motor');
    };
    open();
    const dialog = await screen.findByRole('dialog', { name: 'Beto se lesionou' });
    const button = within(dialog).getByRole('button', { name: 'Seguir no sacrifício (−40%)' });
    fireEvent.click(button);
    expect(await within(dialog).findByText('O motor recusou a decisão.')).toBeInTheDocument();
    expect(dialog).not.toHaveTextContent('motivo cru');
    await waitFor(() => expect(button).toBeEnabled());
    expect(steps).toEqual([]);
  });

  it('a preleção recusada avisa e continua no vestiário', async () => {
    vi.spyOn(console, 'error').mockImplementation(() => undefined);
    current.userMatch.phase = 'halfTime';
    current.userTeam!.halfTime = { talk: null, reactions: [] };
    onSend = () => {
      throw new Error('recusada');
    };
    open();
    const dialog = await screen.findByRole('dialog', { name: 'Vestiário: intervalo' });
    fireEvent.click(within(dialog).getByRole('button', { name: 'Elogiar' }));
    expect(await within(dialog).findByText('O motor recusou a preleção.')).toBeInTheDocument();
    await waitFor(() => expect(within(dialog).getByRole('button', { name: 'Elogiar' })).toBeEnabled());
    expect(steps).toEqual([]);
  });
});
