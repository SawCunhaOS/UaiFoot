import { useState } from 'react';
import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { PillTabs, type PillTabItem } from '@/components/PillTabs';
import { MeterBar } from '@/components/MeterBar';
import { ConfirmDialog } from '@/components/ConfirmDialog';
import { ProgressModal } from '@/components/ProgressModal';
import { ToastBanner } from '@/components/ToastBanner';
import { EmptyState } from '@/components/EmptyState';
import { AttributeTooltip } from '@/components/AttributeTooltip';
import { TutorialCoachmark } from '@/components/TutorialCoachmark';

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

describe('PillTabs', () => {
  const sampleTabs: readonly PillTabItem<'resumo' | 'elenco' | 'financas'>[] = [
    { id: 'resumo', label: 'Resumo', panelId: 'panel-resumo' },
    { id: 'elenco', label: 'Elenco', badge: 26, panelId: 'panel-elenco' },
    { id: 'financas', label: 'Finanças', panelId: 'panel-financas' },
  ];

  function ControlledTabs({ tabs = sampleTabs }: { tabs?: readonly PillTabItem[] }) {
    const [activeId, setActiveId] = useState<string>(tabs[0]?.id ?? 'resumo');
    return (
      <PillTabs
        tabs={tabs}
        activeId={activeId}
        onChange={setActiveId}
        ariaLabel="Seções do clube"
      />
    );
  }

  it('implements WAI-ARIA tabs with ArrowRight/ArrowLeft wrap-around and Home/End', () => {
    render(<ControlledTabs />);

    const tablist = screen.getByRole('tablist', { name: 'Seções do clube' });
    expect(tablist).toBeInTheDocument();

    const tabResumo = screen.getByRole('tab', { name: 'Resumo' });
    const tabElenco = screen.getByRole('tab', { name: /Elenco/ });
    const tabFinancas = screen.getByRole('tab', { name: 'Finanças' });

    expect(tabResumo).toHaveAttribute('aria-selected', 'true');
    expect(tabResumo).toHaveAttribute('tabindex', '0');
    expect(tabElenco).toHaveAttribute('aria-selected', 'false');
    expect(tabElenco).toHaveAttribute('tabindex', '-1');

    tabResumo.focus();
    fireEvent.keyDown(tabResumo, { key: 'ArrowRight' });
    expect(tabElenco).toHaveFocus();
    expect(tabElenco).toHaveAttribute('aria-selected', 'true');
    expect(tabResumo).toHaveAttribute('aria-selected', 'false');

    fireEvent.keyDown(tabElenco, { key: 'ArrowRight' });
    expect(tabFinancas).toHaveFocus();
    expect(tabFinancas).toHaveAttribute('aria-selected', 'true');

    // Wrap around from last to first
    fireEvent.keyDown(tabFinancas, { key: 'ArrowRight' });
    expect(tabResumo).toHaveFocus();
    expect(tabResumo).toHaveAttribute('aria-selected', 'true');

    // Wrap around from first to last
    fireEvent.keyDown(tabResumo, { key: 'ArrowLeft' });
    expect(tabFinancas).toHaveFocus();
    expect(tabFinancas).toHaveAttribute('aria-selected', 'true');

    // Home / End
    fireEvent.keyDown(tabFinancas, { key: 'Home' });
    expect(tabResumo).toHaveFocus();
    expect(tabResumo).toHaveAttribute('aria-selected', 'true');

    fireEvent.keyDown(tabResumo, { key: 'End' });
    expect(tabFinancas).toHaveFocus();
    expect(tabFinancas).toHaveAttribute('aria-selected', 'true');
  });

  it('skips disabled tabs during keyboard navigation', () => {
    const tabsWithDisabled: readonly PillTabItem[] = [
      { id: 'a', label: 'Aba A' },
      { id: 'b', label: 'Aba B', disabled: true },
      { id: 'c', label: 'Aba C' },
    ];
    render(<ControlledTabs tabs={tabsWithDisabled} />);

    const tabA = screen.getByRole('tab', { name: 'Aba A' });
    const tabC = screen.getByRole('tab', { name: 'Aba C' });

    tabA.focus();
    fireEvent.keyDown(tabA, { key: 'ArrowRight' });
    expect(tabC).toHaveFocus();
    expect(tabC).toHaveAttribute('aria-selected', 'true');
  });

  it('falls back to tabIndex=0 on first enabled tab when activeId is invalid or disabled, and ignores modifier keys', () => {
    const onChange = vi.fn();
    const tabs: readonly PillTabItem[] = [
      { id: 'a', label: 'Aba A', disabled: true },
      { id: 'b', label: 'Aba B' },
      { id: 'c', label: 'Aba C' },
    ];
    render(
      <PillTabs
        tabs={tabs}
        activeId="inexistente"
        onChange={onChange}
        ariaLabel="Abas fallback"
      />,
    );

    const tabA = screen.getByRole('tab', { name: 'Aba A' });
    const tabB = screen.getByRole('tab', { name: 'Aba B' });
    const tabC = screen.getByRole('tab', { name: 'Aba C' });

    expect(tabA).toHaveAttribute('tabindex', '-1');
    expect(tabB).toHaveAttribute('tabindex', '0');
    expect(tabC).toHaveAttribute('tabindex', '-1');

    tabB.focus();
    fireEvent.keyDown(tabB, { key: 'ArrowRight', altKey: true });
    fireEvent.keyDown(tabB, { key: 'ArrowRight', ctrlKey: true });
    fireEvent.keyDown(tabB, { key: 'End', metaKey: true });
    expect(onChange).not.toHaveBeenCalled();
    expect(tabB).toHaveFocus();
  });
});

