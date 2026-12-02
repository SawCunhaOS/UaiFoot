import { create } from 'zustand';
import type { Escudo, FeedItemDto } from '@/bindings';
import { CURRENT_MILESTONE, type Milestone } from '@/nav/sections';

export interface ActiveClubSummary {
  id: string;
  name: string;
  escudo?: Escudo;
}

export interface AdvanceToast {
  /** Muda a cada toast: serve de `key` para reiniciar o timer. */
  id: number;
  tone: 'info' | 'warning' | 'danger';
  message: string;
}

export interface CareerSessionState {
  hasSave: boolean;
  activeClub: ActiveClubSummary | null;
  season: number;
  currentDate: string;
  nextCommitment: string | null;
  unreadInboxCount: number;
  latestNews: FeedItemDto | null;
  blockingCount: number;
  milestone: Milestone;
  onAdvance: (() => void) | null;
  advanceToast: AdvanceToast | null;
  setSession: (partial: Partial<Omit<CareerSessionState, 'setSession' | 'resetSession'>>) => void;
  resetSession: () => void;
}

const INITIAL_SESSION_STATE = {
  hasSave: false,
  activeClub: null,
  season: 2026,
  currentDate: '01/03/2026',
  nextCommitment: null,
  unreadInboxCount: 0,
  latestNews: null,
  blockingCount: 0,
  milestone: CURRENT_MILESTONE,
  onAdvance: null,
  advanceToast: null,
};

export const useSessionStore = create<CareerSessionState>((set) => ({
  ...INITIAL_SESSION_STATE,
  setSession: (partial) => set(partial),
  resetSession: () => set(INITIAL_SESSION_STATE),
}));
