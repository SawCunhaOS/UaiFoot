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
import type { InboxActionDto, InboxItemDto, InboxViewDto, UserCommand } from '@/client/types';
import { InboxScreen } from '@/screens/inbox/InboxScreen';
import { useSessionStore } from '@/state/sessionStore';

const act = (actionId: number, labelKey: string, extra: Partial<InboxActionDto> = {}): InboxActionDto => ({
  actionId,
  labelKey,
  isDefault: false,
  direct: true,
  confirm: null,
  ...extra,
});

const item = (id: number, extra: Partial<InboxItemDto> = {}): InboxItemDto => ({
  itemId: id,
  kind: 'diretoria',
  createdOn: '2026-03-01',
  deadline: '2026-03-06',
  daysLeft: 5,
  urgent: false,
  status: 'pending',
  chosenActionId: null,
  offer: null,
  actions: [act(0, 'acknowledge', { isDefault: true })],
  ...extra,
});

const crest = { type: 'gerado', data: { cores: { primaria: '#aa0000', secundaria: '#ffffff' }, padrao: 'lisa' } } as const;

const trocaItem = (id: number): InboxItemDto =>
  item(id, {
    kind: 'proposta',
    urgent: true,
    offer: { club: { id: 9, name: 'Vale Azul', escudo: crest }, salary: 1_200_000, durationYears: 2, clubBuyout: 5_000_000 },
    actions: [
      act(0, 'accept', {
        confirm: { club: { id: 9, name: 'Vale Azul', escudo: crest }, salary: 1_200_000, buyout: 7_500_000 },
      }),
      act(1, 'negotiate', { direct: false }),
      act(2, 'decline', { isDefault: true }),
    ],
  });

const viewOf = (items: InboxItemDto[], blockingCount: number): InboxViewDto => ({
  hasSession: true,
  items,
  pendingCount: items.filter((i) => i.status === 'pending').length,
  urgentCount: items.filter((i) => i.status === 'pending' && i.urgent).length,
  blockingCount,
});

let view: InboxViewDto;
let sent: UserCommand[];
let failSend: boolean;
let gate: Promise<void> | null;

