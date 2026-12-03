import { useCallback, useEffect, useRef, useState } from 'react';
import { useQueryClient } from '@tanstack/react-query';
import { useNavigate } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';
import { useGameClient } from '@/client/GameClient';
import type { AdvanceStepDto } from '@/client/types';
import { isoToBr } from '@/format/date';
import { useSessionStore, type AdvanceToast } from '@/state/sessionStore';
import { useHomeView } from './useHomeView';
import { useInboxView } from './useInbox';

export type AdvanceMode = 'day' | 'nextMatch';


export interface AdvanceController {
  running: boolean;
  /** Mostrar o `ProgressModal` (so no avanco multi-dia). */
  showProgress: boolean;
  /** Ultima data fechada (`DD/MM/AAAA`) e quantos dias ja rodaram. */
  date: string | null;
  days: number;
  /** Cancelamento pedido; o dia corrente ainda esta fechando. */
  cancelling: boolean;
  /** Motivo de o botao estar bloqueado (urgentes pendentes), ou `null`. */
  blockedReason: string | null;
  start: (mode: AdvanceMode) => void;
  cancel: () => void;
}

let toastSeq = 0;
// no store (e nao no hook): sobrevive as rotas fora do shell (fim de temporada, demissao)
const showToast = (tone: AdvanceToast['tone'], message: string) =>
  useSessionStore.getState().setSession({ advanceToast: { id: (toastSeq += 1), tone, message } });

/** Grava o autosave sem pausar quem chama. */
export function useAutosave(): () => Promise<void> {
  const client = useGameClient();
  const { t } = useTranslation('nav');
  const autosavingRef = useRef(false);
  const autosavePendingRef = useRef(false);

  return useCallback(async () => {
    const save = client.jogo.autosave?.bind(client.jogo);
    if (!save) {
      return;
    }
    // ja ha uma gravacao em voo: roda mais uma quando ela terminar
    if (autosavingRef.current) {
      autosavePendingRef.current = true;
      return;
    }
    autosavingRef.current = true;
    do {
      autosavePendingRef.current = false;
      try {
        await save();
        // sucesso nao encobre um erro (ou aviso) que o usuario ainda nao dispensou
        const current = useSessionStore.getState().advanceToast;
        if (!current || current.tone === 'info') {
          showToast('info', t('advance.autosaved'));
        }
      } catch (err) {
        console.error(err);
        showToast('danger', t('advance.autosaveFailed'));
      }
    } while (autosavePendingRef.current);
    autosavingRef.current = false;
  }, [client, t]);
}