describe('MeterBar', () => {
  it('renders numeric value + textual label alongside the bar and ARIA meter attributes', () => {
    render(
      <MeterBar
        value={48}
        statusLabel="alerta"
        tone="warning"
        ariaLabel="Confiança da diretoria"
      />,
    );

    const meter = screen.getByRole('meter', { name: 'Confiança da diretoria' });
    expect(meter).toHaveAttribute('aria-valuenow', '48');
    expect(meter).toHaveAttribute('aria-valuemin', '0');
    expect(meter).toHaveAttribute('aria-valuemax', '100');
    expect(meter).toHaveAttribute('aria-valuetext', '48 · alerta');
    expect(meter).toHaveAttribute('data-tone', 'warning');
    expect(screen.getByText('48 · alerta')).toBeVisible();
  });

  it('clamps out-of-range and non-finite values to 0..100', () => {
    const { rerender } = render(
      <MeterBar value={145} statusLabel="máximo" tone="success" ariaLabel="Moral" />,
    );
    expect(screen.getByRole('meter')).toHaveAttribute('aria-valuenow', '100');
    expect(screen.getByText('100 · máximo')).toBeVisible();

    rerender(<MeterBar value={-12} statusLabel="crítico" tone="danger" ariaLabel="Moral" />);
    expect(screen.getByRole('meter')).toHaveAttribute('aria-valuenow', '0');
    expect(screen.getByText('0 · crítico')).toBeVisible();

    rerender(<MeterBar value={Number.NaN} statusLabel="indefinido" tone="info" ariaLabel="Moral" />);
    expect(screen.getByRole('meter')).toHaveAttribute('aria-valuenow', '0');
    expect(screen.getByText('0 · indefinido')).toBeVisible();
  });
});

