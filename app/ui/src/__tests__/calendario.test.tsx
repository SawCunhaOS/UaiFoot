import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import axe from 'axe-core';
import { GameClientContext, type GameClient } from '@/client/GameClient';
import type {
  CalendarRequest,
  CalendarView,
  HomeClubDto,
  UpcomingCommitment,
} from '@/client/types';
import { CalendarioScreen } from '@/screens/calendario/CalendarioScreen';

const clube = (id: number, name: string): HomeClubDto => ({
  id,
  name,
  escudo: { type: 'gerado', data: { cores: { primaria: '#aa0000', secundaria: '#ffffff' }, padrao: 'lisa' } },
});

const item = (
  kind: UpcomingCommitment['kind'],
  date: string,
  extra: Partial<UpcomingCommitment> = {},
): UpcomingCommitment => ({
  kind,
  date,
  endDate: null,
  competition: null,
  matchup: null,
  goal: null,
  ...extra,
});

const JOGO = item('match', '2027-03-06', {
  competition: 'Liga Valdoria',
  matchup: {
    matchId: 1,
    home: clube(1, 'Jatoba Rubro'),
    away: clube(2, 'Vale Azul'),
    stadium: 'Arena do Jatoba',
    score: null,
    penaltis: null,
  },
});
const CONDICIONAL = item('conditionalMatch', '2027-03-10', { competition: 'Copa Valdoria' });
const FIFA = item('fifaDate', '2027-03-22', { endDate: '2027-03-30' });
const PRAZO = item('boardDeadline', '2027-03-06', {
  goal: { kind: 'ultimatum', minPoints: 1, gamesRemaining: 1 },
});
const EVENTOS = [JOGO, PRAZO, CONDICIONAL, FIFA];

/** O mes pedido, como o motor o devolve (hoje = 01/03/2027). */
function mes({ year, month, scope }: CalendarRequest): CalendarView {
  const y = year ?? 2027;
  const m = month ?? 3;
  const total = new Date(Date.UTC(y, m, 0)).getUTCDate();
  return {
    today: '2027-03-01',
    hasClub: true,
    year: y,
    month: m,
    scope,
    days: Array.from({ length: total }, (_, i) => {
      const date = `${y}-${String(m).padStart(2, '0')}-${String(i + 1).padStart(2, '0')}`;
      return {
        date,
        day: i + 1,
        weekday: new Date(Date.UTC(y, m - 1, i + 1)).getUTCDay(),
        events: EVENTOS.filter((e) => e.date === date),
      };
    }),
    upcoming: EVENTOS,
  };
}

function renderCalendario(answer: (r: CalendarRequest) => CalendarView = mes) {
  const calendar = vi.fn(async (r: CalendarRequest) => answer(r));
  const client = { jogo: { calendar } } as unknown as GameClient;
  const queryClient = new QueryClient();
  const view = render(
    <GameClientContext.Provider value={client}>
      <QueryClientProvider client={queryClient}>
        <main>
          <CalendarioScreen />
        </main>
      </QueryClientProvider>
    </GameClientContext.Provider>,
  );
  return { ...view, calendar, queryClient };
}

const dia = (iso: string) => screen.getByTestId(`day-${iso}`);
const tecla = (key: string) => fireEvent.keyDown(document.activeElement as Element, { key });
const focado = (iso: string) => waitFor(() => expect(dia(iso)).toHaveFocus());

afterEach(cleanup);

