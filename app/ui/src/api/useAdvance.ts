import { useCallback, useEffect, useRef, useState } from 'react';
import { useQueryClient } from '@tanstack/react-query';
import { useNavigate } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';
import { useGameClient } from '@/client/GameClient';
import { useSessionStore } from '@/state/sessionStore';
import { useHomeView } from './useHomeView';
import { useInboxView } from './useInbox';

export type AdvanceMode = 'day' | 'nextMatch';

/** Protocolo de progresso do avanco, igual para `TauriClient` e `WorkerClient`. */
export type AdvanceEvent =
  | { type: 'DayAdvanced'; date: string; autosaveDue: boolean }
  | {
      type: 'Stopped';
      reason: 'Done' | 'Cancelled' | 'MatchDay' | 'Interrupt' | 'Blocked';
      route?: '/caixa-entrada' | '/fim-temporada' | '/demissao';
    };

export interface AdvanceToast {
  tone: 'info' | 'danger';
  message: string;
}

export interface AdvanceController {
  running: boolean;
  /** Mostrar o `ProgressModal` (so no avanco multi-dia). */
  showProgress: boolean;
  /** Ultima data fechada (`AAAA-MM-DD`) e quantos dias ja rodaram. */
  date: string | null;
  days: number;
  /** Motivo de o botao estar bloqueado (urgentes pendentes), ou `null`. */
  blockedReason: string | null;
  toast: AdvanceToast | null;
  start: (mode: AdvanceMode) => void;
  cancel: () => void;
  dismissToast: () => void;
}

const isoToBr = (iso: string): string => iso.split('-').reverse().join('/');

/**
 * Avancar o tempo. O motor roda um dia por chamada no host (thread do motor ou
 * Worker); este laco decide parar, o que da o ponto de cancelamento entre dias.
 */
export function useAdvance(): AdvanceController {
  const client = useGameClient();
  const queryClient = useQueryClient();
  const navigate = useNavigate();
  const { t } = useTranslation('nav');
  const setSession = useSessionStore((s) => s.setSession);
  const home = useHomeView();
  const inbox = useInboxView();

  const [running, setRunning] = useState(false);
  const [showProgress, setShowProgress] = useState(false);
  const [date, setDate] = useState<string | null>(null);
  const [days, setDays] = useState(0);
  const [toast, setToast] = useState<AdvanceToast | null>(null);
  const runningRef = useRef(false);
  const cancelRef = useRef(false);
  const autosavingRef = useRef(false);

  // espelha no shell a data e o badge da Caixa de entrada depois de cada dia
  const currentDate = home.data?.currentDate ?? null;
  const pendingCount = inbox.data?.pendingCount;
  const blockingCount = inbox.data?.blockingCount ?? 0;
  useEffect(() => {
    if (currentDate) {
      setSession({ currentDate: isoToBr(currentDate) });
    }
  }, [currentDate, setSession]);
  useEffect(() => {
    if (typeof pendingCount === 'number') {
      setSession({ unreadInboxCount: pendingCount });
    }
  }, [pendingCount, setSession]);

  const blockedReason = blockingCount > 0 ? t('advance.blocked', { count: blockingCount }) : null;

  const autosave = useCallback(async () => {
    if (autosavingRef.current || !client.jogo.autosave) {
      return;
    }
    autosavingRef.current = true;
    // sem await no laco: a gravacao nao pausa o avanco
    try {
      await client.jogo.autosave();
      setToast({ tone: 'info', message: t('advance.autosaved') });
    } catch {
      setToast({ tone: 'danger', message: t('advance.autosaveFailed') });
    } finally {
      autosavingRef.current = false;
    }
  }, [client, t]);

  const start = useCallback(
    (mode: AdvanceMode) => {
      if (runningRef.current || blockingCount > 0) {
        return;
      }
      const advanceStep = client.jogo.advanceStep?.bind(client.jogo);
      if (!advanceStep) {
        return;
      }
      runningRef.current = true;
      cancelRef.current = false;
      setRunning(true);
      setToast(null);
      void (async () => {
        try {
          let target: string | null = null;
          if (mode === 'nextMatch') {
            const view = await client.jogo.view('home');
            target = view.nextMatch?.date ?? null;
            setShowProgress(true);
            setDate(view.currentDate);
            setDays(0);
          }
          let dias = 0;
          for (;;) {
            if (cancelRef.current) {
              break;
            }
            const step = await advanceStep();
            if (step.stop !== 'blocked') {
              dias += 1;
            }
            setDate(step.date);
            setDays(dias);
            // todas as views do jogo (Inicio, Caixa, Ofertas, badge) a cada dia
            void queryClient.invalidateQueries({ queryKey: ['jogo'] });
            if (step.autosaveDue) {
              void autosave();
            }
            if (step.transition === 'dismissal') {
              setSession({ activeClub: null });
              await navigate({ to: '/demissao' });
              break;
            }
            if (step.transition === 'seasonEnd') {
              const yearMatch = /^(\d{4})-/.exec(step.date);
              if (yearMatch) {
                setSession({ season: Number(yearMatch[1]) });
              }
              await navigate({ to: '/fim-temporada' });
              break;
            }
            if (step.stop === 'interrupt') {
              await navigate({ to: '/caixa-entrada' });
              break;
            }
            if (step.stop === 'blocked' || mode === 'day') {
              break;
            }
            // para no dia do jogo (a data chega ao alvo); sem jogo marcado, um dia
            if (target === null || step.date >= target) {
              break;
            }
          }
        } catch (err) {
          setToast({
            tone: 'danger',
            message: err instanceof Error && err.message ? err.message : t('advance.failed'),
          });
        } finally {
          await queryClient.invalidateQueries({ queryKey: ['jogo'] });
          runningRef.current = false;
          setRunning(false);
          setShowProgress(false);
        }
      })();
    },
    [client, queryClient, navigate, autosave, blockingCount, setSession, t],
  );

  const cancel = useCallback(() => {
    cancelRef.current = true;
  }, []);
  const dismissToast = useCallback(() => setToast(null), []);

  return {
    running,
    showProgress,
    date,
    days,
    blockedReason,
    toast,
    start,
    cancel,
    dismissToast,
  };
}