describe('ConfirmDialog', () => {
  function DialogHarness({
    onConfirm = vi.fn(),
  }: {
    onConfirm?: () => void | Promise<void>;
  }) {
    const [open, setOpen] = useState(false);
    const [summary, setSummary] = useState('Multa rescisória de R$ 250.000 e queda na confiança.');
    return (
      <div>
        <button type="button" onClick={() => setOpen(true)}>
          Pedir demissão
        </button>
        <button type="button" onClick={() => setSummary('Resumo atualizado sem piscar.')}>
          Atualizar resumo
        </button>
        <ConfirmDialog
          open={open}
          title="Confirmar demissão"
          description="Você deixará o comando do clube imediatamente."
          effectSummary={summary}
          tone="danger"
          confirmLabel="Sim, pedir demissão"
          onConfirm={onConfirm}
          onCancel={() => setOpen(false)}
        />
      </div>
    );
  }

  it('traps focus while open, shows effect summary, and restores focus to trigger on Escape', () => {
    render(<DialogHarness />);

    const trigger = screen.getByRole('button', { name: 'Pedir demissão' });
    trigger.focus();
    fireEvent.click(trigger);

    const dialog = screen.getByRole('dialog', { name: 'Confirmar demissão' });
    expect(dialog).toHaveAttribute('aria-modal', 'true');
    expect(screen.getByTestId('confirm-dialog-effect')).toHaveTextContent(
      'Multa rescisória de R$ 250.000 e queda na confiança.',
    );

    const cancelBtn = screen.getByTestId('confirm-dialog-cancel');
    const confirmBtn = screen.getByTestId('confirm-dialog-confirm');

    expect(cancelBtn).toHaveFocus();

    // Shift+Tab on first focusable wraps to last
    fireEvent.keyDown(document, { key: 'Tab', shiftKey: true });
    expect(confirmBtn).toHaveFocus();

    // Tab on last focusable wraps back to first
    fireEvent.keyDown(document, { key: 'Tab' });
    expect(cancelBtn).toHaveFocus();

    // Escape closes dialog and restores focus to original trigger
    fireEvent.keyDown(dialog, { key: 'Escape' });
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    expect(trigger).toHaveFocus();
  });

  it('blocks double confirm, Escape, backdrop click, and keeps Tab trapped while async onConfirm is pending', async () => {
    let resolveConfirm: (() => void) | undefined;
    const pendingConfirm = vi.fn(
      () =>
        new Promise<void>((resolve) => {
          resolveConfirm = resolve;
        }),
    );
    const onCancel = vi.fn();

    render(
      <ConfirmDialog
        open
        title="Confirmar multa"
        effectSummary="Multa de R$ 100.000"
        onConfirm={pendingConfirm}
        onCancel={onCancel}
      />,
    );

    const dialog = screen.getByTestId('confirm-dialog');
    const backdrop = screen.getByTestId('confirm-dialog-backdrop');
    const confirmBtn = screen.getByTestId('confirm-dialog-confirm');
    const cancelBtn = screen.getByTestId('confirm-dialog-cancel');

    // Synchronous double click in same tick only fires once
    fireEvent.click(confirmBtn);
    fireEvent.click(confirmBtn);
    expect(pendingConfirm).toHaveBeenCalledTimes(1);
    expect(confirmBtn).toBeDisabled();
    expect(cancelBtn).toBeDisabled();

    // Escape and backdrop click are blocked while submitting
    fireEvent.keyDown(dialog, { key: 'Escape' });
    fireEvent.click(backdrop);
    expect(onCancel).not.toHaveBeenCalled();

    // Tab while all buttons are disabled keeps focus on dialog container
    fireEvent.keyDown(document, { key: 'Tab' });
    expect(dialog).toHaveFocus();

    await act(async () => {
      resolveConfirm?.();
    });
    await waitFor(() => {
      expect(confirmBtn).not.toBeDisabled();
    });
  });

  it('shows inline error when async onConfirm rejects and keeps dialog open', async () => {
    const rejectingConfirm = vi.fn().mockRejectedValue(new Error('Saldo insuficiente para multa.'));
    render(<DialogHarness onConfirm={rejectingConfirm} />);

    fireEvent.click(screen.getByRole('button', { name: 'Pedir demissão' }));
    fireEvent.click(screen.getByTestId('confirm-dialog-confirm'));

    const alert = await screen.findByRole('alert');
    expect(alert).toHaveTextContent('Saldo insuficiente para multa.');
    expect(screen.getByRole('dialog')).toBeInTheDocument();
    expect(rejectingConfirm).toHaveBeenCalledTimes(1);
  });

  it('reuses the same dialog DOM node when content updates while open', () => {
    const { rerender } = render(
      <ConfirmDialog
        open
        title="Confirmar"
        effectSummary="Efeito inicial"
        onConfirm={vi.fn()}
        onCancel={vi.fn()}
      />,
    );
    const firstDialogNode = screen.getByTestId('confirm-dialog');

    rerender(
      <ConfirmDialog
        open
        title="Confirmar"
        effectSummary="Efeito atualizado"
        onConfirm={vi.fn()}
        onCancel={vi.fn()}
      />,
    );
    expect(screen.getByTestId('confirm-dialog')).toBe(firstDialogNode);
    expect(screen.getByTestId('confirm-dialog-effect')).toHaveTextContent('Efeito atualizado');
  });
});