describe('Calendario', () => {
  it('mostra grade Dom-Sab, legenda com texto, proximos compromissos e zero violacoes axe', async () => {
    const { container } = renderCalendario();
    expect(await screen.findByRole('grid', { name: 'Março de 2027' })).toBeInTheDocument();
    expect(screen.getAllByRole('columnheader').map((th) => th.textContent)).toEqual([
      'Dom', 'Seg', 'Ter', 'Qua', 'Qui', 'Sex', 'Sáb',
    ]);
    // 01/03/2027 e segunda: uma celula vazia antes
    const semana = within(screen.getByRole('grid')).getAllByRole('row')[1] as HTMLTableRowElement;
    expect(semana.cells[0]).toBeEmptyDOMElement();
    expect(semana.cells[1]).toHaveTextContent('1');
    expect(dia('2027-03-06')).toHaveAccessibleName('Dia 6: Jogo de competição, Prazo de meta');
    expect(dia('2027-03-02')).toHaveAccessibleName('Dia 2: livre');
    for (const texto of ['Jogo de competição', 'Se classificar', 'Data FIFA', 'Prazo de meta']) {
      expect(screen.getByTestId('calendar-legend')).toHaveTextContent(texto);
    }
    const proximos = screen.getAllByTestId('upcoming-item');
    expect(proximos).toHaveLength(4);
    expect(proximos[0]).toHaveTextContent('Jatoba Rubro x Vale Azul');
    expect(proximos[1]).toHaveTextContent('somar 1 ponto em 1 jogo.');
    expect(proximos[2]).toHaveTextContent('Se classificar');
    expect(proximos[2]).not.toHaveTextContent(' x ');
    expect(proximos[3]).toHaveTextContent('Data FIFA até 30/03/2027');
    expect(document.body.textContent).not.toMatch(/amistoso/i);
    // contraste depende de layout real (axe no navegador)
    const result = await axe.run(container, { rules: { 'color-contrast': { enabled: false } } });
    expect(result.violations).toEqual([]);
  });

  it('detalha o dia clicado e sincroniza a lista com a grade', async () => {
    renderCalendario();
    fireEvent.click(await screen.findByTestId('day-2027-03-06'));
    const detalhe = screen.getByTestId('day-detail');
    expect(within(detalhe).getAllByTestId('day-event')).toHaveLength(2);
    expect(detalhe).toHaveTextContent('Arena do Jatoba');
    fireEvent.click(screen.getAllByTestId('upcoming-item')[2] as HTMLElement);
    await waitFor(() => expect(screen.getByTestId('day-detail')).toHaveTextContent('10/03/2027'));
    expect(screen.getByTestId('day-detail')).toHaveTextContent('Copa Valdoria');
  });

  it('troca o filtro', async () => {
    const { calendar } = renderCalendario();
    const todas = await screen.findByRole('button', { name: 'Todas as competições' });
    fireEvent.click(todas);
    await waitFor(() =>
      expect(calendar).toHaveBeenLastCalledWith({ year: null, month: null, scope: 'allCompetitions' }),
    );
    expect(todas).toHaveAttribute('aria-pressed', 'true');
  });

  it('navega por teclado entre dias e meses sem perder o foco', async () => {
    renderCalendario();
    const hoje = await screen.findByTestId('day-2027-03-01');
    expect(hoje).toHaveAttribute('tabindex', '0');
    hoje.focus();
    tecla('ArrowRight');
    await focado('2027-03-02');
    tecla('ArrowDown');
    await focado('2027-03-09');
    tecla('ArrowUp');
    tecla('ArrowUp');
    // 02/03 - 7 = 23/02
    await focado('2027-02-23');
    tecla('ArrowDown');
    await focado('2027-03-02');
    tecla('PageDown');
    await focado('2027-04-02');
    tecla('PageUp');
    await focado('2027-03-02');
    // Enter num botao dispara o clique nativo, que abre o dia
    fireEvent.click(document.activeElement as Element);
    expect(screen.getByTestId('day-detail')).toHaveTextContent('02/03/2027');
    expect(screen.getAllByRole('button').filter((b) => b.getAttribute('tabindex') === '0')).toHaveLength(1);
  });

  it('botoes de mes viram o ano', async () => {
    renderCalendario((r) => mes({ ...r, year: r.year ?? 2027, month: r.month ?? 1 }));
    fireEvent.click(await screen.findByRole('button', { name: 'Mês anterior' }));
    expect(await screen.findByRole('grid', { name: 'Dezembro de 2026' })).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Próximo mês' }));
    expect(await screen.findByRole('grid', { name: 'Janeiro de 2027' })).toBeInTheDocument();
  });

  it('desempregado ve grade vazia valida com explicacao', async () => {
    renderCalendario((r) => {
      const view = mes(r);
      return { ...view, hasClub: false, upcoming: [], days: view.days.map((d) => ({ ...d, events: [] })) };
    });
    expect(await screen.findByTestId('calendar-empty')).toHaveTextContent('sem clube');
    expect(screen.getByTestId('upcoming-empty')).toBeInTheDocument();
    expect(screen.getByTestId('calendar-legend')).toBeInTheDocument();
    expect(screen.getByRole('grid')).toBeInTheDocument();
  });

  it('erro volta ao mes atual do meu clube ao tentar de novo', async () => {
    let falha = true;
    const { calendar } = renderCalendario((r) => {
      if (r.month === 4 && falha) {
        falha = false;
        throw new Error('motor');
      }
      return mes(r);
    });
    fireEvent.click(await screen.findByRole('button', { name: 'Próximo mês' }));
    fireEvent.click(await screen.findByRole('button', { name: 'Tentar de novo' }));
    expect(await screen.findByRole('grid', { name: 'Março de 2027' })).toBeInTheDocument();
    expect(calendar).toHaveBeenLastCalledWith({ year: null, month: null, scope: 'myClub' });
  });

  it('tentar de novo refaz o pedido que ja era o padrao', async () => {
    let falha = true;
    renderCalendario((r) => {
      if (falha) {
        falha = false;
        throw new Error('motor');
      }
      return mes(r);
    });
    fireEvent.click(await screen.findByRole('button', { name: 'Tentar de novo' }));
    expect(await screen.findByRole('grid', { name: 'Março de 2027' })).toBeInTheDocument();
  });

  it('sem jogo carregado explica', async () => {
    renderCalendario((r) => ({ ...mes(r), today: null, days: [], upcoming: [] }));
    expect(await screen.findByTestId('calendario-no-game')).toHaveTextContent('Nenhum jogo carregado');
    expect(screen.queryByRole('grid')).toBeNull();
  });

  it('Hoje volta ao mes atual e um mes sem eventos avisa', async () => {
    renderCalendario();
    fireEvent.click(await screen.findByRole('button', { name: 'Próximo mês' }));
    expect(await screen.findByRole('grid', { name: 'Abril de 2027' })).toBeInTheDocument();
    expect(await screen.findByTestId('calendar-empty')).toHaveTextContent('Mês sem compromissos.');
    fireEvent.click(screen.getByRole('button', { name: 'Hoje' }));
    expect(await screen.findByRole('grid', { name: 'Março de 2027' })).toBeInTheDocument();
    expect(screen.queryByTestId('calendar-empty')).toBeNull();
    expect(screen.getByTestId('day-detail')).toHaveTextContent('01/03/2027');
  });

  it('troca de mes por teclado leva a selecao junto com o cursor', async () => {
    renderCalendario();
    const hoje = await screen.findByTestId('day-2027-03-01');
    hoje.focus();
    tecla('ArrowLeft');
    await focado('2027-02-28');
    expect(dia('2027-02-28').closest('td')).toHaveAttribute('aria-selected', 'true');
    expect(screen.getByTestId('day-detail')).toHaveTextContent('28/02/2027');
    tecla('PageDown');
    await focado('2027-03-28');
    expect(screen.getByTestId('day-detail')).toHaveTextContent('28/03/2027');
  });

  it('nao puxa o foco de volta se ele saiu da grade enquanto o mes carregava', async () => {
    renderCalendario();
    (await screen.findByTestId('day-2027-03-01')).focus();
    tecla('PageDown');
    const botao = screen.getByRole('button', { name: 'Hoje' });
    botao.focus();
    expect(await screen.findByRole('grid', { name: 'Abril de 2027' })).toBeInTheDocument();
    expect(botao).toHaveFocus();
  });

  it('com a grade antiga na tela ignora clique de dia e navegacao sem mes pedido', async () => {
    const { calendar } = renderCalendario();
    fireEvent.click(await screen.findByRole('button', { name: 'Próximo mês' }));
    // ainda e a grade de marco
    fireEvent.click(dia('2027-03-06'));
    expect(await screen.findByRole('grid', { name: 'Abril de 2027' })).toBeInTheDocument();
    expect(screen.getByTestId('day-detail')).toHaveTextContent('01/04/2027');
    expect(dia('2027-04-01')).toHaveAttribute('tabindex', '0');

    fireEvent.click(screen.getByRole('button', { name: 'Hoje' }));
    expect(await screen.findByRole('grid', { name: 'Março de 2027' })).toBeInTheDocument();
    calendar.mockImplementationOnce(() => new Promise<CalendarView>(() => {}));
    fireEvent.click(screen.getByRole('button', { name: 'Todas as competições' }));
    await waitFor(() => expect(screen.getByRole('grid')).toHaveAttribute('aria-busy', 'true'));
    fireEvent.click(screen.getByRole('button', { name: 'Próximo mês' }));
    expect(calendar).toHaveBeenLastCalledWith({ year: null, month: null, scope: 'allCompetitions' });
  });

  it('refaz a grade quando o jogo e invalidado', async () => {
    const { calendar, queryClient } = renderCalendario();
    await screen.findByRole('grid');
    await queryClient.invalidateQueries({ queryKey: ['jogo'] });
    expect(calendar).toHaveBeenCalledTimes(2);
  });

  it('mostra o placar e os penaltis do jogo disputado', async () => {
    renderCalendario((r) => {
      const view = mes(r);
      const matchup: UpcomingCommitment['matchup'] = JOGO.matchup && {
        ...JOGO.matchup,
        score: [1, 1],
        penaltis: [5, 4],
      };
      const jogo = { ...JOGO, date: '2027-03-01', matchup };
      return {
        ...view,
        days: view.days.map((d) => ({ ...d, events: d.date === jogo.date ? [jogo] : [] })),
      };
    });
    expect(await screen.findByTestId('day-detail')).toHaveTextContent('Jatoba Rubro 1 x 1 Vale Azul (pênaltis: 5 x 4)');
  });
});
