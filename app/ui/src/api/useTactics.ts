import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useGameClient } from '@/client/GameClient';
import type { GridCellDto } from '@/client/types';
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

/** Move um atleta; permuta e validacao sao do motor. Rele as views mesmo na recusa. */
export function useAssignSlot() {
  const client = useGameClient();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async (v: { playerId: number; cell: GridCellDto | null }) => {
      try {
        await client.jogo.send({ type: 'definirEscalacao', data: v });
      } finally {
        await Promise.all(
          [TACTICS_VIEW_KEY, SQUAD_VIEW_KEY].map((queryKey) =>
            queryClient.invalidateQueries({ queryKey }),
          ),
        );
      }
    },
  });
}
