export type Milestone = '0.1' | '0.2' | '0.3' | '0.4' | '1.0.0';

export type NavGroupId = 'principal' | 'time' | 'mundo' | 'gestao';

export type ShortcutDigit = '1' | '2' | '3' | '4' | '5' | '6' | '7' | '8' | '9' | '0';

export interface NavSectionDef {
  id: string;
  i18nKey:
    | 'inicio'
    | 'caixaEntrada'
    | 'calendario'
    | 'elenco'
    | 'tatica'
    | 'partidas'
    | 'treinos'
    | 'competicoes'
    | 'clubes'
    | 'contratacoes'
    | 'meuClube'
    | 'carreira'
    | 'configuracoes';
  group: NavGroupId;
  icon: string;
  to: string;
  minMilestone: Milestone;
  available: boolean;
  digit?: ShortcutDigit;
}

export const CURRENT_MILESTONE: Milestone = '0.1';

const MILESTONE_ORDER: Record<Milestone, number> = {
  '0.1': 1,
  '0.2': 2,
  '0.3': 3,
  '0.4': 4,
  '1.0.0': 5,
};

export const NAV_GROUPS: readonly NavGroupId[] = ['principal', 'time', 'mundo', 'gestao'] as const;

export const NAV_SECTIONS: readonly NavSectionDef[] = [
  {
    id: 'inicio',
    icon: '🏠',
    i18nKey: 'inicio',
    group: 'principal',
    to: '/inicio',
    minMilestone: '0.1',
    available: true,
    digit: '1',
  },
  {
    id: 'caixa-entrada',
    icon: '📥',
    i18nKey: 'caixaEntrada',
    group: 'principal',
    to: '/caixa-entrada',
    minMilestone: '0.1',
    available: true,
    digit: '2',
  },
  {
    id: 'calendario',
    icon: '📅',
    i18nKey: 'calendario',
    group: 'principal',
    to: '/calendario',
    minMilestone: '0.1',
    available: true,
    digit: '3',
  },
  {
    id: 'elenco',
    icon: '👥',
    i18nKey: 'elenco',
    group: 'time',
    to: '/elenco',
    minMilestone: '0.1',
    available: true,
    digit: '4',
  },
  {
    id: 'tatica',
    icon: '📋',
    i18nKey: 'tatica',
    group: 'time',
    to: '/tatica',
    minMilestone: '0.1',
    available: true,
    digit: '5',
  },
  {
    id: 'partidas',
    icon: '⚽',
    i18nKey: 'partidas',
    group: 'time',
    to: '/partidas',
    minMilestone: '0.1',
    available: true,
    digit: '6',
  },
  {
    id: 'treinos',
    icon: '🏋️',
    i18nKey: 'treinos',
    group: 'time',
    to: '/treinos',
    minMilestone: '0.2',
    available: false,
  },
  {
    id: 'competicoes',
    icon: '🏆',
    i18nKey: 'competicoes',
    group: 'mundo',
    to: '/competicoes',
    minMilestone: '0.1',
    available: true,
    digit: '7',
  },
  {
    id: 'clubes',
    icon: '🛡️',
    i18nKey: 'clubes',
    group: 'mundo',
    to: '/clubes',
    minMilestone: '0.1',
    available: true,
    digit: '8',
  },
  {
    id: 'contratacoes',
    icon: '💼',
    i18nKey: 'contratacoes',
    group: 'mundo',
    to: '/contratacoes',
    minMilestone: '0.3',
    available: false,
  },
  {
    id: 'meu-clube',
    icon: '🏟️',
    i18nKey: 'meuClube',
    group: 'gestao',
    to: '/meu-clube',
    minMilestone: '0.4',
    available: false,
  },
  {
    id: 'carreira',
    icon: '🎖️',
    i18nKey: 'carreira',
    group: 'gestao',
    to: '/carreira',
    minMilestone: '0.1',
    available: true,
    digit: '9',
  },
  {
    id: 'configuracoes',
    icon: '⚙️',
    i18nKey: 'configuracoes',
    group: 'gestao',
    to: '/configuracoes',
    minMilestone: '0.1',
    available: true,
    digit: '0',
  },
] as const;

export function isMilestoneEnabled(
  minMilestone: Milestone,
  currentMilestone: Milestone = CURRENT_MILESTONE,
): boolean {
  return MILESTONE_ORDER[minMilestone] <= MILESTONE_ORDER[currentMilestone];
}

export function getVisibleNavSections(
  currentMilestone: Milestone = CURRENT_MILESTONE,
  availableRoutes?: ReadonlySet<string>,
): NavSectionDef[] {
  return NAV_SECTIONS.filter((section) => {
    if (!section.available) {
      return false;
    }
    if (!isMilestoneEnabled(section.minMilestone, currentMilestone)) {
      return false;
    }
    if (availableRoutes && !availableRoutes.has(section.to)) {
      return false;
    }
    return true;
  });
}

export interface NavGroupEntry {
  group: NavGroupId;
  sections: NavSectionDef[];
}

export function getNavSectionsByGroup(
  currentMilestone: Milestone = CURRENT_MILESTONE,
  availableRoutes?: ReadonlySet<string>,
): NavGroupEntry[] {
  const visible = getVisibleNavSections(currentMilestone, availableRoutes);
  return NAV_GROUPS.map((group) => ({
    group,
    sections: visible.filter((section) => section.group === group),
  })).filter((entry) => entry.sections.length > 0);
}
