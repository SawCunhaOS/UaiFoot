import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import {
  RouterProvider,
  createMemoryHistory,
  createRootRoute,
  createRouter,
} from '@tanstack/react-router';
import { GameClientContext, type GameClient } from '@/client/GameClient';
import type { SquadPlayerDto, SquadView, UserCommand } from '@/client/types';
import { ElencoScreen } from '@/screens/elenco/ElencoScreen';

const player = (id: number, name: string, extra: Partial<SquadPlayerDto> = {}): SquadPlayerDto => ({
  id,
  shirtNumber: null,
  pos: 'ZAG',
  sector: 'defesa',
  name,
  isCaptain: false,
  traits: [],
  age: 25,
  overall: 60,
  avgRatingTenths: null,
  condition: 90,
  tired: false,
  morale: 55,
  statusTag: { type: 'apto' },
  potentialBand: null,
  ...extra,
});

const initialView = (): SquadView => ({
  clubId: 0,
  clubName: 'Jatobá',
  professionals: [
    player(1, 'Alfa', {
      pos: 'GOL',
      sector: 'goleiro',
      shirtNumber: 12,
      overall: 50,
      age: 30,
      condition: 40,
      tired: true,
      statusTag: { type: 'lesionado', data: { dias: 4 } },
    }),
    player(2, 'Bravo', {
      shirtNumber: 3,
      overall: 80,
      age: 19,
      isCaptain: true,
      traits: ['Lider', 'Muralha'],
      avgRatingTenths: 78,
    }),
    player(3, 'Charlie', {
      pos: 'CA',
      sector: 'ataque',
      overall: 70,
      age: 18,
      condition: 99,
      statusTag: { type: 'suspenso', data: { jogos: 1 } },
    }),
  ],
  youth: [player(4, 'Delta', { potentialBand: 'muitoAlto', age: 17 })],
});

let view: SquadView;
let sent: UserCommand[];
let reject: boolean;
let failLoad: boolean;
let gate: Promise<void> | null;

function renderScreen() {
  const client = {
    jogo: {
      view: async () => {
        if (failLoad) {
          throw new Error('motor fora');
        }
        return structuredClone(view);
      },
      send: async (cmd: UserCommand) => {
        sent.push(cmd);
        await gate;
        if (reject) {
          throw new Error('numero de camisa fora de 1..=99');
        }
        if (cmd.type === 'definirNumero') {
          const p = view.professionals.find((x) => x.id === cmd.data.playerId);
          if (p) p.shirtNumber = cmd.data.numero;
        }
      },
    },
  } as unknown as GameClient;
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <GameClientContext.Provider value={client}>
      <QueryClientProvider client={queryClient}>
        <RouterProvider
          router={createRouter({
            routeTree: createRootRoute({ component: ElencoScreen }),
            history: createMemoryHistory(),
          })}
        />
      </QueryClientProvider>
    </GameClientContext.Provider>,
  );
}

const names = () =>
  within(screen.getByRole('table'))
    .getAllByRole('row')
    .slice(1)
    .map((row) => row.querySelector('.uaifoot-player-link')?.textContent);

const editShirt = (name: RegExp, value: string) => {
  fireEvent.click(screen.getByRole('button', { name }));
  const input = screen.getByRole('spinbutton');
  fireEvent.change(input, { target: { value } });
  fireEvent.submit(input.closest('form') as HTMLFormElement);
};

