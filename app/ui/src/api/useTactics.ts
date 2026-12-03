import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useGameClient } from '@/client/GameClient';
import type { UserCommand } from '@/client/types';
import { PRE_MATCH_VIEW_KEY } from './usePreMatch';
import { SQUAD_VIEW_KEY } from './useSquad';

export const TACTICS_VIEW_KEY = ['jogo', 'view', 'tactics'] as const;

export function useTacticsView() {
  const client = useGameClient();
  return useQuery({
    queryKey: TACTICS_VIEW_KEY,
    queryFn: () => client.jogo.view('tactics'),
    retry: false,
  });
}

/** Envia um comando tatico; permuta, calculo e validacao sao do motor. Rele as views mesmo na recusa. */
export function useTacticsCommand() {
  const client = useGameClient();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async (cmd: UserCommand) => {
      try {
        await client.jogo.send(cmd);
      } finally {
        await Promise.all(
          [TACTICS_VIEW_KEY, SQUAD_VIEW_KEY, PRE_MATCH_VIEW_KEY].map((queryKey) =>
            queryClient.invalidateQueries({ queryKey }),
          ),
        );
      }
    },
  });
}