describe('ConfirmDialog (Esc, backdrop)', () => {
  it('Esc fecha com o foco no body; durante a submissao nao fecha', async () => {
    let resolveConfirm: (() => void) | undefined;
    const onCancel = vi.fn();
    render(
      <ConfirmDialog
        open
        title="Confirmar"
        effectSummary="Efeito"
        onConfirm={() =>
          new Promise<void>((resolve) => {
            resolveConfirm = resolve;
          })
        }
        onCancel={onCancel}
      />,
    );

    // foco no body (ex.: botao desabilitado apos clique/rejeicao)
    // Esc disparado no body (fora do dialog), como com o foco perdido
    fireEvent.keyDown(document.body, { key: 'Escape' });
    expect(onCancel).toHaveBeenCalledTimes(1);

    fireEvent.click(screen.getByTestId('confirm-dialog-confirm'));
    fireEvent.keyDown(document.body, { key: 'Escape' });
    expect(onCancel).toHaveBeenCalledTimes(1);

    await act(async () => {
      resolveConfirm?.();
    });
  });

  it('backdrop ocioso chama onCancel 1x; clique interno e closeOnBackdrop=false nao chamam', () => {
    const onCancel = vi.fn();
    const { rerender } = render(
      <ConfirmDialog open title="T" effectSummary="E" onConfirm={vi.fn()} onCancel={onCancel} />,
    );
    fireEvent.click(screen.getByTestId('confirm-dialog'));
    expect(onCancel).not.toHaveBeenCalled();
    fireEvent.click(screen.getByTestId('confirm-dialog-backdrop'));
    expect(onCancel).toHaveBeenCalledTimes(1);

    rerender(
      <ConfirmDialog
        open
        title="T"
        effectSummary="E"
        closeOnBackdrop={false}
        onConfirm={vi.fn()}
        onCancel={onCancel}
      />,
    );
    fireEvent.click(screen.getByTestId('confirm-dialog-backdrop'));
    expect(onCancel).toHaveBeenCalledTimes(1);
  });
});

