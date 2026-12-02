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
import type { ClubOfferDto, FreeModeClubDto, OffersView, UserCommand } from '@/client/types';
import { PropostasScreen } from '@/screens/propostas/PropostasScreen';
import { useSessionStore } from '@/state/sessionStore';

// sem `user-event` no projeto: o minimo de interacao sobre `fireEvent`
const userEvent = {
  setup: () => ({
    click: async (el: HTMLElement) => void fireEvent.click(el),
    selectOptions: async (el: HTMLElement, value: string) =>
      void fireEvent.change(el, { target: { value } }),
    clear: async (el: HTMLElement) => void fireEvent.change(el, { target: { value: '' } }),
    type: async (el: HTMLElement, value: string) => void fireEvent.change(el, { target: { value } }),
  }),
};

const crest = (cor: string) =>
  ({ type: 'gerado', data: { cores: { primaria: cor, secundaria: '#ffffff' }, padrao: 'lisa' } }) as const;

const offer = (id: number, name: string, extra: Partial<ClubOfferDto> = {}): ClubOfferDto => ({
  itemId: id,
  club: { id: 10 + id, name, escudo: crest('#aa0000') },
  division: 4,
  goalPosition: 3,
  salary: 1_200_000,
  durationYears: 2,
  clubBuyout: 5_000_000,
  coachBuyout: 2_500_000,
  goalBonus: 300_000,
  transferBudget: 8_000_000,
  exclusive: id === 1,
  round: 0,
  deadline: '2026-03-08',
  negotiable: true,
  ...extra,
});

const BASE: OffersView = {
  mode: 'carreira',
  currentDate: '2026-03-01',
  hasClub: false,
  offers: [],
  awaitingNextBatch: false,
  pendingResponse: false,
  freeClubs: [],
  divisions: [],
  states: [],
};

const free = (id: number, name: string, division: number, state: string | null): FreeModeClubDto => ({
  club: { id, name, escudo: crest('#0000aa') },
  division,
  state,
});

let sent: UserCommand[];
let view: OffersView;
// simula o motor: `failWhen` recusa comandos; `grantClub` diz se o dia firma o contrato
let failWhen: (cmd: UserCommand) => boolean;
let grantClub: boolean;

function renderScreen() {
  const client = {
    jogo: {
      view: async () => view,
      send: async (cmd: UserCommand) => {
        sent.push(cmd);
        if (failWhen(cmd)) {
          throw new Error('falha simulada');
        }
        if (cmd.type === 'avancarDia' && grantClub && sent.some((c) => c.type === 'aceitarProposta' || c.type === 'escolherClube')) {
          view = { ...view, hasClub: true };
        }
        if (cmd.type === 'recusarProposta') {
          view = {
            ...view,
            offers: view.offers.filter((o) => o.itemId !== cmd.data.itemId),
          };
          view = { ...view, awaitingNextBatch: view.offers.length === 0 };
        }
      },
    },
  } as unknown as GameClient;
  const root = createRootRoute();
  const routes = [
    createRoute({ getParentRoute: () => root, path: '/', component: PropostasScreen }),
    createRoute({ getParentRoute: () => root, path: '/inicio', component: () => <p data-testid="inicio-page" /> }),
    createRoute({ getParentRoute: () => root, path: '/novo-jogo', component: () => null }),
  ];
  const router = createRouter({
    routeTree: root.addChildren(routes),
    history: createMemoryHistory({ initialEntries: ['/'] }),
  });
  render(
    <GameClientContext.Provider value={client}>
      <QueryClientProvider client={new QueryClient()}>
        <RouterProvider router={router} />
      </QueryClientProvider>
    </GameClientContext.Provider>,
  );
}

beforeEach(() => {
  sent = [];
  failWhen = () => false;
  grantClub = true;
  useSessionStore.getState().resetSession();
});
afterEach(cleanup);

