import { useQuery, useQueryClient } from '@tanstack/react-query';
import { useNavigate } from '@tanstack/react-router';
import { useGameClient } from '@/client/GameClient';
import type { ClubOfferDto, FreeModeClubDto } from '@/client/types';
import { useSessionStore } from '@/state/sessionStore';

export const OFFERS_VIEW_KEY = ['jogo', 'view', 'offers'] as const;

export function useOffersView() {
  const client = useGameClient();
  return useQuery({
    queryKey: OFFERS_VIEW_KEY,
    queryFn: () => client.jogo.view('offers'),
    retry: false,
  });
}

export interface NegotiationTerms {
  salario: number;
  duracaoAnos: number;
  orcamento: number;
}

/**
 * A decisao ja foi registrada no motor, mas o dia nao rodou (`day`) ou o clube
 * ainda nao apareceu na releitura (`club`). Nao e falha: a tela avisa e deixa
 * seguir por "Avancar o tempo".
 */
export class DecisionPendingError extends Error {
  constructor(readonly reason: 'day' | 'club') {
    super(reason);
  }
}

/**
 * Decisoes sobre propostas. Todas enviam o comando e invalidam as queries do
 * jogo; aceitar, negociar e escolher ainda rodam um dia, que e quando o motor
 * firma o contrato ou responde com a contraproposta.
 */
export function useOfferActions() {
  const client = useGameClient();
  const queryClient = useQueryClient();
  const navigate = useNavigate();
  const setSession = useSessionStore((s) => s.setSession);

  const refresh = () => queryClient.invalidateQueries({ queryKey: ['jogo'] });
  // o comando ja foi aceito; se o dia falhar a decisao fica registrada e a view reflete isso
  const runDay = async () => {
    try {
      await client.jogo.send({ type: 'avancarDia' });
    } catch {
      await refresh();
      throw new DecisionPendingError('day');
    }
  };
  const assumir = async (club: { id: number; name: string }) => {
    await runDay();
    let hasClub = false;
    try {
      hasClub = (await client.jogo.view('offers')).hasClub;
    } catch {
      // a releitura falhou: tratado como clube ainda nao confirmado
    }
    if (!hasClub) {
      await refresh();
      throw new DecisionPendingError('club');
    }
    setSession({ hasSave: true, activeClub: { id: String(club.id), name: club.name } });
    await refresh();
    await navigate({ to: '/inicio' });
  };

  return {
    async accept(offer: ClubOfferDto): Promise<void> {
      await client.jogo.send({ type: 'aceitarProposta', data: { itemId: offer.itemId } });
      await assumir(offer.club);
    },
    async negotiate(offer: ClubOfferDto, terms: NegotiationTerms): Promise<void> {
      await client.jogo.send({
        type: 'negociarProposta',
        data: { itemId: offer.itemId, ...terms },
      });
      await runDay();
      await refresh();
    },
    async decline(offer: ClubOfferDto): Promise<void> {
      await client.jogo.send({ type: 'recusarProposta', data: { itemId: offer.itemId } });
      await refresh();
    },
    async choose(entry: FreeModeClubDto): Promise<void> {
      await client.jogo.send({ type: 'escolherClube', data: { clubId: entry.club.id } });
      await assumir(entry.club);
    },
    async advance(): Promise<void> {
      await client.jogo.send({ type: 'avancarDia' });
      // contrato firmado pelo "Avancar o tempo": a sessao ainda nao tem clube ativo
      if (!useSessionStore.getState().activeClub) {
        const { club } = await client.jogo.view('home');
        if (club) {
          setSession({ hasSave: true, activeClub: { id: String(club.id), name: club.name } });
        }
      }
      await refresh();
    },
  };
}