describe('ProgressModal (Esc, foco, clamp)', () => {
  it('Esc com foco no body cancela quando ocioso e nao durante o cancelamento', async () => {
    let resolveCancel: (() => void) | undefined;
    const onCancel = vi.fn(
      () =>
        new Promise<void>((resolve) => {
          resolveCancel = resolve;
        }),
    );
    render(<ProgressModal open title="P" statusText="S" cancellable onCancel={onCancel} />);

    fireEvent.click(screen.getByTestId('progress-modal-cancel'));
    expect(onCancel).toHaveBeenCalledTimes(1);
    // Esc disparado no body (fora do dialog), como com o foco perdido
    fireEvent.keyDown(document.body, { key: 'Escape' });
    expect(onCancel).toHaveBeenCalledTimes(1);

    await act(async () => {
      resolveCancel?.();
    });
    await waitFor(() => {
      expect(screen.getByTestId('progress-modal-cancel')).not.toBeDisabled();
    });
    fireEvent.keyDown(document.body, { key: 'Escape' });
    expect(onCancel).toHaveBeenCalledTimes(2);
  });

  it('progress=140 vira 100 (aria-valuenow e texto)', () => {
    render(<ProgressModal open title="P" statusText="S" progress={140} />);
    expect(screen.getByRole('progressbar')).toHaveAttribute('aria-valuenow', '100');
    expect(screen.getByTestId('progress-modal-value')).toHaveTextContent('100%');
  });

  it('sem cancelar: contêiner recebe foco, Tab mantem o foco e o foco volta ao gatilho ao desmontar', () => {
    function Harness() {
      const [open, setOpen] = useState(false);
      return (
        <div>
          <button type="button" onClick={() => setOpen(true)}>
            Gatilho
          </button>
          <button type="button" onClick={() => setOpen(false)}>
            Terminar
          </button>
          <ProgressModal open={open} title="P" statusText="S" />
        </div>
      );
    }
    render(<Harness />);
    const trigger = screen.getByRole('button', { name: 'Gatilho' });
    trigger.focus();
    fireEvent.click(trigger);

    const dialog = screen.getByTestId('progress-modal');
    expect(dialog).toHaveFocus();
    fireEvent.keyDown(document, { key: 'Tab' });
    expect(dialog).toHaveFocus();
    fireEvent.keyDown(document, { key: 'Tab', shiftKey: true });
    expect(dialog).toHaveFocus();

    fireEvent.click(screen.getByRole('button', { name: 'Terminar', hidden: true }));
    expect(screen.queryByTestId('progress-modal')).not.toBeInTheDocument();
    expect(trigger).toHaveFocus();
  });
});

describe('ProgressModal', () => {
  it('shows progress, cancels via button or Escape, and prevents double cancel when cancelling', async () => {
    let resolveCancel: (() => void) | undefined;
    const onCancel = vi.fn(
      () =>
        new Promise<void>((resolve) => {
          resolveCancel = resolve;
        }),
    );

    render(
      <ProgressModal
        open
        title="Avançando calendário"
        statusText="Simulando rodada 4..."
        progress={40}
        progressLabel="Dia 4 de 10"
        cancellable
        onCancel={onCancel}
      />,
    );

    const dialog = screen.getByRole('dialog', { name: 'Avançando calendário' });
    const bar = screen.getByRole('progressbar', { name: 'Avançando calendário' });
    expect(bar).toHaveAttribute('aria-valuenow', '40');
    expect(bar).toHaveAttribute('aria-valuetext', 'Dia 4 de 10');
    expect(screen.getByTestId('progress-modal-status')).toHaveTextContent('Simulando rodada 4...');

    const cancelBtn = screen.getByTestId('progress-modal-cancel');
    fireEvent.click(cancelBtn);

    expect(onCancel).toHaveBeenCalledTimes(1);
    expect(cancelBtn).toBeDisabled();
    expect(cancelBtn).toHaveTextContent('Cancelando...');

    // Double click and Escape are ignored while cancelling
    fireEvent.click(cancelBtn);
    fireEvent.keyDown(dialog, { key: 'Escape' });
    expect(onCancel).toHaveBeenCalledTimes(1);

    await act(async () => {
      resolveCancel?.();
    });

    await waitFor(() => {
      expect(cancelBtn).not.toBeDisabled();
    });

    // Escape triggers cancel when idle
    fireEvent.keyDown(dialog, { key: 'Escape' });
    expect(onCancel).toHaveBeenCalledTimes(2);
  });

  it('reuses container across progress updates and supports external cancelling state', () => {
    const onCancel = vi.fn();
    const { rerender } = render(
      <ProgressModal
        open
        title="Processando"
        statusText="Dia 1"
        progress={10}
        onCancel={onCancel}
      />,
    );
    const dialogNode = screen.getByTestId('progress-modal');

    rerender(
      <ProgressModal
        open
        title="Processando"
        statusText="Dia 5"
        progress={50}
        cancelling
        onCancel={onCancel}
      />,
    );

    expect(screen.getByTestId('progress-modal')).toBe(dialogNode);
    expect(screen.getByRole('progressbar')).toHaveAttribute('aria-valuenow', '50');
    expect(screen.getByTestId('progress-modal-cancel')).toBeDisabled();
  });

  it('omits cancel button when not cancellable and supports indeterminate progress', () => {
    render(
      <ProgressModal
        open
        title="Carregando save"
        statusText="Validando integridade..."
      />,
    );
    const bar = screen.getByRole('progressbar', { name: 'Carregando save' });
    expect(bar).not.toHaveAttribute('aria-valuenow');
    expect(screen.queryByTestId('progress-modal-cancel')).not.toBeInTheDocument();
  });

  it('displays inline alert when async onCancel rejects', async () => {
    const rejectingCancel = vi.fn().mockRejectedValue(new Error('Falha ao interromper simulação.'));
    render(
      <ProgressModal
        open
        title="Avançando"
        statusText="Dia 2"
        progress={20}
        onCancel={rejectingCancel}
      />,
    );

    fireEvent.click(screen.getByTestId('progress-modal-cancel'));
    const alert = await screen.findByRole('alert');
    expect(alert).toHaveTextContent('Falha ao interromper simulação.');
    expect(screen.getByTestId('progress-modal-cancel')).not.toBeDisabled();
  });
});