describe('Propostas', () => {
  it('compara de 3 a 5 propostas lado a lado com todos os campos e acoes', async () => {
    view = { ...BASE, offers: [offer(1, 'Jatoba Rubro'), offer(2, 'Vale Azul'), offer(3, 'Serra Verde')] };
    renderScreen();
    const card = await screen.findByTestId('offer-card-1');
    expect(screen.getAllByTestId(/^offer-card-/)).toHaveLength(3);
    const c = within(card);
    expect(c.getByRole('heading', { name: 'Jatoba Rubro' })).toBeInTheDocument();
    expect(c.getByText('4ª divisão')).toBeInTheDocument();
    expect(c.getByTestId('offer-goal')).toHaveTextContent('3º');
    // centavos do DTO formatados em reais
    expect(c.getByTestId('offer-salary').textContent).toMatch(/12\.000,00/);
    expect(c.getByTestId('offer-duration')).toHaveTextContent('2 anos');
    expect(c.getByTestId('offer-club-buyout').textContent).toMatch(/50\.000,00/);
    expect(c.getByTestId('offer-bonus').textContent).toMatch(/3\.000,00/);
    expect(c.getByTestId('offer-budget').textContent).toMatch(/80\.000,00/);
    expect(c.getByTestId('offer-exclusive')).toHaveTextContent('Sim');
    expect(within(screen.getByTestId('offer-card-2')).getByTestId('offer-exclusive')).toHaveTextContent('Não');
    for (const nome of ['Aceitar', 'Negociar', 'Recusar']) {
      expect(c.getByRole('button', { name: new RegExp(`^${nome}`) })).toBeEnabled();
    }
  });

  it('aceitar mostra os efeitos, envia o comando, roda o dia e vai ao Inicio', async () => {
    view = { ...BASE, offers: [offer(1, 'Jatoba Rubro'), offer(2, 'Vale Azul'), offer(3, 'Serra Verde')] };
    renderScreen();
    const user = userEvent.setup();
    await user.click(await screen.findByRole('button', { name: 'Aceitar proposta do Vale Azul' }));
    expect(sent).toEqual([]);
    expect(screen.getByRole('dialog')).toHaveTextContent(/Salário de .*por ano/);
    await user.click(screen.getByRole('button', { name: 'Aceitar e assumir' }));
    expect(await screen.findByTestId('inicio-page')).toBeInTheDocument();
    expect(sent).toEqual([
      { type: 'aceitarProposta', data: { itemId: 2 } },
      { type: 'avancarDia' },
    ]);
    expect(useSessionStore.getState().activeClub).toEqual({ id: '12', name: 'Vale Azul' });
  });

  it('negociar envia o pedido em centavos e roda o dia', async () => {
    view = { ...BASE, offers: [offer(1, 'Jatoba Rubro'), offer(2, 'Vale Azul'), offer(3, 'Serra Verde')] };
    renderScreen();
    const user = userEvent.setup();
    await user.click(await screen.findByRole('button', { name: 'Negociar proposta do Jatoba Rubro' }));
    const salary = screen.getByLabelText('Salário anual (R$)');
    await user.clear(salary);
    await user.type(salary, '15000.50');
    await user.selectOptions(screen.getByLabelText('Duração (anos)'), '3');
    await user.click(screen.getByRole('button', { name: 'Enviar pedido' }));
    await waitFor(() => expect(sent).toHaveLength(2));
    expect(sent[0]).toEqual({
      type: 'negociarProposta',
      data: { itemId: 1, salario: 1_500_050, duracaoAnos: 3, orcamento: 8_000_000 },
    });
    expect(sent[1]).toEqual({ type: 'avancarDia' });
  });

  it('recusar todas mostra aguardando a proxima leva e deixa avancar o tempo', async () => {
    view = { ...BASE, offers: [offer(1, 'Jatoba Rubro'), offer(2, 'Vale Azul'), offer(3, 'Serra Verde')] };
    renderScreen();
    const user = userEvent.setup();
    for (const club of ['Jatoba Rubro', 'Vale Azul', 'Serra Verde']) {
      await user.click(await screen.findByRole('button', { name: `Recusar proposta do ${club}` }));
      await waitFor(() =>
        expect(screen.queryByRole('button', { name: `Recusar proposta do ${club}` })).toBeNull(),
      );
    }
    expect(await screen.findByText('Aguardando a próxima leva')).toBeInTheDocument();
    expect(sent.map((c) => c.type)).toEqual(['recusarProposta', 'recusarProposta', 'recusarProposta']);
    await user.click(screen.getByRole('button', { name: 'Avançar o tempo' }));
    await waitFor(() => expect(sent.at(-1)).toEqual({ type: 'avancarDia' }));
  });

  it('modo livre filtra por divisao e UF e assume o clube escolhido', async () => {
    view = {
      ...BASE,
      mode: 'livre',
      freeClubs: [
        free(1, 'Alfa MG', 1, 'MG'),
        free(2, 'Beta SP', 1, 'SP'),
        free(3, 'Gama MG', 4, 'MG'),
        free(4, 'Delta Sem UF', 4, null),
      ],
      divisions: [1, 4],
      states: ['MG', 'SP'],
    };
    renderScreen();
    const user = userEvent.setup();
    expect(await screen.findByTestId('free-count')).toHaveTextContent('4 clubes');
    await user.selectOptions(screen.getByLabelText('UF'), 'MG');
    expect(screen.getByTestId('free-count')).toHaveTextContent('2 clubes');
    await user.selectOptions(screen.getByLabelText('Divisão'), '4');
    expect(screen.getByTestId('free-count')).toHaveTextContent('1 clube');
    expect(screen.getByTestId('free-club-3')).toBeInTheDocument();
    await user.selectOptions(screen.getByLabelText('UF'), 'SP');
    expect(screen.getByTestId('free-empty')).toBeInTheDocument();
    await user.selectOptions(screen.getByLabelText('UF'), 'MG');
    await user.click(screen.getByRole('button', { name: 'Assumir o Gama MG' }));
    expect(await screen.findByTestId('inicio-page')).toBeInTheDocument();
    expect(sent).toEqual([
      { type: 'escolherClube', data: { clubId: 3 } },
      { type: 'avancarDia' },
    ]);
    expect(useSessionStore.getState().activeClub).toEqual({ id: '3', name: 'Gama MG' });
  });

  it('carreira sem proposta no dia 0 ja mostra a espera e sem jogo oferece novo jogo', async () => {
    view = { ...BASE, awaitingNextBatch: true };
    renderScreen();
    expect(await screen.findByTestId('awaiting-next-batch')).toBeInTheDocument();
    cleanup();
    view = { ...BASE, mode: null };
    renderScreen();
    expect(await screen.findByTestId('propostas-no-game')).toBeInTheDocument();
  });

  const three = () => [offer(1, 'Jatoba Rubro'), offer(2, 'Vale Azul'), offer(3, 'Serra Verde')];

  it('aceitar que falha mantem o dialogo aberto com o erro e nao navega', async () => {
    view = { ...BASE, offers: three() };
    failWhen = (c) => c.type === 'aceitarProposta';
    renderScreen();
    const user = userEvent.setup();
    await user.click(await screen.findByRole('button', { name: 'Aceitar proposta do Vale Azul' }));
    await user.click(screen.getByRole('button', { name: 'Aceitar e assumir' }));
    expect(await screen.findByTestId('confirm-dialog-error')).toBeInTheDocument();
    expect(screen.getByRole('dialog')).toBeInTheDocument();
    expect(screen.queryByTestId('inicio-page')).toBeNull();
    expect(useSessionStore.getState().activeClub).toBeNull();
  });

  it('negociar que falha mantem o formulario com os termos digitados', async () => {
    view = { ...BASE, offers: three() };
    failWhen = (c) => c.type === 'negociarProposta';
    renderScreen();
    const user = userEvent.setup();
    await user.click(await screen.findByRole('button', { name: 'Negociar proposta do Jatoba Rubro' }));
    await user.type(screen.getByLabelText('Salário anual (R$)'), '15000.50');
    await user.click(screen.getByRole('button', { name: 'Enviar pedido' }));
    await waitFor(() => expect(sent).toHaveLength(1));
    await waitFor(() => expect(screen.getAllByRole('alert').length).toBeGreaterThan(0));
    expect(screen.getByTestId('negotiate-form')).toBeInTheDocument();
    expect(screen.getByLabelText('Salário anual (R$)')).toHaveValue(15000.5);
  });

  it('aceitar com o dia falhando avisa, reaplica a view e deixa avancar o tempo', async () => {
    view = { ...BASE, offers: three() };
    failWhen = (c) => c.type === 'avancarDia' && !grantClub;
    grantClub = false;
    renderScreen();
    const user = userEvent.setup();
    await user.click(await screen.findByRole('button', { name: 'Aceitar proposta do Vale Azul' }));
    // a decisao saiu da mesa: a view relida mostra a espera da resposta
    view = { ...BASE, offers: [], pendingResponse: true };
    await user.click(screen.getByRole('button', { name: 'Aceitar e assumir' }));
    expect(await screen.findByText(/decisão foi registrada, mas o dia não rodou/)).toBeInTheDocument();
    expect(await screen.findByTestId('pending-response')).toBeInTheDocument();
    expect(screen.queryByTestId('inicio-page')).toBeNull();
    grantClub = true;
    view = { ...view, hasClub: true };
    failWhen = () => false;
    await user.click(screen.getByRole('button', { name: 'Avançar o tempo' }));
    await waitFor(() => expect(sent.at(-1)).toEqual({ type: 'avancarDia' }));
  });

  it('assumir so navega depois de confirmar hasClub na view', async () => {
    view = { ...BASE, mode: 'livre', freeClubs: [free(3, 'Gama MG', 4, 'MG')], divisions: [4], states: ['MG'] };
    grantClub = false;
    renderScreen();
    const user = userEvent.setup();
    await user.click(await screen.findByRole('button', { name: 'Assumir o Gama MG' }));
    expect(await screen.findByText(/contrato ainda não apareceu/)).toBeInTheDocument();
    expect(screen.queryByTestId('inicio-page')).toBeNull();
    expect(useSessionStore.getState().activeClub).toBeNull();
  });

  it('modo livre com escolha registrada e carreira com resposta na fila mostram paineis proprios', async () => {
    view = { ...BASE, mode: 'livre' };
    renderScreen();
    expect(await screen.findByTestId('free-waiting')).toBeInTheDocument();
    cleanup();
    view = { ...BASE, pendingResponse: true };
    renderScreen();
    expect(await screen.findByTestId('pending-response')).toBeInTheDocument();
    expect(screen.queryByTestId('awaiting-next-batch')).toBeNull();
  });

  it('formulario de negociacao: anos incluem o da oferta, valores em 2 casas, orcamento obrigatorio', async () => {
    view = { ...BASE, offers: [offer(1, 'Jatoba Rubro', { durationYears: 5, salary: 1_234_500 })] };
    renderScreen();
    const user = userEvent.setup();
    await user.click(await screen.findByRole('button', { name: 'Negociar proposta do Jatoba Rubro' }));
    const duration = screen.getByLabelText('Duração (anos)') as HTMLSelectElement;
    expect([...duration.options].map((o) => o.value)).toEqual(['1', '2', '3', '4', '5']);
    expect(duration.value).toBe('5');
    expect(screen.getByLabelText('Salário anual (R$)')).toHaveValue(12345);
    expect((screen.getByLabelText('Salário anual (R$)') as HTMLInputElement).value).toBe('12345.00');
    const send = screen.getByRole('button', { name: 'Enviar pedido' });
    await user.clear(screen.getByLabelText('Orçamento (R$)'));
    expect(send).toBeDisabled();
    await user.type(screen.getByLabelText('Orçamento (R$)'), '10');
    expect(send).toBeEnabled();
    await user.type(screen.getByLabelText('Salário anual (R$)'), '1e30');
    expect(send).toBeDisabled();
  });
});