function renderScreen() {
  const client = {
    jogo: {
      view: async () => view,
      send: async (cmd: UserCommand) => {
        sent.push(cmd);
        await gate;
        if (failSend) {
          throw new Error('expirado');
        }
        if (cmd.type === 'responderInbox') {
          const { itemId, opcaoId } = cmd.data;
          view = viewOf(
            view.items.map((i) =>
              i.itemId === itemId ? { ...i, status: 'queued', chosenActionId: opcaoId } : i,
            ),
            0,
          );
        }
      },
    },
  } as unknown as GameClient;
  const root = createRootRoute();
  const router = createRouter({
    routeTree: root.addChildren([
      createRoute({ getParentRoute: () => root, path: '/', component: InboxScreen }),
      createRoute({ getParentRoute: () => root, path: '/propostas', component: () => null }),
    ]),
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
  failSend = false;
  gate = null;
  useSessionStore.getState().resetSession();
});
afterEach(cleanup);

describe('Caixa de entrada', () => {
  it('mostra contagem, banner de avanco pausado e filtra urgentes/todos', async () => {
    view = viewOf([item(1), trocaItem(2), { ...trocaItem(3), actions: [act(0, 'accept')] }], 2);
    renderScreen();
    expect(await screen.findByTestId('inbox-banner')).toHaveTextContent(
      'Avanço pausado: há 2 decisões urgentes',
    );
    expect(screen.getByTestId('inbox-count')).toHaveTextContent('3 decisões pendentes');
    await waitFor(() => expect(useSessionStore.getState().unreadInboxCount).toBe(3));
    // com urgentes o filtro abre em Urgentes
    expect(screen.getAllByTestId('inbox-card')).toHaveLength(2);
    expect(screen.getAllByTestId('inbox-urgent-mark')).toHaveLength(2);
    fireEvent.click(screen.getByRole('tab', { name: /Todas/ }));
    expect(screen.getAllByTestId('inbox-card')).toHaveLength(3);
    const first = within(screen.getAllByTestId('inbox-card')[0]!);
    expect(first.getByText('Diretoria')).toBeInTheDocument();
    expect(first.getByTestId('inbox-deadline')).toHaveTextContent('06/03/2026');
    expect(first.getByRole('button', { name: 'Ciente' })).toBeInTheDocument();
  });

  it('resposta direta envia o comando e mostra o resultado no card', async () => {
    view = viewOf([item(1, { urgent: true })], 1);
    renderScreen();
    fireEvent.click(await screen.findByRole('button', { name: 'Ciente' }));
    fireEvent.click(await screen.findByRole('tab', { name: /Todas/ }));
    await waitFor(() =>
      expect(screen.getByTestId('inbox-result')).toHaveTextContent('Resposta registrada: Ciente'),
    );
    expect(sent).toEqual([{ type: 'responderInbox', data: { itemId: 1, opcaoId: 0 } }]);
    expect(screen.queryByTestId('inbox-banner')).toBeNull();
    expect(screen.queryByRole('button', { name: 'Ciente' })).toBeNull();
  });

  it('acao irreversivel abre o dialogo com a multa; cancelar nao envia', async () => {
    view = viewOf([trocaItem(2)], 1);
    renderScreen();
    fireEvent.click(await screen.findByRole('button', { name: 'Aceitar' }));
    const dialog = await screen.findByTestId('confirm-dialog');
    expect(dialog).toHaveTextContent('Vale Azul');
    expect(screen.getByTestId('confirm-buyout').textContent).toMatch(/75\.000,00/);
    fireEvent.click(screen.getByTestId('confirm-dialog-cancel'));
    expect(screen.queryByTestId('confirm-dialog')).toBeNull();
    expect(sent).toEqual([]);
    fireEvent.click(screen.getByRole('button', { name: 'Aceitar' }));
    fireEvent.click(await screen.findByTestId('confirm-dialog-confirm'));
    await waitFor(() => expect(sent).toHaveLength(1));
    expect(sent[0]).toEqual({ type: 'responderInbox', data: { itemId: 2, opcaoId: 0 } });
    await waitFor(() => expect(screen.queryByTestId('confirm-dialog')).toBeNull());
  });

  it('item expirado mostra aviso de erro', async () => {
    failSend = true;
    view = viewOf([item(1)], 0);
    renderScreen();
    fireEvent.click(await screen.findByRole('button', { name: 'Ciente' }));
    expect(await screen.findByText(/Esse item pode ter vencido/)).toBeInTheDocument();
  });

  it('diferencia sem urgentes de caixa vazia', async () => {
    view = viewOf([item(1, { status: 'answered', chosenActionId: 0 })], 0);
    renderScreen();
    expect(await screen.findByTestId('inbox-card')).toBeInTheDocument();
    fireEvent.click(screen.getByRole('tab', { name: /Urgentes/ }));
    expect(await screen.findByText('Sem urgentes')).toBeInTheDocument();
    expect(screen.getByTestId('inbox-count')).toHaveTextContent('Nenhuma decisão pendente');
    cleanup();
    view = viewOf([], 0);
    renderScreen();
    expect(await screen.findByText('Caixa vazia')).toBeInTheDocument();
  });

  it('responder a ultima urgente mantem a aba Urgentes e mostra o estado vazio', async () => {
    view = viewOf([item(1, { urgent: true })], 1);
    renderScreen();
    fireEvent.click(await screen.findByRole('button', { name: 'Ciente' }));
    expect(await screen.findByText('Sem urgentes')).toBeInTheDocument();
    expect(screen.getByRole('tab', { name: /Urgentes/ })).toHaveAttribute('aria-selected', 'true');
    expect(screen.queryByTestId('inbox-card')).toBeNull();
  });

  it('acao nao direta: link so em proposta; demais mostram uma nota por item', async () => {
    const indireta = (kind: InboxItemDto['kind'], id: number) =>
      item(id, {
        kind,
        actions: [act(0, 'accept', { direct: false }), act(1, 'negotiate', { direct: false })],
      });
    view = viewOf([indireta('conviteSelecao', 1), indireta('convocacao', 2), trocaItem(3)], 0);
    renderScreen();
    fireEvent.click(await screen.findByRole('tab', { name: /Todas/ }));
    const [convite, convocacao, proposta] = screen.getAllByTestId('inbox-card');
    expect(within(convite!).queryByRole('link')).toBeNull();
    expect(within(convite!).getAllByText(/fora da caixa/)).toHaveLength(1);
    expect(within(convocacao!).getAllByText(/convocação é feita fora da caixa/)).toHaveLength(1);
    expect(within(proposta!).getByRole('link', { name: 'Negociar em Propostas' })).toBeInTheDocument();
  });

  it('confirmacao nao envia duas vezes com duplo clique', async () => {
    let release = () => {};
    gate = new Promise<void>((r) => {
      release = r;
    });
    view = viewOf([trocaItem(2)], 1);
    renderScreen();
    fireEvent.click(await screen.findByRole('button', { name: 'Aceitar' }));
    const confirm = await screen.findByTestId('confirm-dialog-confirm');
    fireEvent.click(confirm);
    fireEvent.click(confirm);
    await waitFor(() => expect(confirm).toBeDisabled());
    release();
    await waitFor(() => expect(screen.queryByTestId('confirm-dialog')).toBeNull());
    expect(sent).toHaveLength(1);
  });

  it('falha na confirmacao fecha o dialogo e mostra um unico erro', async () => {
    failSend = true;
    view = viewOf([trocaItem(2)], 1);
    renderScreen();
    fireEvent.click(await screen.findByRole('button', { name: 'Aceitar' }));
    fireEvent.click(await screen.findByTestId('confirm-dialog-confirm'));
    await waitFor(() => expect(screen.queryByTestId('confirm-dialog')).toBeNull());
    expect(await screen.findAllByText(/Esse item pode ter vencido/)).toHaveLength(1);
    // trocar o filtro limpa o aviso
    fireEvent.click(screen.getByRole('tab', { name: /Todas/ }));
    expect(screen.queryByText(/Esse item pode ter vencido/)).toBeNull();
  });

  it('bordas de texto: sem escolha, sem proposta, prazo hoje e plural de anos', async () => {
    view = viewOf(
      [
        item(1, { status: 'answered', chosenActionId: null }),
        item(2, { kind: 'proposta', daysLeft: 0 }),
        item(3, {
          kind: 'proposta',
          offer: {
            club: { id: 9, name: 'Vale Azul', escudo: crest },
            salary: 100_000,
            durationYears: 1,
            clubBuyout: 0,
          },
        }),
      ],
      0,
    );
    renderScreen();
    fireEvent.click(await screen.findByRole('tab', { name: /Todas/ }));
    const [a, b, c] = screen.getAllByTestId('inbox-card');
    expect(within(a!).getByTestId('inbox-result').textContent).not.toMatch(/: \./);
    expect(within(b!).getByRole('heading', { name: 'Proposta recebida' })).toBeInTheDocument();
    expect(within(b!).getByTestId('inbox-deadline')).toHaveTextContent('hoje ou vencido');
    expect(c!).toHaveTextContent('contrato de 1 ano,');
  });
});