describe('ToastBanner', () => {
  it('uses polite status for info/success and assertive alert for danger', () => {
    const { rerender } = render(
      <ToastBanner tone="success" title="Salvo" message="Jogo salvo com sucesso." />,
    );
    const status = screen.getByRole('status');
    expect(status).toHaveAttribute('aria-live', 'polite');
    expect(status).toHaveTextContent('Jogo salvo com sucesso.');

    rerender(
      <ToastBanner tone="danger" message="Falha ao salvar o arquivo." />,
    );
    const alert = screen.getByRole('alert');
    expect(alert).toHaveAttribute('aria-live', 'assertive');
    expect(alert).toHaveTextContent('Falha ao salvar o arquivo.');
  });

  it('renders regressive progress bar with tone class and auto-dismisses after durationMs', () => {
    vi.useFakeTimers();
    const onDismiss = vi.fn();

    render(
      <ToastBanner
        variant="toast"
        tone="warning"
        message="Calendário avançado."
        durationMs={3000}
        onDismiss={onDismiss}
      />,
    );

    const progress = screen.getByTestId('toast-banner-progress');
    expect(progress).toHaveClass('uaifoot-toast-progress-warning');
    expect(onDismiss).not.toHaveBeenCalled();

    act(() => {
      vi.advanceTimersByTime(3000);
    });
    expect(onDismiss).toHaveBeenCalledTimes(1);
  });

  it('clears timeout on unmount, ignores Infinity durationMs, and supports manual action and dismiss', () => {
    vi.useFakeTimers();
    const onDismiss = vi.fn();
    const onAction = vi.fn();

    const { unmount } = render(
      <ToastBanner
        variant="toast"
        tone="info"
        message="Auto-save concluído."
        durationMs={2000}
        action={{ label: 'Ver', onClick: onAction }}
        onDismiss={onDismiss}
      />,
    );

    fireEvent.click(screen.getByRole('button', { name: 'Ver' }));
    expect(onAction).toHaveBeenCalledTimes(1);

    unmount();
    act(() => {
      vi.advanceTimersByTime(5000);
    });
    expect(onDismiss).not.toHaveBeenCalled();

    // Infinity durationMs does not schedule auto-dismiss or render progress bar
    render(
      <ToastBanner
        variant="toast"
        tone="info"
        message="Persistente"
        durationMs={Number.POSITIVE_INFINITY}
        onDismiss={onDismiss}
      />,
    );
    expect(screen.queryByTestId('toast-banner-progress')).not.toBeInTheDocument();
    act(() => {
      vi.advanceTimersByTime(10_000);
    });
    expect(onDismiss).not.toHaveBeenCalled();

    fireEvent.click(screen.getByRole('button', { name: 'Fechar aviso' }));
    expect(onDismiss).toHaveBeenCalledTimes(1);
  });
});

