import { useCallback } from 'react';
import { useRouter, useRouterState } from '@tanstack/react-router';
import { useQuery } from '@tanstack/react-query';
import { useGameClient } from '@/client/GameClient';
import { useUiStore } from '@/store/uiStore';

const MAX_PLAYER_ID = 0xffff_ffff; // `u32` no motor

export interface PlayerDrawerState {
  playerId: number | null;
  open: (playerId: number, triggerEl?: HTMLElement | null) => void;
  close: () => void;
}

/** A gaveta e o parametro `?player=<id>` da rota atual; `invalid` = parametro que nao e um id. */
export function usePlayerDrawerState(): PlayerDrawerState & { invalid: boolean } {
  const router = useRouter();
  const raw = useRouterState({ select: (s) => (s.location.search as { player?: unknown }).player });
  const playerId =
    typeof raw === 'number' && Number.isInteger(raw) && raw >= 0 && raw <= MAX_PLAYER_ID
      ? raw
      : null;

  // `replace`: abrir e fechar a ficha nao empilha historico nem sai da tela
  const setParam = useCallback(
    (player: number | undefined) => {
      void router.navigate({
        to: '.',
        search: (prev: Record<string, unknown>) => ({ ...prev, player }),
        replace: true,
        resetScroll: false,
      });
    },
    [router],
  );
  const open = useCallback(
    (id: number, triggerEl?: HTMLElement | null) => {
      useUiStore.setState({ playerTrigger: triggerEl ?? null, playerFailed: false });
      setParam(id);
    },
    [setParam],
  );
  const close = useCallback(() => setParam(undefined), [setParam]);

  return { playerId, invalid: raw !== undefined && playerId === null, open, close };
}

export function usePlayerDrawerView(playerId: number | null) {
  const client = useGameClient();
  return useQuery({
    queryKey: ['jogo', 'view', 'player', playerId],
    queryFn: () => client.jogo.player(playerId as number),
    enabled: playerId !== null,
    retry: false,
    // cada abertura le o motor de novo, inclusive depois de uma recusa
    gcTime: 0,
  });
}
