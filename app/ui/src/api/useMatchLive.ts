import { useCallback, useEffect, useRef, useState } from 'react';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import { useGameClient } from '@/client/GameClient';
import {
  normalizeGlobalSettings,
  type AdvanceStepDto,
  type LiveCommandDto,
  type LiveSpeedOption,
  type MatchStepUntilDto,
} from '@/client/types';
import { useAutosave, useDayTransition } from './useAdvance';

export const MATCH_LIVE_VIEW_KEY = ['jogo', 'view', 'matchLive'] as const;

/** A rodada aberta ou recem-encerrada; `null` sem nenhuma. */
export function useMatchLiveView() {
  const client = useGameClient();
  return useQuery({
    queryKey: MATCH_LIVE_VIEW_KEY,
    queryFn: () => client.jogo.view('matchLive'),
    retry: false,
  });
}

export interface MatchClockState {
  running: boolean;
  speed: LiveSpeedOption;
  filter: 'all' | 'important';
}

export type MatchNotice = { type: 'halfTime' } | { type: 'failed' };

/**
 * O relogio do host: o proximo `match_step` so e agendado depois que o anterior
 * voltou (e a view foi relida), entao nada se acumula na fila do motor.
 * `suspended` segura o relogio sem mudar o estado dele.
 */
export function useMatchClock(finished: boolean, suspended: boolean) {
  const client = useGameClient();
  const queryClient = useQueryClient();
  const autosave = useAutosave();
  const followTransition = useDayTransition();
  const [clock, setClock] = useState<MatchClockState>({ running: false, speed: 1, filter: 'all' });
  const [pending, setPending] = useState(0);
  const [notice, setNotice] = useState<MatchNotice | null>(null);
  const [closed, setClosed] = useState<AdvanceStepDto | null>(null);
  const chain = useRef(Promise.resolve());
  const closedRef = useRef(false);
  const chosenSpeed = useRef(false);
  const mounted = useRef(true);

  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
    };
  }, []);

  // a velocidade das Configuracoes, enquanto o usuario nao escolher outra
  useEffect(() => {
    void client.settings
      ?.get()
      .then((raw) => {
        if (mounted.current && !chosenSpeed.current) {
          setClock((c) => ({ ...c, speed: normalizeGlobalSettings(raw).liveSpeed }));
        }
      })
      .catch(() => undefined);
  }, [client]);

  const run = useCallback(
    async (until: MatchStepUntilDto) => {
      const matchStep = client.jogo.matchStep?.bind(client.jogo);
      // fora da tela nada novo roda, nem o que ja estava na fila
      if (!matchStep || closedRef.current || !mounted.current) return;
      const stop = (next: MatchNotice | null) => {
        setClock((c) => ({ ...c, running: false }));
        setNotice(next);
      };
      try {
        const out = await matchStep(until);
        if (out.type === 'dayClosed') {
          closedRef.current = true;
          stop(null);
          setClosed(out.data);
          if (out.data.autosaveDue) void autosave();
          await queryClient.invalidateQueries({ queryKey: ['jogo'] });
          // o dia fechou: a demissao ou o fim de temporada valem mesmo fora da tela
          await followTransition(out.data);
          return;
        }
        if (out.type === 'halfTime') stop({ type: 'halfTime' });
        // a lesao vem pendente na view, que abre a decisao obrigatoria
        if (out.type === 'injury') stop(null);
        await queryClient.invalidateQueries({ queryKey: MATCH_LIVE_VIEW_KEY });
      } catch (err) {
        console.error(err);
        stop({ type: 'failed' });
        await queryClient.invalidateQueries({ queryKey: ['jogo'] });
      }
    },
    [client, queryClient, autosave, followTransition],
  );

  const step = useCallback(
    (until: MatchStepUntilDto) => {
      setPending((n) => n + 1);
      chain.current = chain.current.then(() => run(until)).finally(() => setPending((n) => n - 1));
    },
    [run],
  );

  /**
   * Uma intervencao, na mesma fila dos passos. `thenStep` roda o minuto em
   * seguida: a resposta a uma lesao so vale quando ele roda.
   */
  const send = useCallback(
    (command: LiveCommandDto, thenStep = false) => {
      setPending((n) => n + 1);
      const task = chain.current.then(async () => {
        const reread = () => queryClient.invalidateQueries({ queryKey: MATCH_LIVE_VIEW_KEY });
        try {
          await client.jogo.send({ type: 'aoVivo', data: { command } });
        } catch (error) {
          await reread();
          throw error;
        }
        // o passo ja rele a view
        await (thenStep ? run({ type: 'minutes', data: 1 }) : reread());
      });
      chain.current = task.catch(() => undefined).finally(() => setPending((n) => n - 1));
      return task;
    },
    [client, queryClient, run],
  );

  const ticking = clock.running && !suspended && !finished && pending === 0;
  useEffect(() => {
    if (!ticking) return;
    const timer = setTimeout(() => step({ type: 'minutes', data: 1 }), 1000 / clock.speed);
    return () => clearTimeout(timer);
  }, [ticking, clock.speed, step]);

  return {
    clock,
    notice,
    closed,
    send,
    skipping: pending > 0 && !clock.running,
    toggle: () => {
      setNotice(null);
      setClock((c) => ({ ...c, running: !c.running }));
    },
    resume: () => {
      setNotice(null);
      setClock((c) => ({ ...c, running: true }));
    },
    setSpeed: (speed: LiveSpeedOption) => {
      chosenSpeed.current = true;
      setClock((c) => ({ ...c, speed }));
    },
    setFilter: (filter: MatchClockState['filter']) => setClock((c) => ({ ...c, filter })),
    skip: () => {
      setNotice(null);
      setClock((c) => ({ ...c, running: false }));
      step({ type: 'end' });
    },
  };
}
