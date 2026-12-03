import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { RouterProvider, createMemoryHistory } from '@tanstack/react-router';
import { GameClientContext, type GameClient } from '@/client/GameClient';
import type { PlayerDrawerView, SquadView } from '@/client/types';
import { createAppRouter } from '@/router';
import { useSessionStore } from '@/state/sessionStore';
import { useUiStore } from '@/store/uiStore';

const group = (
  g: PlayerDrawerView['attributeGroups'][number]['group'],
  ...keys: string[]
): PlayerDrawerView['attributeGroups'][number] => ({
  group: g,
  attributes: keys.map((key, i) => ({ key, value: i === 0 ? 99 : 1 })),
});

const sheet: PlayerDrawerView = {
  id: 2,
  name: 'Bravo',
  club: {
    id: 0,
    name: 'Jatobá',
    division: 2,
    kit: { primaria: '#112233', secundaria: '#ffffff' },
    pattern: 'lisa',
  },
  shirtNumber: 3,
  nationCode: 'brasil',
  nationName: 'Brasil',
  pos: 'ZAG',
  age: 19,
  traits: ['Lider', 'Muralha'],
  overall: 80,
  avgRatingTenths: null,
  matchesPlayed: 0,
  attributeGroups: [
    group('tecnicos', 'finalizacao', 'passe', 'drible', 'cruzamento', 'desarme', 'cabeceio'),
    group('fisicos', 'velocidade', 'resistencia', 'forca'),
    group('mentais', 'posicionamento', 'decisao', 'lideranca', 'temperamento'),
    group('goleiro', 'reflexo', 'posicionamento', 'saidaDoGol'),
  ],
  condition: 90,
  tired: false,
  morale: 55,
  form: 50,
  statusTag: { type: 'lesionado', data: { dias: 4 } },
  potentialBand: null,
};

const squad: SquadView = {
  clubId: 0,
  clubName: 'Jatobá',
  professionals: [
    {
      id: 2,
      shirtNumber: 3,
      pos: 'ZAG',
      sector: 'defesa',
      name: 'Bravo',
      isCaptain: false,
      traits: [],
      age: 19,
      overall: 80,
      avgRatingTenths: null,
      condition: 90,
      tired: false,
      morale: 55,
      statusTag: { type: 'apto' },
      potentialBand: null,
    },
  ],
  youth: [],
};

function renderAt(url: string) {
  const client = {
    jogo: {
      view: async (key: string) => {
        if (key === 'squad') return structuredClone(squad);
        throw new Error('fora do teste');
      },
      player: async (id: number) => {
        if (id !== sheet.id) throw new Error('jogador nao encontrado');
        return structuredClone(sheet);
      },
    },
  } as unknown as GameClient;
  const router = createAppRouter({ history: createMemoryHistory({ initialEntries: [url] }) });
  render(
    <GameClientContext.Provider value={client}>
      <QueryClientProvider client={new QueryClient()}>
        <RouterProvider router={router} />
      </QueryClientProvider>
    </GameClientContext.Provider>,
  );
  return router;
}

describe('PlayerDrawer', () => {
  beforeEach(() => {
    useSessionStore.setState({
      hasSave: true,
      activeClub: { name: 'Jatobá' } as never,
    });
    useUiStore.setState({ playerTrigger: null, playerFailed: false });
  });
  afterEach(cleanup);

  it('abre pelo nome, prende o foco e Esc limpa o parametro e devolve o foco', async () => {
    const router = renderAt('/elenco');
    const trigger = await screen.findByRole('button', { name: 'Bravo' });
    const entries = router.history.length;
    // sem focar antes: o Safari nao foca o botao clicado
    fireEvent.click(trigger);
    const dialog = await screen.findByRole('dialog', { name: 'Bravo' });
    expect(router.state.location.search).toEqual({ player: 2 });
    expect(router.state.location.pathname).toBe('/elenco');
    const close = within(dialog).getByRole('button', { name: 'Fechar' });
    expect(document.activeElement).toBe(close);
    fireEvent.keyDown(document, { key: 'Tab', shiftKey: true });
    expect(dialog.contains(document.activeElement)).toBe(true);
    expect(document.activeElement).not.toBe(close);
    fireEvent.keyDown(document, { key: 'Tab' });
    expect(document.activeElement).toBe(close);
    // atalhos de secao ficam suspensos com a ficha aberta
    fireEvent.keyDown(close, { key: '1' });
    await new Promise((resolve) => setTimeout(resolve, 50));
    expect(router.state.location.pathname).toBe('/elenco');
    fireEvent.keyDown(document, { key: 'Escape' });
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
    expect(router.state.location.search).toEqual({});
    expect(document.activeElement).toBe(trigger);
    expect(router.history.length).toBe(entries);
  });

  it('abre pelo botao Ficha e Esc devolve o foco a ele', async () => {
    renderAt('/elenco');
    const trigger = await screen.findByRole('button', { name: 'Abrir a ficha de Bravo' });
    fireEvent.click(trigger);
    await screen.findByRole('dialog', { name: 'Bravo' });
    fireEvent.keyDown(document, { key: 'Escape' });
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
    expect(document.activeElement).toBe(trigger);
  });

  it('monta pelo deep link com cabecalho, grupos e estado, sem contrato', async () => {
    renderAt('/elenco?player=2');
    const dialog = await screen.findByRole('dialog', { name: 'Bravo' });
    const text = dialog.textContent ?? '';
    for (const expected of [
      'Jatobá · 2ª divisão',
      'Líder, Muralha',
      's/n',
      '(0 jogos)',
      'Lesionado 4 dias',
    ]) {
      expect(text).toContain(expected);
    }
    const fact = (label: string) =>
      within(dialog).getByText(label, { selector: 'dt' }).nextElementSibling?.textContent;
    expect(['Camisa', 'Posição', 'Idade', 'Força'].map(fact)).toEqual(['3', 'ZAG', '19', '80']);
    expect(
      ['Condição', 'Moral', 'Forma'].map((name) =>
        within(dialog).getByRole('meter', { name }).getAttribute('aria-valuenow'),
      ),
    ).toEqual(['90', '55', '50']);
    expect(within(dialog).getByTestId('kit-svg')).toBeTruthy();
    expect(within(dialog).getByTestId('country-flag').getAttribute('data-country-code')).toBe('BRA');
    expect(
      within(dialog)
        .getAllByRole('heading', { level: 3 })
        .map((h) => h.textContent),
    ).toEqual(['Técnicos', 'Físicos', 'Mentais', 'Goleiro', 'Estado']);
    expect(within(dialog).getByRole('meter', { name: 'Saída do gol' })).toBeTruthy();
    expect(within(dialog).getByRole('meter', { name: 'Finalização' }).getAttribute('aria-valuenow')).toBe('99');
    expect(text).not.toMatch(/sal[aá]rio|contrato|satisfa|valor de mercado/i);
  });

  it.each(['999', 'abc', '-1'])('deep link invalido (%s) fecha e avisa', async (id) => {
    const router = renderAt(`/elenco?player=${id}`);
    expect(await screen.findByText(/não deu para abrir a ficha deste atleta/i)).toBeTruthy();
    await waitFor(() => expect(router.state.location.search).toEqual({}));
    expect(screen.queryByRole('dialog')).toBeNull();
  });
});
