import { useEffect, useId, useState, type ComponentType } from 'react';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import { PageHeader } from '@/components/PageHeader';
import { useNewGame, useNewGamePreview } from '@/api/useNewGame';
import { ProgressModal } from '@/components/ProgressModal';
import {
  FICHA_TOTAL_PONTOS,
  somaAtributos,
  validarFichaLocal,
  type FichaTecnicoStepProps,
} from '@/api/ficha';
import { randomSeed } from '@/client/types';
import { useSessionStore } from '@/state/sessionStore';
import { useUiStore } from '@/store/uiStore';

const SEED_MAX = 18_446_744_073_709_551_615n;
const PACK_ID_RE = /^[A-Za-z0-9._-]+$/;
const EVENT_KEYS = [
  'mesIniciado',
  'viradaDeTemporada',
  'jogadorLesionado',
  'reuniaoDeAlerta',
  'ultimatoDado',
  'protestoDaTorcida',
  'tecnicoDemitido',
  'tecnicoContratado',
  'conviteDeSelecao',
  'janelaDeConvocacao',
] as const;

type Etapa = 'pack' | 'ficha' | 'opcoes' | 'criar';

/** Seed `u64`: so digitos decimais dentro de `0..=2^64-1`. */
export function validarSeed(seed: string): 'seedVazia' | 'seedInvalida' | null {
  const s = seed.trim();
  if (s.length === 0) return 'seedVazia';
  if (!/^\d+$/.test(s) || BigInt(s) > SEED_MAX) return 'seedInvalida';
  return null;
}

function erroPack(packId: string): 'packVazio' | null {
  const p = packId.trim();
  return p.length === 0 || !PACK_ID_RE.test(p) || p.includes('..') ? 'packVazio' : null;
}

export interface NovoJogoWizardProps {
  /** Etapa da ficha, injetada pela rota (telas nao importam outras telas). */
  FichaStep: ComponentType<FichaTecnicoStepProps>;
  onCreated?: () => void;
  /** Volta a tela inicial; sem rota, o botao nao aparece. */
  onBack?: () => void;
}

