import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useGameClient } from '@/client/GameClient';

export const SQUAD_VIEW_KEY = ['jogo', 'view', 'squad'] as const;

export function useSquadView() {
  const client = useGameClient();
  return useQuery({
    queryKey: SQUAD_VIEW_KEY,
    queryFn: () => client.jogo.view('squad'),
    retry: false,
  });
}

/** Troca a camisa; a permuta e a validacao sao do motor. Rele a view mesmo na recusa. */
export function useSetShirtNumber() {
  const client = useGameClient();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async (v: { playerId: number; numero: number }) => {
      try {
        await client.jogo.send({ type: 'definirNumero', data: v });
      } finally {
        await queryClient.invalidateQueries({ queryKey: SQUAD_VIEW_KEY });
      }
    },
  });
}
