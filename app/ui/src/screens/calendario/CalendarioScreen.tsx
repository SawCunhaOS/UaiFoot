import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import { useCalendarView } from '@/api/useGameQuery';
import type { CalendarScope, CommitmentKind } from '@/client/types';
import { ToastBanner } from '@/components/ToastBanner';
import { CalendarGrid } from './CalendarGrid';
import { EventItem, KIND_BADGE, isoToBr, useEventText } from './EventItem';

const SCOPES: readonly CalendarScope[] = ['myClub', 'allCompetitions'];
const KINDS: readonly CommitmentKind[] = ['match', 'conditionalMatch', 'fifaDate', 'boardDeadline'];

interface Month {
  year: number;
  month: number;
}

export function CalendarioScreen() {
  const { t } = useTranslation('calendar');
  const eventText = useEventText();
  const [scope, setScope] = useState<CalendarScope>('myClub');
  /** `null` = o mes da data atual do jogo, que o motor resolve. */
  const [month, setMonth] = useState<Month | null>(null);
  const [selected, setSelected] = useState<string | null>(null);
  /** Dia com o Tab. */
  const [cursor, setCursor] = useState<number | null>(null);
  const { data, isPending, isPlaceholderData, error, refetch } = useCalendarView({
    year: month?.year ?? null,
    month: month?.month ?? null,
    scope,
  });

  const reset = () => {
    setMonth(null);
    setSelected(null);
    setCursor(null);
  };

  if (error) {
    // volta ao mes atual do meu clube: repetir o mesmo pedido pode errar sempre
    const retry = () => {
      reset();
      setScope('myClub');
      void refetch();
    };
    return (
      <div data-testid="calendario-error">
        <ToastBanner
          tone="danger"
          title={t('error.title')}
          message={t('error.body')}
          action={{ label: t('error.retry'), onClick: retry }}
        />
      </div>
    );
  }
  if (isPending) {
    return <p className="uaifoot-muted">{t('loading')}</p>;
  }
  const today = data.today;
  if (!today) {
    return (
      <section className="uaifoot-card" data-testid="calendario-no-game">
        <h1>{t('title')}</h1>
        <p className="uaifoot-muted">{t('noGame')}</p>
      </section>
    );
  }

  const first = data.days[0]?.date ?? today;
  const todayIndex = data.days.findIndex((d) => d.date === today);
  const selectedDay =
    data.days.find((d) => d.date === selected) ?? data.days[Math.max(todayIndex, 0)];
  const cursorDay = Math.min(cursor ?? selectedDay?.day ?? 1, data.days.length);
  const title = t('monthTitle', { month: t(`months.${data.month}`), year: data.year });
  const emptyMonth = data.days.every((d) => d.events.length === 0);
  const unemployed = scope === 'myClub' && !data.hasClub;

  /** `day` (so por teclado) leva a selecao junto; `<= 0` conta a partir do fim do mes. */
  const shift = (delta: -1 | 1, day: number | null) => {
    // sem mes pedido, a grade antiga na tela nao diz de onde partir
    if (!month && isPlaceholderData) {
      return;
    }
    // parte do mes pedido: cliques rapidos nao esperam a resposta anterior
    const from = month ?? data;
    const total = from.year * 12 + (from.month - 1) + delta;
    const next = { year: Math.floor(total / 12), month: (total % 12) + 1 };
    setMonth(next);
    if (day === null) {
      setSelected(null);
      setCursor(null);
      return;
    }
    const length = new Date(Date.UTC(next.year, next.month, 0)).getUTCDate();
    const target = Math.min(day <= 0 ? length + day : day, length);
    const pad = (n: number, size = 2) => String(n).padStart(size, '0');
    setSelected(`${pad(next.year, 4)}-${pad(next.month)}-${pad(target)}`);
    setCursor(target);
  };

  const goTo = (date: string) => {
    const [year = data.year, m = data.month, day = 1] = date.split('-').map(Number);
    setMonth({ year, month: m });
    setSelected(date);
    setCursor(day);
  };

  return (
    <div data-testid="calendario-screen" style={{ display: 'grid', gap: 'var(--space-md)' }}>
      <h1>{t('title')}</h1>
      <div className="uaifoot-row-wrap" role="group" aria-label={t('filter.label')}>
        {SCOPES.map((s) => (
          <button
            key={s}
            type="button"
            className={`uaifoot-btn${scope === s ? ' uaifoot-btn-active' : ''}`}
            aria-pressed={scope === s}
            onClick={() => setScope(s)}
          >
            {t(`filter.${s}`)}
          </button>
        ))}
      </div>
      <div className="uaifoot-calendar-layout">
        <section className="uaifoot-card" aria-labelledby="calendario-month">
          <div className="uaifoot-row-wrap">
            <button type="button" className="uaifoot-btn" onClick={() => shift(-1, null)}>
              {t('nav.previous')}
            </button>
            <h2 id="calendario-month" aria-live="polite" data-testid="month-title">
              {title}
            </h2>
            <button type="button" className="uaifoot-btn" onClick={() => shift(1, null)}>
              {t('nav.next')}
            </button>
            <button
              type="button"
              className="uaifoot-btn"
              onClick={reset}
            >
              {t('nav.today')}
            </button>
          </div>
          <p className="uaifoot-sr-only">{t('gridHint')}</p>
          {(unemployed || emptyMonth) && (
            <p data-testid="calendar-empty">{t(unemployed ? 'empty.unemployed' : 'empty.month')}</p>
          )}
          <CalendarGrid
            days={data.days}
            today={today}
            selected={selectedDay?.date ?? first}
            cursor={cursorDay}
            stale={isPlaceholderData}
            label={title}
            onCursor={setCursor}
            onSelect={(d) => {
              // dia da grade antiga: o mes pedido ja e outro
              if (isPlaceholderData) {
                return;
              }
              setSelected(d.date);
              setCursor(d.day);
            }}
            onMonth={shift}
          />
          <h3 className="uaifoot-sr-only">{t('legend.title')}</h3>
          <ul className="uaifoot-calendar-legend" data-testid="calendar-legend">
            {KINDS.map((kind) => (
              <li key={kind} className="uaifoot-row-wrap">
                <span className={KIND_BADGE[kind]}>{t(`kinds.${kind}.short`)}</span>
                <span title={t(`legend.${kind}`)}>
                  {t(`kinds.${kind}.label`)}
                  <span className="uaifoot-sr-only">: {t(`legend.${kind}`)}</span>
                </span>
              </li>
            ))}
          </ul>
        </section>
        <div style={{ display: 'grid', gap: 'var(--space-md)', alignContent: 'start', minWidth: 0 }}>
          <section className="uaifoot-card" aria-live="polite" data-testid="day-detail">
            <h2>{t('detail.title', { date: isoToBr(selectedDay?.date ?? first) })}</h2>
            {selectedDay && selectedDay.events.length > 0 ? (
              <ul className="uaifoot-calendar-list uaifoot-calendar-scroll" tabIndex={0}>
                {selectedDay.events.map((event, i) => (
                  <EventItem key={i} event={event} />
                ))}
              </ul>
            ) : (
              <p className="uaifoot-muted">{t('detail.empty')}</p>
            )}
          </section>
          <section className="uaifoot-card" aria-labelledby="calendario-upcoming">
            <h2 id="calendario-upcoming">{t('upcoming.title')}</h2>
            {data.upcoming.length === 0 ? (
              <p className="uaifoot-muted" data-testid="upcoming-empty">
                {t('upcoming.empty')}
              </p>
            ) : (
              <ul className="uaifoot-calendar-list uaifoot-calendar-scroll" tabIndex={0}>
                {data.upcoming.map((event, i) => (
                  <li key={i}>
                    <button
                      type="button"
                      className="uaifoot-btn uaifoot-calendar-upcoming"
                      data-testid="upcoming-item"
                      onClick={() => goTo(event.date)}
                    >
                      <span className="uaifoot-mono">{isoToBr(event.date)}</span>
                      <span className={KIND_BADGE[event.kind]}>{t(`kinds.${event.kind}.label`)}</span>
                      <span>
                        {eventText(event)}
                        {event.competition && ` · ${event.competition}`}
                      </span>
                    </button>
                  </li>
                ))}
              </ul>
            )}
          </section>
        </div>
      </div>
    </div>
  );
}
