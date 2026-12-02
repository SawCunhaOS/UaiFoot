import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useGameClient } from '@/client/GameClient';

export const INBOX_VIEW_KEY = ['jogo', 'view', 'inbox'] as const;

export function useInboxView() {
  const client = useGameClient();
  return useQuery({
    queryKey: INBOX_VIEW_KEY,
    queryFn: () => client.jogo.view('inbox'),
    retry: false,
  });
}

/** Responde um item; invalida todas as views (Inicio, Caixa, badge) mesmo se o item expirou. */
export function useRespondInboxItem() {
  const client = useGameClient();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async (v: { itemId: number; actionId: number }) => {
      try {
        await client.jogo.send({
          type: 'responderInbox',
          data: { itemId: v.itemId, opcaoId: v.actionId },
        });
      } finally {
        await queryClient.invalidateQueries({ queryKey: ['jogo'] });
      }
    },
  });
}