/** Abre a rota de transicao de carreira do dia fechado; `false` sem nenhuma. */
export function useDayTransition(): (step: AdvanceStepDto) => Promise<boolean> {
  const navigate = useNavigate();
  const setSession = useSessionStore((s) => s.setSession);

  return useCallback(
    async (step: AdvanceStepDto) => {
      if (step.transition === 'dismissal') {
        setSession({ activeClub: null });
        await navigate({ to: '/demissao' });
        return true;
      }
      if (step.transition === 'seasonEnd') {
        const yearMatch = /^(\d{4})-/.exec(step.date);
        if (yearMatch) {
          setSession({ season: Number(yearMatch[1]) });
        }
        await navigate({ to: '/fim-temporada' });
        return true;
      }
      return false;
    },
    [navigate, setSession],
  );
}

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
  const [cancelling, setCancelling] = useState(false);
  const runningRef = useRef(false);
  const cancelRef = useRef(false);
  const unmountedRef = useRef(false);
  // sem await no laco: a gravacao nao pausa o avanco
  const autosave = useAutosave();
  const followTransition = useDayTransition();

  // saiu do shell no meio do avanco: para depois do dia corrente, sem navegar
  useEffect(() => {
    unmountedRef.current = false;
    return () => {
      unmountedRef.current = true;
    };
  }, []);

  // espelha no shell a data e o badge da Caixa de entrada depois de cada dia
  const currentDate = home.data?.currentDate ?? null;
  const pendingCount = inbox.data?.pendingCount;
  const blockingCount = inbox.data?.blockingCount ?? 0;
  useEffect(() => {
    if (currentDate) {
      setSession({ currentDate: isoToBr(currentDate) });
    }
  }, [currentDate, setSession]);
  const homeData = home.data;
  useEffect(() => {
    if (!homeData?.currentDate) {
      return;
    }
    const next = homeData.nextMatch;
    const feed = homeData.feed ?? [];
    setSession({
      season: Number(homeData.currentDate.slice(0, 4)),
      // sem clube na view nao limpa: quem decide o desemprego e o fluxo de demissao
      ...(homeData.club && {
        activeClub: { id: String(homeData.club.id), name: homeData.club.name, escudo: homeData.club.escudo },
      }),
      nextCommitment: next
        ? t(next.home ? 'topbar.nextHome' : 'topbar.nextAway', {
            club: next.opponent.name,
            date: isoToBr(next.date).slice(0, 5),
          })
        : null,
      latestNews: feed[0] ?? null,
    });
  }, [homeData, setSession, t]);
  useEffect(() => {
    if (typeof pendingCount === 'number') {
      setSession({ unreadInboxCount: pendingCount, blockingCount });
    }
  }, [pendingCount, blockingCount, setSession]);

  const blockedReason = blockingCount > 0 ? t('advance.blocked', { count: blockingCount }) : null;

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
      setCancelling(false);
      setSession({ advanceToast: null });
      void (async () => {
        try {
          let target: string | null = null;
          if (mode === 'nextMatch') {
            const view = await client.jogo.view('home');
            target = view.nextMatch?.date ?? null;
            setShowProgress(true);
            setDate(view.currentDate ? isoToBr(view.currentDate) : null);
            setDays(0);
          }
          let dias = 0;
          for (;;) {
            if (cancelRef.current || unmountedRef.current) {
              break;
            }
            const step = await advanceStep();
            if (step.stop !== 'blocked' && step.stop !== 'preMatch') {
              dias += 1;
            }
            setDate(isoToBr(step.date));
            setDays(dias);
            // todas as views do jogo (Inicio, Caixa, Ofertas, badge) a cada dia
            void queryClient.invalidateQueries({ queryKey: ['jogo'] });
            if (step.autosaveDue) {
              void autosave();
            }
            if (unmountedRef.current) {
              break;
            }
            if (await followTransition(step)) {
              break;
            }
            if (step.stop === 'blocked') {
              showToast('warning', t('advance.blockedStep'));
            }
            if (step.stop === 'preMatch') {
              await navigate({ to: '/partida/$matchId', params: { matchId: String(step.matchId) } });
              break;
            }
            if (step.stop === 'interrupt' || step.stop === 'blocked') {
              await navigate({ to: '/caixa-entrada' });
              break;
            }
            if (mode === 'day') {
              break;
            }
            // para no dia do jogo (a data chega ao alvo); sem jogo marcado, um dia
            if (target === null || step.date >= target) {
              break;
            }
            // um jogo marcado durante o avanco pode vir antes do alvo
            const next: string | undefined = (await client.jogo.view('home')).nextMatch?.date;
            if (next && next < target) {
              target = next;
              if (step.date >= target) {
                break;
              }
            }
          }
        } catch (err) {
          console.error(err);
          showToast('danger', t('advance.failed'));
        } finally {
          await queryClient.invalidateQueries({ queryKey: ['jogo'] });
          runningRef.current = false;
          setRunning(false);
          setShowProgress(false);
          setCancelling(false);
        }
      })();
    },
    [client, queryClient, navigate, autosave, followTransition, blockingCount, setSession, t],
  );

  const cancel = useCallback(() => {
    cancelRef.current = true;
    setCancelling(true);
  }, []);

  return {
    running,
    showProgress,
    date,
    days,
    cancelling,
    blockedReason,
    start,
    cancel,
  };
}