describe('ToastBanner (pausa)', () => {
  it('pausa com mouseenter/focusin e retoma com o tempo restante', () => {
    vi.useFakeTimers();
    const onDismiss = vi.fn();
    render(<ToastBanner message="Oi" durationMs={3000} onDismiss={onDismiss} />);
    const toast = screen.getByRole('status');

    act(() => {
      vi.advanceTimersByTime(1000);
    });
    fireEvent.mouseEnter(toast);
    act(() => {
      vi.advanceTimersByTime(10_000);
    });
    expect(onDismiss).not.toHaveBeenCalled();

    fireEvent.mouseLeave(toast);
    act(() => {
      vi.advanceTimersByTime(1999);
    });
    expect(onDismiss).not.toHaveBeenCalled();
    act(() => {
      vi.advanceTimersByTime(1);
    });
    expect(onDismiss).toHaveBeenCalledTimes(1);
  });

  it('pausa com foco dentro e retoma ao sair do foco', () => {
    vi.useFakeTimers();
    const onDismiss = vi.fn();
    render(<ToastBanner message="Oi" durationMs={2000} onDismiss={onDismiss} />);
    const btn = screen.getByRole('button');

    fireEvent.focus(btn);
    act(() => {
      vi.advanceTimersByTime(5000);
    });
    expect(onDismiss).not.toHaveBeenCalled();
    fireEvent.blur(btn);
    act(() => {
      vi.advanceTimersByTime(2000);
    });
    expect(onDismiss).toHaveBeenCalledTimes(1);
  });
});

describe('EmptyState', () => {
  it('explains why the state is empty without live region around interactive button', () => {
    const onAction = vi.fn();
    render(
      <EmptyState
        title="Nenhuma mensagem urgente"
        reason="Todas as pendências da diretoria e do elenco já foram respondidas hoje."
        nextStep="Você pode avançar o calendário para o próximo dia."
        action={{ label: 'Avançar 1 dia', onClick: onAction }}
      />,
    );

    const section = screen.getByTestId('empty-state');
    expect(section).not.toHaveAttribute('role', 'status');
    expect(section).not.toHaveAttribute('aria-live');
    expect(section).toHaveAccessibleName('Nenhuma mensagem urgente');

    expect(screen.getByText('Nenhuma mensagem urgente')).toBeVisible();
    expect(
      screen.getByText('Todas as pendências da diretoria e do elenco já foram respondidas hoje.'),
    ).toBeVisible();
    expect(
      screen.getByText('Você pode avançar o calendário para o próximo dia.'),
    ).toBeVisible();

    fireEvent.click(screen.getByRole('button', { name: 'Avançar 1 dia' }));
    expect(onAction).toHaveBeenCalledTimes(1);
  });
});

describe('AttributeTooltip', () => {
  it('opens on hover and keyboard focus, links aria-describedby, omits aria-expanded, and closes on Escape even on hover alone', () => {
    render(
      <AttributeTooltip
        label="Tática"
        value={14}
        description="Influencia a leitura de jogo e ajustes durante a partida."
      />,
    );

    const trigger = screen.getByRole('button', { name: /Tática/ });
    expect(screen.queryByRole('tooltip')).not.toBeInTheDocument();
    expect(trigger).not.toHaveAttribute('aria-describedby');
    expect(trigger).not.toHaveAttribute('aria-expanded');

    // Keyboard focus opens tooltip
    fireEvent.focus(trigger);
    const tooltipOnFocus = screen.getByRole('tooltip');
    expect(tooltipOnFocus).toHaveTextContent(
      'Influencia a leitura de jogo e ajustes durante a partida.',
    );
    expect(trigger).toHaveAttribute('aria-describedby', tooltipOnFocus.id);

    // Escape closes tooltip while focused
    fireEvent.keyDown(window, { key: 'Escape' });
    expect(screen.queryByRole('tooltip')).not.toBeInTheDocument();

    // Blur resets state, hover opens tooltip without focus
    fireEvent.blur(trigger);
    fireEvent.mouseEnter(trigger.parentElement!);
    expect(screen.getByRole('tooltip')).toBeVisible();

    // Escape closes tooltip opened only via hover
    fireEvent.keyDown(window, { key: 'Escape' });
    expect(screen.queryByRole('tooltip')).not.toBeInTheDocument();

    fireEvent.mouseLeave(trigger.parentElement!);
    fireEvent.mouseEnter(trigger.parentElement!);
    expect(screen.getByRole('tooltip')).toBeVisible();
  });
});

