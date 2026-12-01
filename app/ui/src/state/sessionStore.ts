import { create } from 'zustand';
import { CURRENT_MILESTONE, type Milestone } from '@/nav/sections';

export interface ActiveClubSummary {
  id: string;
  name: string;
}

export interface CareerSessionState {
  hasSave: boolean;
  activeClub: ActiveClubSummary | null;
  season: number;
  currentDate: string;
  nextCommitment: string | null;
  unreadInboxCount: number;
  milestone: Milestone;
  onAdvance: (() => void) | null;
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
  milestone: CURRENT_MILESTONE,
  onAdvance: null,
};

export const useSessionStore = create<CareerSessionState>((set) => ({
  ...INITIAL_SESSION_STATE,
  setSession: (partial) => set(partial),
  resetSession: () => set(INITIAL_SESSION_STATE),
}));