export function NovoJogoWizard({ FichaStep, onCreated, onBack }: NovoJogoWizardProps) {
  const { t } = useTranslation('novoJogo');
  const draft = useUiStore((s) => s.draft);
  const patchDraft = useUiStore((s) => s.patchDraft);
  const resetDraft = useUiStore((s) => s.resetDraft);
  const setSession = useSessionStore((s) => s.setSession);
  const [etapaSalva, setEtapa] = useState<Etapa>('pack');
  const [copia, setCopia] = useState<'ok' | 'falha' | null>(null);
  const packId = useId();
  const seedId = useId();
  const packErrId = useId();
  const seedErrId = useId();
  const mutation = useNewGame();

  // so na montagem: apagar o campo nao pode sortear outra seed por baixo do usuario
  useEffect(() => {
    if (useUiStore.getState().draft.seed === '') patchDraft({ seed: randomSeed() });
  }, [patchDraft]);

  const etapas: Etapa[] = draft.mode === 'carreira' ? ['pack', 'ficha', 'opcoes', 'criar'] : ['pack', 'opcoes', 'criar'];
  // modo livre estando em 'ficha': a etapa deixa de existir, volta para 'pack'
  const etapa: Etapa = etapas.includes(etapaSalva) ? etapaSalva : 'pack';
  const idx = etapas.indexOf(etapa);
  const { reset: resetCriacao } = mutation;

  // erro de criacao antigo nao vale para outro rascunho/etapa
  useEffect(() => {
    resetCriacao();
  }, [draft, etapa, resetCriacao]);
  const fichaLocalErro = draft.mode === 'carreira' ? validarFichaLocal(draft) : null;
  const preview = useNewGamePreview(
    draft,
    (etapa === 'ficha' || etapa === 'opcoes' || etapa === 'criar') &&
      erroPack(draft.packId) === null &&
      fichaLocalErro === null,
  );

  const traduzErro = (err: unknown): string | null => {
    if (!err) return null;
    const msg = err instanceof Error ? err.message : String(err);
    if (msg.includes('ficha.pontos_invalidos'))
      return t('erroPontosInvalidos', { total: FICHA_TOTAL_PONTOS });
    if (msg.includes('ausente ou ilegivel'))
      return t('erroPackAusente');
    return t('erroEngine', { mensagem: msg });
  };

  const seedErro = validarSeed(draft.seed);
  const packErro = erroPack(draft.packId);
  const podeAvancar =
    etapa === 'pack'
      ? seedErro === null && packErro === null
      : etapa === 'ficha'
        ? fichaLocalErro === null && preview.isSuccess && preview.data.previsao !== null
        : true;
  const podeCriar = seedErro === null && packErro === null && fichaLocalErro === null;

  const copiarSeed = async () => {
    try {
      await navigator.clipboard.writeText(draft.seed.trim());
      setCopia('ok');
    } catch {
      setCopia('falha');
    }
  };

  const criar = () => {
    mutation.mutate(draft, {
      onSuccess: () => {
        setSession({ hasSave: true });
        resetDraft();
        onCreated?.();
      },
    });
  };

  const comp = preview.data?.competicoes ?? [];
  const toggleEvento = (k: string) =>
    patchDraft({
      options: {
        ...draft.options,
        interrupcoes: draft.options.interrupcoes.includes(k)
          ? draft.options.interrupcoes.filter((x) => x !== k)
          : [...draft.options.interrupcoes, k],
      },
    });

  return (
    <main className="uaifoot-shell-container" data-testid="novo-jogo-screen">
      <section className="uaifoot-card" style={{ display: 'grid', gap: 'var(--space-md)' }}>
        <PageHeader
          title={t('titulo')}
          subtitle={t('subtitulo')}
          actions={
            onBack && (
              <button type="button" onClick={onBack}>
                {t('voltarInicio')}
              </button>
            )
          }
        />
        <ol aria-label={t('etapasLabel')} className="uaifoot-row-wrap" style={{ listStyle: 'none', padding: 0 }}>
          {etapas.map((e, i) => (
            <li key={e} aria-current={e === etapa ? 'step' : undefined} className={e === etapa ? 'uaifoot-badge uaifoot-badge-success' : 'uaifoot-badge'}>
              {i + 1}. {t(`etapa.${e}`)}
            </li>
          ))}
        </ol>

        {etapa === 'pack' && (
          <section style={{ display: 'grid', gap: 'var(--space-md)' }} data-testid="pack-step">
            <div className="uaifoot-two-cols">
            <label htmlFor={packId} style={{ display: 'grid', gap: 'var(--space-xs)' }}>
              <span>{t('pack.packLabel')}</span>
              <input
                id={packId}
                type="text"
                value={draft.packId}
                aria-invalid={packErro !== null}
                aria-describedby={packErro ? packErrId : undefined}
                onChange={(e) => patchDraft({ packId: e.target.value })}
              />
            </label>
            {packErro && (
              <p id={packErrId} role="alert" data-testid="erro-pack">
                {t('erroPackVazio')}
              </p>
            )}
            <label htmlFor={seedId} style={{ display: 'grid', gap: 'var(--space-xs)' }}>
              <span>{t('pack.seedLabel')}</span>
              <input
                id={seedId}
                type="text"
                inputMode="numeric"
                value={draft.seed}
                aria-invalid={seedErro !== null}
                aria-describedby={seedErro ? seedErrId : undefined}
                onChange={(e) => {
                  setCopia(null);
                  patchDraft({ seed: e.target.value });
                }}
              />
            </label>
            </div>
            <p className="uaifoot-muted">{t('pack.seedAjuda')}</p>
            {seedErro && (
              <p id={seedErrId} role="alert" data-testid="erro-seed">
                {seedErro === 'seedVazia' ? t('erroSeedVazia') : t('erroSeedInvalida')}
              </p>
            )}
            <div className="uaifoot-row-wrap">
              <button
                type="button"
                onClick={() => {
                  setCopia(null);
                  patchDraft({ seed: randomSeed() });
                }}
              >
                {t('pack.gerarSeed')}
              </button>
              <button type="button" disabled={seedErro !== null} onClick={() => void copiarSeed()}>
                {t('pack.copiarSeed')}
              </button>
              <span role="status" data-testid="seed-copia-status">
                {copia === 'ok' ? t('pack.seedCopiada') : copia === 'falha' ? t('pack.seedNaoCopiada') : ''}
              </span>
            </div>
            <fieldset>
              <legend>{t('pack.modoLabel')}</legend>
              {(['carreira', 'livre'] as const).map((m) => (
                <label key={m} style={{ display: 'flex', gap: 'var(--space-sm)', minHeight: 36 }}>
                  <input
                    type="radio"
                    name="modo"
                    checked={draft.mode === m}
                    onChange={() => patchDraft({ mode: m })}
                  />
                  <span>
                    {t(m === 'carreira' ? 'pack.modoCarreira' : 'pack.modoLivre')}
                    {' - '}
                    <span className="uaifoot-muted">
                      {t(m === 'carreira' ? 'pack.modoCarreiraDesc' : 'pack.modoLivreDesc')}
                    </span>
                  </span>
                </label>
              ))}
            </fieldset>
          </section>
        )}

        {etapa === 'ficha' && (
          <FichaStep
            draft={draft}
            onChange={patchDraft}
            preview={preview}
            engineError={traduzErro(preview.error)}
          />
        )}

        {etapa === 'opcoes' && (
          <section style={{ display: 'grid', gap: 'var(--space-md)' }} data-testid="opcoes-step">
            <fieldset>
              <legend>{t('opcoes.varTitulo')}</legend>
              {comp.filter((c) => c.varDisponivel).length === 0 && (
                <p className="uaifoot-muted">{t('opcoes.varVazio')}</p>
              )}
              {comp
                .filter((c) => c.varDisponivel)
                .map((c) => (
                  <label key={c.id} style={{ display: 'flex', gap: 'var(--space-sm)', minHeight: 36 }}>
                    <input
                      type="checkbox"
                      checked={draft.options.varPorCompeticao[c.id] ?? true}
                      onChange={(e) =>
                        patchDraft({
                          options: {
                            ...draft.options,
                            varPorCompeticao: {
                              ...draft.options.varPorCompeticao,
                              [c.id]: e.target.checked,
                            },
                          },
                        })
                      }
                    />
                    <span>{c.nome}</span>
                  </label>
                ))}
            </fieldset>
            <label style={{ display: 'grid', gap: 'var(--space-xs)' }}>
              <span>{t('opcoes.caosLabel')}</span>
              <input
                type="number"
                min={0}
                max={100}
                value={draft.options.caos}
                onChange={(e) =>
                  patchDraft({
                    options: {
                      ...draft.options,
                      caos: Math.min(100, Math.max(0, Number.parseInt(e.target.value, 10) || 0)),
                    },
                  })
                }
              />
            </label>
            <label style={{ display: 'grid', gap: 'var(--space-xs)' }}>
              <span>{t('opcoes.autosaveLabel')}</span>
              <input
                type="number"
                min={1}
                max={365}
                value={draft.options.autosaveDias}
                onChange={(e) =>
                  patchDraft({
                    options: {
                      ...draft.options,
                      autosaveDias: Math.min(
                        365,
                        Math.max(1, Number.parseInt(e.target.value, 10) || 1),
                      ),
                    },
                  })
                }
              />
            </label>
            <fieldset>
              <legend>{t('opcoes.interrupcoesTitulo')}</legend>
              <p className="uaifoot-muted">{t('opcoes.interrupcoesAjuda')}</p>
              {EVENT_KEYS.map((k) => (
                <label key={k} style={{ display: 'flex', gap: 'var(--space-sm)', minHeight: 36 }}>
                  <input
                    type="checkbox"
                    checked={draft.options.interrupcoes.includes(k)}
                    onChange={() => toggleEvento(k)}
                  />
                  <span>{t(`opcoes.evento.${k}`)}</span>
                </label>
              ))}
            </fieldset>
          </section>
        )}

        {etapa === 'criar' && (
          <section style={{ display: 'grid', gap: 'var(--space-sm)' }} data-testid="criar-step">
            <h2>{t('resumo.titulo')}</h2>
            <dl>
              <dt>{t('resumo.pack')}</dt>
              <dd>{draft.packId}</dd>
              <dt>{t('resumo.seed')}</dt>
              <dd className="uaifoot-mono">{draft.seed}</dd>
              <dt>{t('resumo.modo')}</dt>
              <dd>{t(draft.mode === 'carreira' ? 'pack.modoCarreira' : 'pack.modoLivre')}</dd>
              {draft.mode === 'carreira' && (
                <>
                  <dt>{t('resumo.tecnico')}</dt>
                  <dd>
                    {draft.coachName.trim()} ({somaAtributos(draft.attributes)}/{FICHA_TOTAL_PONTOS})
                  </dd>
                  {preview.data?.previsao && (
                    <>
                      <dt>{t('resumo.reputacao')}</dt>
                      <dd>{preview.data.previsao.reputacao}</dd>
                    </>
                  )}
                </>
              )}
            </dl>
          </section>
        )}

        {mutation.error && (
          <p role="alert" data-testid="erro-criar">
            {traduzErro(mutation.error)}
          </p>
        )}

        <div className="uaifoot-row-wrap">
          <button
            type="button"
            disabled={idx === 0 || mutation.isPending}
            onClick={() => setEtapa(etapas[idx - 1] ?? 'pack')}
          >
            {t('voltar')}
          </button>
          {etapa === 'criar' ? (
            <button
              type="button"
              className="uaifoot-btn uaifoot-btn-primary"
              disabled={!podeCriar || mutation.isPending}
              onClick={criar}
            >
              {t('criar')}
            </button>
          ) : (
            <button
              type="button"
              className="uaifoot-btn uaifoot-btn-primary"
              disabled={!podeAvancar}
              onClick={() => setEtapa(etapas[idx + 1] ?? 'criar')}
            >
              {t('avancar')}
            </button>
          )}
        </div>
      </section>
      <ProgressModal
        open={mutation.isPending}
        title={t('progresso.titulo')}
        statusText={t('progresso.status')}
      />
    </main>
  );
}