describe('AttributeTooltip dentro de modal', () => {
  it('Esc fecha so o tooltip, nao o modal', () => {
    const onCancel = vi.fn();
    render(
      <ConfirmDialog
        open
        title="T"
        effectSummary={<AttributeTooltip label="Tática" description="Descrição" />}
        onConfirm={vi.fn()}
        onCancel={onCancel}
      />,
    );
    const trigger = screen.getByRole('button', { name: /Tática/ });
    fireEvent.focus(trigger);
    expect(screen.getByRole('tooltip')).toBeInTheDocument();

    fireEvent.keyDown(trigger, { key: 'Escape' });
    expect(screen.queryByRole('tooltip')).not.toBeInTheDocument();
    expect(onCancel).not.toHaveBeenCalled();

    // sem tooltip, o Esc seguinte fecha o modal
    fireEvent.keyDown(trigger, { key: 'Escape' });
    expect(onCancel).toHaveBeenCalledTimes(1);
  });
});

describe('TutorialCoachmark', () => {
  it('does not render when disabled via settings', () => {
    render(
      <TutorialCoachmark
        enabled={false}
        title="Dica de início"
        description="Use Espaço para avançar o calendário."
      />,
    );
    expect(screen.queryByTestId('tutorial-coachmark')).not.toBeInTheDocument();
  });

  it('renders when enabled and delegates disabling to callback instead of localStorage', async () => {
    const onDismiss = vi.fn();
    const onDisableTutorial = vi.fn().mockResolvedValue(undefined);
    const setItemSpy = vi.spyOn(Storage.prototype, 'setItem');

    render(
      <TutorialCoachmark
        enabled
        stepLabel="Dica 1 de 3"
        title="Acompanhe a Caixa de entrada"
        description="Propostas e avisos urgentes aparecem aqui."
        onDismiss={onDismiss}
        onDisableTutorial={onDisableTutorial}
      />,
    );

    expect(screen.getByTestId('tutorial-coachmark')).toBeVisible();
    expect(screen.getByText('Dica 1 de 3')).toBeVisible();

    fireEvent.click(screen.getByRole('button', { name: 'Entendi' }));
    expect(onDismiss).toHaveBeenCalledTimes(1);

    fireEvent.click(screen.getByRole('button', { name: 'Desligar dicas' }));
    await waitFor(() => {
      expect(onDisableTutorial).toHaveBeenCalledTimes(1);
    });
    expect(setItemSpy).not.toHaveBeenCalled();
    setItemSpy.mockRestore();
  });

  it('shows pending label while saving and inline alert when onDisableTutorial rejects', async () => {
    let rejectDisable: ((reason?: unknown) => void) | undefined;
    const onDisableTutorial = vi.fn(
      () =>
        new Promise<void>((_, reject) => {
          rejectDisable = reject;
        }),
    );

    render(
      <TutorialCoachmark
        enabled
        title="Dica"
        description="Descrição"
        onDismiss={vi.fn()}
        onDisableTutorial={onDisableTutorial}
      />,
    );

    const disableBtn = screen.getByRole('button', { name: 'Desligar dicas' });
    fireEvent.click(disableBtn);

    expect(disableBtn).toBeDisabled();
    expect(disableBtn).toHaveTextContent('Salvando preferência...');

    await act(async () => {
      rejectDisable?.(new Error('Falha ao gravar configuração.'));
    });

    const alert = await screen.findByRole('alert');
    expect(alert).toHaveTextContent('Falha ao gravar configuração.');
    expect(disableBtn).not.toBeDisabled();
  });
});
