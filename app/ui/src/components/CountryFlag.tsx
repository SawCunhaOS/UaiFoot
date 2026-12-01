import { useId, type ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import { sanitizeSvgId } from '@/components/KitSvg';

export interface CountryFlagProps {
  code: string;
  countryName?: string;
  size?: number;
  decorative?: boolean;
  className?: string;
}

const COUNTRY_ALIASES: Record<string, string> = {
  BR: 'BRA',
  BRA: 'BRA',
  BRASIL: 'BRA',
  BRAZIL: 'BRA',
  AR: 'ARG',
  ARG: 'ARG',
  ARGENTINA: 'ARG',
  UY: 'URU',
  URU: 'URU',
  URY: 'URU',
  URUGUAI: 'URU',
  CO: 'COL',
  COL: 'COL',
  COLOMBIA: 'COL',
  CL: 'CHI',
  CHI: 'CHI',
  CHL: 'CHI',
  CHILE: 'CHI',
  PY: 'PAR',
  PAR: 'PAR',
  PRY: 'PAR',
  PARAGUAI: 'PAR',
  PE: 'PER',
  PER: 'PER',
  PERU: 'PER',
  EC: 'ECU',
  ECU: 'ECU',
  EQUADOR: 'ECU',
  BO: 'BOL',
  BOL: 'BOL',
  BOLIVIA: 'BOL',
  VE: 'VEN',
  VEN: 'VEN',
  VENEZUELA: 'VEN',
  PT: 'POR',
  POR: 'POR',
  PRT: 'POR',
  PORTUGAL: 'POR',
  ES: 'ESP',
  ESP: 'ESP',
  ESPANHA: 'ESP',
  IT: 'ITA',
  ITA: 'ITA',
  ITALIA: 'ITA',
  FR: 'FRA',
  FRA: 'FRA',
  FRANCA: 'FRA',
  DE: 'GER',
  GER: 'GER',
  DEU: 'GER',
  ALEMANHA: 'GER',
  ENG: 'ENG',
  'GB-ENG': 'ENG',
  INGLATERRA: 'ENG',
  NL: 'NED',
  NED: 'NED',
  NLD: 'NED',
  HOLANDA: 'NED',
  'PAISES BAIXOS': 'NED',
  BE: 'BEL',
  BEL: 'BEL',
  BELGICA: 'BEL',
  MX: 'MEX',
  MEX: 'MEX',
  MEXICO: 'MEX',
  US: 'USA',
  USA: 'USA',
  EUA: 'USA',
  'ESTADOS UNIDOS': 'USA',
  JP: 'JPN',
  JPN: 'JPN',
  JAPAO: 'JPN',
  KR: 'KOR',
  KOR: 'KOR',
  COREIA: 'KOR',
  'COREIA DO SUL': 'KOR',
  NG: 'NGA',
  NGA: 'NGA',
  NIGERIA: 'NGA',
  SN: 'SEN',
  SEN: 'SEN',
  SENEGAL: 'SEN',
  MA: 'MAR',
  MAR: 'MAR',
  MARROCOS: 'MAR',
  HR: 'CRO',
  CRO: 'CRO',
  HRV: 'CRO',
  CROACIA: 'CRO',
};

function renderFlagArtwork(canonicalCode: string): ReactNode | null {
  switch (canonicalCode) {
    case 'BRA':
      return (
        <>
          <rect width="24" height="16" fill="#009C3B" />
          <polygon points="12,2 22,8 12,14 2,8" fill="#FFDF00" />
          <circle cx="12" cy="8" r="3.4" fill="#002776" />
          <path d="M8.8 7.5 Q12 6.5 15.2 8.7" fill="none" stroke="#FFFFFF" strokeWidth="0.7" />
        </>
      );
    case 'ARG':
      return (
        <>
          <rect width="24" height="5.33" y="0" fill="#74ACDF" />
          <rect width="24" height="5.34" y="5.33" fill="#FFFFFF" />
          <rect width="24" height="5.33" y="10.67" fill="#74ACDF" />
          <circle cx="12" cy="8" r="1.7" fill="#F6B40E" />
        </>
      );
    case 'URU':
      return (
        <>
          <rect width="24" height="16" fill="#FFFFFF" />
          <rect width="24" height="1.8" y="1.8" fill="#0038A8" />
          <rect width="24" height="1.8" y="5.4" fill="#0038A8" />
          <rect width="24" height="1.8" y="9.0" fill="#0038A8" />
          <rect width="24" height="1.8" y="12.6" fill="#0038A8" />
          <rect width="9" height="8" x="0" y="0" fill="#FFFFFF" />
          <circle cx="4.5" cy="4" r="2.1" fill="#FCD116" />
        </>
      );
    case 'COL':
      return (
        <>
          <rect width="24" height="8" y="0" fill="#FCD116" />
          <rect width="24" height="4" y="8" fill="#003893" />
          <rect width="24" height="4" y="12" fill="#CE1126" />
        </>
      );
    case 'CHI':
      return (
        <>
          <rect width="24" height="8" y="0" fill="#FFFFFF" />
          <rect width="24" height="8" y="8" fill="#D52B1E" />
          <rect width="8" height="8" x="0" y="0" fill="#0039A6" />
          <circle cx="4" cy="4" r="1.4" fill="#FFFFFF" />
        </>
      );
    case 'PAR':
      return (
        <>
          <rect width="24" height="5.33" y="0" fill="#D52B1E" />
          <rect width="24" height="5.34" y="5.33" fill="#FFFFFF" />
          <rect width="24" height="5.33" y="10.67" fill="#0038A8" />
          <circle cx="12" cy="8" r="1.4" fill="#FCD116" />
        </>
      );
    case 'PER':
      return (
        <>
          <rect width="8" height="16" x="0" fill="#D91023" />
          <rect width="8" height="16" x="8" fill="#FFFFFF" />
          <rect width="8" height="16" x="16" fill="#D91023" />
        </>
      );
    case 'ECU':
      return (
        <>
          <rect width="24" height="8" y="0" fill="#FFD100" />
          <rect width="24" height="4" y="8" fill="#0033A0" />
          <rect width="24" height="4" y="12" fill="#EF3340" />
          <circle cx="12" cy="8" r="1.5" fill="#7A4F2A" />
        </>
      );
    case 'BOL':
      return (
        <>
          <rect width="24" height="5.33" y="0" fill="#D52B1E" />
          <rect width="24" height="5.34" y="5.33" fill="#F9E300" />
          <rect width="24" height="5.33" y="10.67" fill="#007934" />
        </>
      );
    case 'VEN':
      return (
        <>
          <rect width="24" height="5.33" y="0" fill="#FFCC00" />
          <rect width="24" height="5.34" y="5.33" fill="#00247D" />
          <rect width="24" height="5.33" y="10.67" fill="#CF142B" />
          <path d="M8.5 8.8 Q12 6.8 15.5 8.8" fill="none" stroke="#FFFFFF" strokeWidth="0.9" strokeDasharray="1 1" />
        </>
      );
    case 'POR':
      return (
        <>
          <rect width="9.5" height="16" x="0" fill="#006600" />
          <rect width="14.5" height="16" x="9.5" fill="#FF0000" />
          <circle cx="9.5" cy="8" r="2.6" fill="#FFCC00" />
          <rect x="8.3" y="6.8" width="2.4" height="2.4" fill="#FFFFFF" stroke="#FF0000" strokeWidth="0.6" />
        </>
      );
    case 'ESP':
      return (
        <>
          <rect width="24" height="4" y="0" fill="#AA151B" />
          <rect width="24" height="8" y="4" fill="#F1BF00" />
          <rect width="24" height="4" y="12" fill="#AA151B" />
          <rect width="2.4" height="3.2" x="6" y="6.4" fill="#AA151B" rx="0.5" />
        </>
      );
    case 'ITA':
      return (
        <>
          <rect width="8" height="16" x="0" fill="#009246" />
          <rect width="8" height="16" x="8" fill="#FFFFFF" />
          <rect width="8" height="16" x="16" fill="#CE2B37" />
        </>
      );
    case 'FRA':
      return (
        <>
          <rect width="8" height="16" x="0" fill="#002395" />
          <rect width="8" height="16" x="8" fill="#FFFFFF" />
          <rect width="8" height="16" x="16" fill="#ED2939" />
        </>
      );
    case 'GER':
      return (
        <>
          <rect width="24" height="5.33" y="0" fill="#000000" />
          <rect width="24" height="5.34" y="5.33" fill="#DD0000" />
          <rect width="24" height="5.33" y="10.67" fill="#FFCE00" />
        </>
      );
    case 'ENG':
      return (
        <>
          <rect width="24" height="16" fill="#FFFFFF" />
          <rect width="24" height="3.2" y="6.4" fill="#CE1124" />
          <rect width="3.2" height="16" x="10.4" fill="#CE1124" />
        </>
      );
    case 'NED':
      return (
        <>
          <rect width="24" height="5.33" y="0" fill="#AE1C28" />
          <rect width="24" height="5.34" y="5.33" fill="#FFFFFF" />
          <rect width="24" height="5.33" y="10.67" fill="#21468B" />
        </>
      );
    case 'BEL':
      return (
        <>
          <rect width="8" height="16" x="0" fill="#000000" />
          <rect width="8" height="16" x="8" fill="#FAE042" />
          <rect width="8" height="16" x="16" fill="#ED2939" />
        </>
      );
    case 'MEX':
      return (
        <>
          <rect width="8" height="16" x="0" fill="#006847" />
          <rect width="8" height="16" x="8" fill="#FFFFFF" />
          <rect width="8" height="16" x="16" fill="#CE1126" />
          <circle cx="12" cy="8" r="1.6" fill="#6E4720" />
        </>
      );
    case 'USA':
      return (
        <>
          <rect width="24" height="16" fill="#FFFFFF" />
          <rect width="24" height="2" y="0" fill="#B22234" />
          <rect width="24" height="2" y="4" fill="#B22234" />
          <rect width="24" height="2" y="8" fill="#B22234" />
          <rect width="24" height="2" y="12" fill="#B22234" />
          <rect width="10" height="8" x="0" y="0" fill="#3C3B6E" />
        </>
      );
    case 'JPN':
      return (
        <>
          <rect width="24" height="16" fill="#FFFFFF" />
          <circle cx="12" cy="8" r="4.2" fill="#BC002D" />
        </>
      );
    case 'KOR':
      return (
        <>
          <rect width="24" height="16" fill="#FFFFFF" />
          <circle cx="12" cy="8" r="3.8" fill="#0047A0" />
          <path d="M8.2 8 A3.8 3.8 0 0 1 15.8 8 A1.9 1.9 0 0 1 12 8 A1.9 1.9 0 0 0 8.2 8 Z" fill="#CD2E3A" />
        </>
      );
    case 'NGA':
      return (
        <>
          <rect width="8" height="16" x="0" fill="#008751" />
          <rect width="8" height="16" x="8" fill="#FFFFFF" />
          <rect width="8" height="16" x="16" fill="#008751" />
        </>
      );
    case 'SEN':
      return (
        <>
          <rect width="8" height="16" x="0" fill="#00853F" />
          <rect width="8" height="16" x="8" fill="#FDEF42" />
          <rect width="8" height="16" x="16" fill="#E31B23" />
          <circle cx="12" cy="8" r="1.6" fill="#00853F" />
        </>
      );
    case 'MAR':
      return (
        <>
          <rect width="24" height="16" fill="#C1272D" />
          <polygon
            points="12,4.6 13.1,7.8 16.4,7.8 13.7,9.7 14.7,12.8 12,10.9 9.3,12.8 10.3,9.7 7.6,7.8 10.9,7.8"
            fill="none"
            stroke="#006233"
            strokeWidth="0.9"
          />
        </>
      );
    case 'CRO':
      return (
        <>
          <rect width="24" height="5.33" y="0" fill="#FF0000" />
          <rect width="24" height="5.34" y="5.33" fill="#FFFFFF" />
          <rect width="24" height="5.33" y="10.67" fill="#171796" />
          <rect width="3.6" height="4" x="10.2" y="6" fill="#FF0000" stroke="#FFFFFF" strokeWidth="0.5" />
        </>
      );
    default:
      return null;
  }
}

export function normalizeCountryCode(code: string): string {
  const normalized = code
    .trim()
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .toUpperCase();
  return COUNTRY_ALIASES[normalized] ?? normalized;
}

export function CountryFlag({
  code,
  countryName,
  size = 24,
  decorative = false,
  className,
}: CountryFlagProps) {
  const { t } = useTranslation('common');
  const rawId = useId();
  const clipId = `flag-clip-${sanitizeSvgId(rawId)}`;

  const canonical = normalizeCountryCode(code);
  const artwork = renderFlagArtwork(canonical);
  const isKnown = artwork !== null;

  const resolvedCountryName =
    countryName?.trim() ||
    (isKnown
      ? t(`identity.countries.${canonical}`, { defaultValue: canonical })
      : t('identity.flagUnknownCountry', { code: code.trim().toUpperCase() || '?' }));

  const ariaLabel = t('identity.flagAlt', { country: resolvedCountryName });
  const height = Math.round((size * 2) / 3);

  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      viewBox="0 0 24 16"
      width={size}
      height={height}
      className={className}
      role={decorative ? undefined : 'img'}
      aria-label={decorative ? undefined : ariaLabel}
      aria-hidden={decorative ? true : undefined}
      data-testid="country-flag"
      data-country-code={canonical}
      data-flag-known={isKnown ? 'true' : 'false'}
    >
      <defs>
        <clipPath id={clipId}>
          <rect x="0.5" y="0.5" width="23" height="15" rx="2" ry="2" />
        </clipPath>
      </defs>

      <g clipPath={`url(#${clipId})`}>
        {isKnown ? (
          artwork
        ) : (
          <g data-testid="country-flag-neutral">
            <rect width="24" height="16" fill="var(--bg-elevated, #1E2A23)" />
            <rect width="24" height="5.33" y="5.33" fill="var(--bg-subtle, #25342B)" />
            <circle
              cx="12"
              cy="8"
              r="3.2"
              fill="none"
              stroke="var(--text-secondary, #9FB0A5)"
              strokeWidth="1"
            />
            <line
              x1="8.8"
              y1="8"
              x2="15.2"
              y2="8"
              stroke="var(--text-secondary, #9FB0A5)"
              strokeWidth="0.8"
            />
            <ellipse
              cx="12"
              cy="8"
              rx="1.5"
              ry="3.2"
              fill="none"
              stroke="var(--text-secondary, #9FB0A5)"
              strokeWidth="0.8"
            />
          </g>
        )}
      </g>

      <rect
        x="0.5"
        y="0.5"
        width="23"
        height="15"
        rx="2"
        ry="2"
        fill="none"
        stroke="rgba(0, 0, 0, 0.25)"
        strokeWidth="1"
      />
    </svg>
  );
}