describe('ElencoScreen', () => {
  beforeEach(() => {
    view = initialView();
    sent = [];
    reject = false;
    failLoad = false;
    gate = null;
  });
  afterEach(cleanup);

  it('mostra as colunas do 0.1, sem contrato nem mercado', async () => {
    renderScreen();
    await screen.findByRole('table');
    expect(screen.getAllByRole('columnheader').map((th) => th.textContent)).toEqual([
      'Nº',
      'Pos',
      'Jogador',
      'Caract.',
      'Idade',
      'Força',
      'Média ★',
      'Condição',
      'Moral',
      'Situação',
      'Ações',
    ]);
    expect(document.body.textContent).not.toMatch(/contrato|salário|satisfação|mercado|vender/i);
    expect(screen.getByText('Líder, Muralha')).toBeTruthy();
    expect(screen.getByText('Capitão')).toBeTruthy();
    expect(screen.getByText('★ 7,8')).toBeTruthy();
    expect(screen.getByText('Lesionado 4 dias', { exact: false })).toBeTruthy();
    expect(screen.getByText('Suspenso (1 jogo)', { exact: false })).toBeTruthy();
    expect(screen.getByText('40 · Cansado')).toBeTruthy();
  });

  it('filtra por setor e ordena por numero, forca, idade e condicao', async () => {
    renderScreen();
    await screen.findByRole('table');
    expect(names()).toEqual(['Bravo', 'Alfa', 'Charlie']);
    for (const [header, order] of [
      ['Força', ['Bravo', 'Charlie', 'Alfa']],
      ['Idade', ['Charlie', 'Bravo', 'Alfa']],
      ['Condição', ['Charlie', 'Bravo', 'Alfa']],
    ] as const) {
      fireEvent.click(screen.getByRole('button', { name: header }));
      expect(names()).toEqual(order);
    }
    fireEvent.click(screen.getByRole('tab', { name: 'GOL' }));
    expect(names()).toEqual(['Alfa']);
    fireEvent.click(screen.getByRole('tab', { name: 'MEI' }));
    expect(screen.queryByRole('table')).toBeNull();
    fireEvent.click(screen.getByRole('tab', { name: 'Todos' }));
    expect(names()).toHaveLength(3);
  });

  it('mostra a faixa de potencial so nos juniores', async () => {
    renderScreen();
    fireEvent.click(await screen.findByRole('tab', { name: /Juniores/ }));
    expect(screen.getByRole('columnheader', { name: 'Potencial' })).toBeTruthy();
    expect(screen.getByText('Muito alto')).toBeTruthy();
  });

  it('envia a troca de camisa e rele a view', async () => {
    renderScreen();
    await screen.findByRole('table');
    editShirt(/camisa de Charlie/, '10');
    await screen.findByRole('button', { name: /camisa de Charlie \(atual: 10\)/ });
    expect(sent).toEqual([{ type: 'definirNumero', data: { playerId: 3, numero: 10 } }]);
  });

  it('Enter mantem o foco no botao enquanto a troca esta em voo e depois', async () => {
    let release = () => {};
    gate = new Promise<void>((resolve) => {
      release = resolve;
    });
    renderScreen();
    await screen.findByRole('table');
    editShirt(/camisa de Charlie/, '10');
    const button = screen.getByRole('button', { name: /camisa de Charlie/ });
    await waitFor(() => expect(button.getAttribute('aria-disabled')).toBe('true'));
    // um botao `disabled` perde o foco no navegador (o jsdom nao reproduz)
    expect(button.hasAttribute('disabled')).toBe(false);
    expect(document.activeElement).toBe(button);
    fireEvent.click(button);
    expect(screen.queryByRole('spinbutton')).toBeNull();
    release();
    await waitFor(() => expect(button.getAttribute('aria-disabled')).toBeNull());
    expect(button.getAttribute('aria-label')).toMatch(/atual: 10/);
    expect(document.activeElement).toBe(button);
  });

  it('sem clube mostra o aviso no lugar da tabela', async () => {
    view = { clubId: null, clubName: null, professionals: [], youth: [] };
    renderScreen();
    expect(await screen.findByText('Sem clube')).toBeTruthy();
    expect(screen.queryByRole('table')).toBeNull();
  });

  it('na falha de leitura mostra o erro e tenta de novo', async () => {
    failLoad = true;
    renderScreen();
    expect(await screen.findByTestId('squad-error')).toBeTruthy();
    failLoad = false;
    fireEvent.click(screen.getByRole('button', { name: 'Tentar de novo' }));
    expect(await screen.findByRole('table')).toBeTruthy();
  });

  it('Esc desiste da edicao sem enviar', async () => {
    renderScreen();
    await screen.findByRole('table');
    const button = screen.getByRole('button', { name: /camisa de Bravo/ });
    fireEvent.click(button);
    fireEvent.keyDown(screen.getByRole('spinbutton'), { key: 'Escape' });
    expect(screen.queryByRole('spinbutton')).toBeNull();
    expect(document.activeElement?.getAttribute('aria-label')).toMatch(/camisa de Bravo/);
    expect(sent).toEqual([]);
  });

  it('na recusa mostra o aviso e mantem o numero anterior', async () => {
    reject = true;
    renderScreen();
    await screen.findByRole('table');
    editShirt(/camisa de Bravo/, '100');
    await waitFor(() => expect(screen.getByRole('alert').textContent).toMatch(/Camisa não trocada/));
    expect(screen.getByRole('button', { name: /camisa de Bravo \(atual: 3\)/ })).toBeTruthy();
  });

  it('abre a gaveta pelo nome e Esc devolve o foco', async () => {
    renderScreen();
    await screen.findByRole('table');
    const trigger = screen.getByRole('button', { name: 'Bravo' });
    trigger.focus();
    fireEvent.click(trigger);
    expect(screen.getByRole('dialog', { name: 'Bravo' })).toBeTruthy();
    fireEvent.keyDown(document, { key: 'Escape' });
    expect(screen.queryByRole('dialog')).toBeNull();
    expect(document.activeElement).toBe(trigger);
  });
});
