//! O ao vivo que nao e o campo: a fila de trocas e a gaveta "Editar time"
//! (G3, telas 37, 38 e 49), a faixa de avisos sob o placar (G2, telas 39,
//! 39b e 75b) e as pausas que esperam o tecnico: lesao (34), penalti a favor
//! (35) e expulsao (36). O desenho fica em `screens/ao_vivo.rs`.

use bevy::prelude::*;
use uaifoot_engine::dto::{
    LiveAlertDto, LiveAlertKindDto, LiveCommandDto, LiveSubstitutionsDto, LiveTeamDto,
    MatchLiveDto, PlayStyleDto, PostureDto, ReorganizeKindDto, SuggestionReasonDto, UserCommandDto,
};

use crate::career::Shown;
use crate::{Action, Game, ui};

/// Segundos que cada aviso fica na faixa (decisao 3 de 16/12/2026).
pub const ALERT_SECS: f32 = 6.0;
/// Segundos da pausa curta do penalti a favor (tela 35).
pub const PENALTY_SECS: f32 = 5.0;
/// Segundos entre as cobrancas da disputa depois do "Cobrar" (tela 74: "cada
/// cobranca espera 2 s"), o ritmo de quem acompanha.
pub const KICK_SECS: f32 = 2.0;

/// O que o tecnico faz na gaveta, na faixa e nas pausas.
#[derive(Clone, Debug)]
pub enum Edit {
    /// Poe a troca (sai, entra) na fila; entra na proxima bola parada.
    Enqueue(u32, u32),
    /// Tira da fila a troca de quem sai.
    Unqueue(u32),
    /// Dois titulares trocam de vaga (no campo da gaveta, um clique em cada);
    /// nao gasta troca nem janela.
    Swap(u32, u32),
    /// Achado 6 de 17/12/2026: o titular escolhido vai para a vaga vazia
    /// (`col`, `row`) que o expulso deixou; a dele fica vazia.
    OcuparVaga(u32, u8, u8),
    /// Aba da gaveta: 0 Substituicoes, 1 Tatica.
    Tab(u8),
    DraftFormation(String),
    DraftPosture(PostureDto),
    DraftStyle(PlayStyleDto),
    /// Aplica o rascunho da aba Tatica.
    ApplyDraft,
    /// Volta o rascunho ao que esta em campo.
    ResetDraft,
    /// Fecha o aviso da faixa.
    AlertClose,
    /// Abre ou fecha a fila de avisos (Tab).
    AlertList,
    /// "Trocar" do aviso: abre a gaveta com quem sai escolhido.
    AlertSwap(u32),
    PenaltyPick(u32),
    /// "Esperar": a contagem do penalti para.
    PenaltyHold,
    /// "Cobrar": vale o batedor marcado e o jogo segue.
    PenaltyKick,
    RedPick(usize),
    RedApply,
    /// "Decidir depois": fecha a expulsao e o jogo segue como esta.
    RedLater,
    /// "Abrir tatica" da expulsao e "Ajustar tatica" do gol: a gaveta abre
    /// na aba Tatica, com o jogo parado.
    OpenTactic,
    /// "Decidir depois (fica com 10)" da lesao: sai sem reposicao.
    InjuryLater(u32),
    /// Disputa (tela 74): "Cobrar" bate a proxima agora e liga o ritmo.
    ShootoutKick,
    /// "Pular para o fim": as cobrancas que faltam de uma vez.
    ShootoutSkip,
    /// Sobe (`true`) ou desce o batedor na ordem, antes da 1a cobranca.
    ShootoutMove(u32, bool),
    /// "Ver pos-jogo": fecha a disputa encerrada.
    ShootoutEnd,
    /// A aba do painel de baixo no compacto e no celular (telas 55 e 64).
    Panel(u8),
    /// FU3: abre ou fecha o menu "⋯" do placar (velocidades e "Pular") no
    /// compacto e no celular.
    Mais,
    /// 14B: abre ou fecha a classificacao ao vivo inteira (compacto e celular).
    Tabela,
}

/// Um aviso na faixa: a etiqueta da classe, a cor, o texto e, se houver, o
/// titular que "Trocar" tira (com o reserva do auxiliar).
#[derive(Clone, Debug)]
pub struct Alert {
    pub tag: &'static str,
    pub color: Color,
    pub title: String,
    pub detail: String,
    pub swap: Option<(u32, Option<u32>)>,
}

/// A tatica em rascunho na aba Tatica: formacao, postura e estilos.
#[derive(Clone, Debug, PartialEq)]
pub struct Draft {
    pub formation: String,
    pub posture: PostureDto,
    pub styles: Vec<PlayStyleDto>,
}

/// O penalti a favor esperando o batedor.
#[derive(Clone, Copy, Debug)]
pub struct Penalty {
    pub pick: u32,
    pub left: f32,
    pub hold: bool,
}

/// A disputa de penaltis aberta na tela 74 (4.3, itens 5 e 6).
#[derive(Clone, Debug, Default)]
pub struct Disputa {
    /// As cobrancas andam sozinhas, uma a cada [`KICK_SECS`]. A entrada na
    /// disputa nunca anda: ela so comeca com o "Cobrar" do usuario.
    pub auto: bool,
    /// Segundos ate a proxima cobranca, com `auto`.
    pub left: f32,
    /// O dia fechou com a ultima cobranca: o modal fica com o resultado ate
    /// "Ver pos-jogo", com a transicao do dia guardada.
    pub done: Option<Option<uaifoot_engine::dto::AdvanceTransitionDto>>,
}

/// O que a proxima cobranca decide, para quem bate: o gol classifica, o
/// erro elimina, ou nada se decide nela.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stake {
    GolVence,
    PrecisaMarcar,
    Aberta,
}

/// O peso da proxima cobranca do lado que bate. `own` e `other` sao
/// `(cobrancas feitas, gols)` de quem bate e do outro; `series` e a serie
/// inicial (5). Depois dela, cada rodada e uma cobranca de cada lado: as
/// rodadas que faltam vao ate a de quem bate agora.
pub fn stake(own: (u8, u8), other: (u8, u8), series: u8) -> Stake {
    let rounds = u16::from(series).max(u16::from(own.0) + 1);
    let left_own = rounds - u16::from(own.0);
    let left_other = rounds.saturating_sub(u16::from(other.0));
    let (gols, deles) = (u16::from(own.1), u16::from(other.1));
    if gols + 1 > deles + left_other {
        Stake::GolVence
    } else if gols + left_own - 1 < deles {
        Stake::PrecisaMarcar
    } else {
        Stake::Aberta
    }
}

/// O estado da tela que vive so no host.
#[derive(Default)]
pub struct Estado {
    pub tab: u8,
    pub draft: Option<Draft>,
    /// A fila de avisos; o primeiro esta na faixa.
    pub alerts: Vec<Alert>,
    pub alert_left: f32,
    /// As chaves ja enfileiradas: cada aviso aparece uma vez.
    pub seen: Vec<String>,
    /// A fila de avisos aberta (Tab).
    pub list: bool,
    pub penalty: Option<Penalty>,
    /// A expulsao aberta no modal: o `seq` do lance e a opcao marcada.
    pub red: Option<(u32, usize)>,
    /// A disputa de penaltis (tela 74).
    pub shootout: Option<Disputa>,
    /// A aba do painel de baixo no compacto e no celular: 0 lances, 1 jogos
    /// agora, 2 classificacao, 3 estatisticas.
    pub panel: u8,
    /// FU3: o menu "⋯" do placar aberto (compacto e celular).
    pub mais: bool,
    /// FU3: quanto a barra de postura do celular rolou para o lado (px
    /// logicos); a tela e remontada a cada minuto e a posicao volta daqui.
    pub postura_x: f32,
    /// FU3 (tela 74b): o ultimo batedor movido com ▲▼, que fica em destaque.
    pub movido: Option<u32>,
    /// 14B: a classificacao ao vivo inteira aberta num modal.
    pub tabela: bool,
}

impl Estado {
    /// O jogo espera uma decisao num modal desta tela.
    pub fn holds(&self) -> bool {
        self.penalty.is_some() || self.red.is_some() || self.shootout.is_some()
    }

    fn push(&mut self, key: String, a: Alert) {
        if self.seen.contains(&key) {
            return;
        }
        self.seen.push(key);
        if self.alerts.is_empty() {
            self.alert_left = ALERT_SECS;
        }
        self.alerts.push(a);
    }
}

/// O texto de um aviso do motor (a frase e da UI, AD-6).
fn alert_of(a: &LiveAlertDto) -> Alert {
    let name = a.player_name.clone().unwrap_or_default();
    let who = match &a.pos {
        Some(pos) => format!("{name} ({})", crate::i18n::td(pos)),
        None => name,
    };
    let swap = a
        .can_swap
        .then(|| a.player_id.map(|id| (id, None)))
        .flatten();
    match a.kind {
        LiveAlertKindDto::Physical => Alert {
            tag: tr!("FÍSICO"),
            color: ui::WARN(),
            title: trf!("{} cansado · condição {}%", who, a.condition.unwrap_or(0)),
            detail: tr!("rende menos e corre risco de lesão").into(),
            swap,
        },
        LiveAlertKindDto::Booked => Alert {
            tag: tr!("AMARELO"),
            color: ui::WARN(),
            title: trf!("{} · {}º amarelo", who, a.yellows.unwrap_or(1)),
            detail: if a.suspended_next {
                tr!("fora do próximo jogo").into()
            } else {
                tr!("pendurado: o segundo expulsa").into()
            },
            swap,
        },
        LiveAlertKindDto::Knock => Alert {
            tag: tr!("LESÃO LEVE"),
            color: ui::DANGER(),
            title: trf!("{} sentiu", who),
            detail: tr!("pode seguir").into(),
            swap,
        },
        LiveAlertKindDto::OtherGoal => Alert {
            tag: tr!("GOL"),
            color: ui::INFO(),
            title: trf!(
                "Outro jogo: {} {} × {} {}",
                a.home_name.clone().unwrap_or_default(),
                a.home_goals.unwrap_or(0),
                a.away_goals.unwrap_or(0),
                a.away_name.clone().unwrap_or_default()
            ),
            detail: format!("{}'", a.minute),
            swap: None,
        },
    }
}

/// Passa a faixa e as pausas o que a rodada trouxe de novo: os avisos do
/// motor, as trocas novas do auxiliar, as decisoes do VAR, o gol sem pausa e
/// a expulsao do usuario (que abre o modal, se "Pausar a partida em" pede).
pub fn ingest(g: &mut Game, m: &MatchLiveDto, new: &[uaifoot_engine::dto::MatchEventDto]) {
    // a sugestao do auxiliar vem antes e cobre o aviso do mesmo atleta
    // (tela 39b: o "Trocar" ja monta a troca)
    if let Some(t) = &m.user_team {
        let name = |id: u32| {
            t.players
                .iter()
                .find(|x| x.player.id == id)
                .map_or_else(String::new, |x| x.player.name.clone())
        };
        for s in &t.suggestions {
            let (tag, color) = match s.reason {
                SuggestionReasonDto::Tired { .. } => (tr!("FÍSICO"), ui::WARN()),
                SuggestionReasonDto::Booked => (tr!("AMARELO"), ui::WARN()),
                _ => (tr!("AUXILIAR"), ui::ACCENT()),
            };
            let a = Alert {
                tag,
                color,
                title: format!("{}: {}", name(s.out), crate::screens::reason(s)),
                detail: trf!("Auxiliar: entra {}", name(s.inn)),
                swap: Some((s.out, Some(s.inn))),
            };
            g.live.ext.push(format!("sug:{}:{}", s.out, s.inn), a);
            for k in ["fisico", "amarelo"] {
                g.live.ext.seen.push(format!("{k}:{}", s.out));
            }
        }
    }
    for a in &m.alerts {
        g.live.ext.push(a.key.clone(), alert_of(a));
    }
    let user_side = usize::from(!m.user_match.home.is_user);
    let user_club = if user_side == 0 {
        &m.user_match.home.club.name
    } else {
        &m.user_match.away.club.name
    };
    for e in new {
        let who = e.player_name.clone().unwrap_or_default();
        match e.kind.as_str() {
            "decisaoRevisada" => {
                let a = Alert {
                    tag: tr!("VAR"),
                    color: ui::INFO(),
                    title: trf!("VAR revisou o lance de {}", who),
                    detail: e.minute.map(|x| format!("{x}'")).unwrap_or_default(),
                    swap: None,
                };
                g.live.ext.push(format!("var:{}", e.seq), a);
            }
            "golMarcado" | "golContraMarcado" if !g.prefs.pause_goal => {
                let title = if e.kind == "golContraMarcado" {
                    crate::screens::texto_gol_contra(m, e)
                } else {
                    trf!(
                        "Gol de {} ({})",
                        who,
                        e.club_name.clone().unwrap_or_default()
                    )
                };
                let a = Alert {
                    tag: tr!("GOL"),
                    color: ui::ACCENT(),
                    title,
                    detail: e.minute.map(|x| format!("{x}'")).unwrap_or_default(),
                    swap: None,
                };
                g.live.ext.push(format!("gol:{}", e.seq), a);
            }
            "cartaoVermelho" => {
                // a expulsao vai sempre para a faixa, dos dois lados: o
                // expulso nao some sem aviso (bug 3 de 16/12)
                let club = e.club_name.clone().unwrap_or_default();
                let a = Alert {
                    tag: tr!("EXPULSÃO"),
                    color: ui::DANGER(),
                    title: trf!("{} ({}) expulso", who, club),
                    detail: e.minute.map(|x| format!("{x}'")).unwrap_or_default(),
                    swap: None,
                };
                g.live.ext.push(format!("red:{}", e.seq), a);
                let open = m
                    .user_team
                    .as_ref()
                    .and_then(|t| t.sent_off.as_ref())
                    .filter(|s| s.seq == e.seq);
                if e.club_name.as_ref() == Some(user_club)
                    && g.prefs.pause_red
                    && let Some(s) = open
                {
                    let pick = s.options.iter().position(|o| o.suggested).unwrap_or(0);
                    g.live.ext.red = Some((s.seq, pick));
                    g.live.paused = true;
                }
            }
            _ => {}
        }
    }
}

/// O relogio da faixa e da pausa curta do penalti. Devolve `true` quando a
/// contagem do penalti acabou e o lance deve ser cobrado.
pub fn tick(g: &mut Game, dt: f32) -> bool {
    let e = &mut g.live.ext;
    if !e.list && !e.alerts.is_empty() {
        e.alert_left -= dt;
        if e.alert_left <= 0.0 {
            e.alerts.remove(0);
            e.alert_left = ALERT_SECS;
            g.dirty = true;
        }
    }
    if let Some(d) = &mut e.shootout
        && d.auto
        && d.done.is_none()
    {
        let antes = d.left.ceil();
        d.left -= dt;
        if d.left.ceil() != antes {
            g.dirty = true;
        }
        if d.left <= 0.0 {
            shootout_kick(g);
        }
        return false;
    }
    if let Some(p) = &mut e.penalty
        && !p.hold
    {
        let antes = p.left.ceil();
        p.left -= dt;
        if p.left.ceil() != antes {
            g.dirty = true;
        }
        return p.left <= 0.0;
    }
    false
}

/// Por que nao cabe mais troca agora, com o motivo real (bug 2 de 16/12: a
/// tela dizia so "sem trocas ou paradas" e mostrava "3/5" com as 3 janelas
/// gastas). `None`: cabe.
pub fn motivo_sem_troca(t: &LiveTeamDto) -> Option<String> {
    motivo(t.can_queue, &t.substitutions, t.queue.len())
}

fn motivo(can_queue: bool, s: &LiveSubstitutionsDto, fila: usize) -> Option<String> {
    if !can_queue {
        return Some(tr!("A bola ainda não rolou ou há uma lesão a responder").into());
    }
    if usize::from(s.used) + fila >= usize::from(s.max) {
        return Some(trf!(
            "As {} trocas já foram usadas (contando a fila)",
            s.max
        ));
    }
    // a fila entra numa janela so; com ela cheia, a janela ja esta contada
    if fila == 0 && !s.free_window && s.windows_used >= s.windows_max {
        return Some(trf!(
            "As {} paradas para trocar já foram usadas; só no intervalo ou na prorrogação",
            s.windows_max
        ));
    }
    None
}

fn live_cmd(g: &mut Game, command: LiveCommandDto, ok: &str) -> bool {
    let Some(c) = &mut g.career else { return false };
    // a recusa do motor vira o motivo real, com os numeros desta partida
    let motivo = c
        .live()
        .shown()
        .flatten()
        .and_then(|m| m.user_team)
        .and_then(|t| motivo_sem_troca(&t));
    let r = c.command(UserCommandDto::AoVivo { command }).map_err(|e| {
        if e.starts_with("substituicao.limite_atingido") {
            motivo.clone().unwrap_or(e)
        } else {
            e
        }
    });
    let feito = r.is_ok();
    g.done(r, ok);
    feito
}

/// O rascunho da aba Tatica a partir do que esta em campo.
pub fn draft_now(g: &Game) -> Option<Draft> {
    let m = g.career.as_ref()?.live().shown().flatten()?;
    let t = m.user_team?;
    Some(Draft {
        formation: t.formation_id,
        posture: t.posture,
        styles: t.styles,
    })
}

/// Os comandos que levam o que esta em campo ao `draft`.
pub fn draft_changes(now: &Draft, draft: &Draft) -> Vec<LiveCommandDto> {
    let mut out = Vec::new();
    if draft.formation != now.formation {
        out.push(LiveCommandDto::Formacao {
            formation_id: draft.formation.clone(),
        });
    }
    if draft.posture != now.posture {
        out.push(LiveCommandDto::Postura {
            posture: draft.posture,
        });
    }
    if draft.styles != now.styles {
        out.push(LiveCommandDto::Estilos {
            styles: draft.styles.clone(),
        });
    }
    out
}

/// Executa uma acao desta tela.
pub fn act(g: &mut Game, e: Edit) {
    match e {
        Edit::Enqueue(out_id, in_id) => {
            let command = LiveCommandDto::EnfileirarTroca { out_id, in_id };
            if live_cmd(
                g,
                command,
                tr!("Troca na fila: entra na próxima bola parada."),
            ) {
                // a gaveta fica aberta para a proxima troca
                if g.live.subs.is_some() {
                    g.live.subs = Some(None);
                }
                g.toast_action = Some((tr!("Desfazer"), Action::Ao(Edit::Unqueue(out_id))));
            }
        }
        Edit::Swap(a_id, b_id) => {
            let command = LiveCommandDto::TrocarPosicoes { a_id, b_id };
            if live_cmd(g, command, tr!("Posições trocadas.")) && g.live.subs.is_some() {
                g.live.subs = Some(None);
            }
        }
        Edit::OcuparVaga(player_id, col, row) => {
            let command = LiveCommandDto::OcuparVaga {
                player_id,
                cell: uaifoot_engine::dto::GridCellDto { col, row },
            };
            let t = tr!("Vaga ocupada: a formação foi remontada.");
            if live_cmd(g, command, t) && g.live.subs.is_some() {
                g.live.subs = Some(None);
            }
        }
        Edit::Unqueue(out_id) => {
            let command = LiveCommandDto::DesfazerTroca { out_id };
            live_cmd(g, command, tr!("Troca tirada da fila."));
        }
        Edit::Tab(t) => {
            g.live.ext.tab = t;
            if t == 1 && g.live.ext.draft.is_none() {
                g.live.ext.draft = draft_now(g);
            }
        }
        Edit::DraftFormation(f) => edit_draft(g, |d| d.formation = f),
        Edit::DraftPosture(p) => edit_draft(g, |d| d.posture = p),
        Edit::DraftStyle(s) => edit_draft(g, |d| {
            if let Some(i) = d.styles.iter().position(|x| *x == s) {
                d.styles.remove(i);
            } else {
                d.styles.push(s);
            }
        }),
        Edit::ApplyDraft => {
            let (Some(now), Some(draft)) = (draft_now(g), g.live.ext.draft.clone()) else {
                return;
            };
            let mut ok = true;
            for c in draft_changes(&now, &draft) {
                ok &= live_cmd(g, c, tr!("Tática aplicada."));
                if !ok {
                    break;
                }
            }
            if ok {
                g.live.ext.draft = None;
            }
        }
        Edit::ResetDraft => g.live.ext.draft = draft_now(g),
        Edit::AlertClose => {
            if !g.live.ext.alerts.is_empty() {
                g.live.ext.alerts.remove(0);
                g.live.ext.alert_left = ALERT_SECS;
            }
        }
        Edit::AlertList => g.live.ext.list = !g.live.ext.list,
        Edit::AlertSwap(out) => {
            g.live.ext.list = false;
            g.live.ext.tab = 0;
            g.live.subs = Some(Some(out));
            g.live.paused = true;
        }
        Edit::PenaltyPick(id) => {
            if let Some(p) = &mut g.live.ext.penalty {
                p.pick = id;
            }
        }
        Edit::PenaltyHold => {
            if let Some(p) = &mut g.live.ext.penalty {
                p.hold = true;
            }
        }
        Edit::PenaltyKick => kick(g),
        Edit::RedPick(i) => {
            if let Some((_, pick)) = &mut g.live.ext.red {
                *pick = i;
            }
        }
        Edit::RedApply => red_apply(g),
        Edit::RedLater => {
            g.live.ext.red = None;
            g.live.paused = false;
        }
        Edit::OpenTactic => {
            g.live.ext.red = None;
            g.live.goal_flash = 0.0;
            g.live.ext.tab = 1;
            g.live.ext.draft = draft_now(g);
            g.live.subs = Some(None);
            g.live.paused = true;
        }
        Edit::ShootoutKick => {
            if let Some(d) = &mut g.live.ext.shootout {
                d.auto = true;
            }
            shootout_kick(g);
        }
        Edit::ShootoutSkip => {
            // ponytail: teto de 60 passos; a disputa real acaba bem antes
            for _ in 0..60 {
                if g.live
                    .ext
                    .shootout
                    .as_ref()
                    .is_none_or(|d| d.done.is_some())
                    || decided(g)
                {
                    break;
                }
                shootout_kick(g);
            }
        }
        Edit::ShootoutMove(id, up) => shootout_move(g, id, up),
        Edit::ShootoutEnd => shootout_end(g),
        Edit::Panel(i) => {
            g.live.ext.panel = i;
            g.scroll = 0.0;
        }
        Edit::Mais => g.live.ext.mais = !g.live.ext.mais,
        Edit::Tabela => g.live.ext.tabela = !g.live.ext.tabela,
        Edit::InjuryLater(player_id) => {
            let command = LiveCommandDto::SairSemReposicao { player_id };
            if live_cmd(g, command, tr!("Ele sai e o time fica com um a menos.")) {
                g.live.injury = None;
                g.live.subs = None;
                g.live.paused = false;
            }
        }
    }
}

fn edit_draft(g: &mut Game, f: impl FnOnce(&mut Draft)) {
    if g.live.ext.draft.is_none() {
        g.live.ext.draft = draft_now(g);
    }
    if let Some(d) = &mut g.live.ext.draft {
        f(d);
    }
}

/// Cobra o penalti a favor: o batedor marcado (se nao e o da ordem) e o
/// minuto segue.
pub fn kick(g: &mut Game) {
    let Some(p) = g.live.ext.penalty.take() else {
        return;
    };
    let padrao = g
        .career
        .as_ref()
        .and_then(|c| c.live().shown().flatten())
        .and_then(|m| m.user_team?.penalty)
        .map(|x| x.taker_id);
    if padrao != Some(p.pick) {
        let command = LiveCommandDto::Batedor { player_id: p.pick };
        if !live_cmd(g, command, tr!("Batedor escolhido.")) {
            return;
        }
    }
    crate::live_minute(g);
}

/// A disputa da partida aberta ja tem vencedor.
fn decided(g: &Game) -> bool {
    g.career
        .as_ref()
        .and_then(|c| c.live().shown().flatten())
        .and_then(|m| m.shootout)
        .is_some_and(|s| s.winner_home.is_some())
}

/// Uma cobranca da disputa (o passo do motor). Com o vencedor decidido o
/// ritmo para: o resultado fica no modal ate "Ver pos-jogo".
pub fn shootout_kick(g: &mut Game) {
    if decided(g) {
        if let Some(d) = &mut g.live.ext.shootout {
            d.auto = false;
        }
        return;
    }
    crate::live_minute(g);
    let fim = decided(g);
    if let Some(d) = &mut g.live.ext.shootout {
        d.left = KICK_SECS;
        if fim {
            d.auto = false;
        }
    }
    g.dirty = true;
}

/// Troca o batedor `id` com o de cima ou o de baixo na ordem do usuario.
fn shootout_move(g: &mut Game, id: u32, up: bool) {
    let Some(c) = g.career.as_mut() else { return };
    let Some(s) = c.live().shown().flatten().and_then(|m| m.shootout) else {
        return;
    };
    let mut ids: Vec<u32> = s.user_order.iter().map(|t| t.player_id).collect();
    let Some(i) = ids.iter().position(|&x| x == id) else {
        return;
    };
    let j = if up { i.checked_sub(1) } else { Some(i + 1) };
    let Some(j) = j.filter(|&j| j < ids.len()) else {
        return;
    };
    ids.swap(i, j);
    let r = c.shootout_order(ids);
    if r.is_ok() {
        g.live.ext.movido = Some(id);
    }
    g.done(r, tr!("Ordem dos batedores alterada."));
}

/// Fecha a disputa decidida: o dia fecha (se a ultima cobranca nao fechou)
/// e vem o pos-jogo.
fn shootout_end(g: &mut Game) {
    let Some(d) = g.live.ext.shootout.clone() else {
        return;
    };
    let transition = match d.done {
        Some(t) => t,
        None => match g.career.as_mut().map(|c| c.finish_match()) {
            Some(Ok(t)) => t,
            Some(Err(e)) => return g.fail(e),
            None => return,
        },
    };
    g.live.ext.shootout = None;
    g.live.transition = transition;
    g.note_match_day_trophies();
    g.go(crate::Screen::PostMatch);
}

/// Aplica a reorganizacao marcada da expulsao e o jogo segue.
fn red_apply(g: &mut Game) {
    let Some((seq, pick)) = g.live.ext.red else {
        return;
    };
    let opcao = g
        .career
        .as_ref()
        .and_then(|c| c.live().shown().flatten())
        .and_then(|m| m.user_team?.sent_off)
        .filter(|s| s.seq == seq)
        .and_then(|s| s.options.get(pick).cloned());
    g.live.ext.red = None;
    g.live.paused = false;
    let Some(o) = opcao else { return };
    match (o.kind, o.out_id, o.in_id) {
        (ReorganizeKindDto::Recompose, Some(out), Some(inn)) => act(g, Edit::Enqueue(out, inn)),
        (ReorganizeKindDto::Attack, ..) => {
            let command = LiveCommandDto::Postura {
                posture: PostureDto::Ofensiva,
            };
            live_cmd(g, command, tr!("Postura alterada."));
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alerta(t: &str) -> Alert {
        Alert {
            tag: "X",
            color: crate::ui::ON_PITCH,
            title: t.into(),
            detail: String::new(),
            swap: None,
        }
    }

    #[test]
    fn cada_aviso_entra_uma_vez_e_a_faixa_anda_sozinha() {
        let mut e = Estado::default();
        e.push("a".into(), alerta("a"));
        e.push("a".into(), alerta("a de novo"));
        e.push("b".into(), alerta("b"));
        assert_eq!(e.alerts.len(), 2);
        assert_eq!(e.alert_left, ALERT_SECS);
        // a fila aberta segura a faixa; fechada, o primeiro sai em 6 s
        e.list = true;
        e.alert_left = 0.1;
        let mut g = Game::new();
        g.live.ext = e;
        tick(&mut g, 1.0);
        assert_eq!(g.live.ext.alerts.len(), 2);
        g.live.ext.list = false;
        tick(&mut g, 1.0);
        assert_eq!(g.live.ext.alerts[0].title, "b");
    }

    #[test]
    fn o_peso_da_cobranca_segue_a_serie_e_as_alternadas() {
        // 5a cobranca do segundo a bater, 3 x 4: precisa marcar (tela 74)
        assert_eq!(stake((4, 3), (5, 4), 5), Stake::PrecisaMarcar);
        // 5a do primeiro, 4 x 3 com 4 de cada: o gol classifica
        assert_eq!(stake((4, 4), (4, 3), 5), Stake::GolVence);
        // a 1a cobranca nao decide nada
        assert_eq!(stake((0, 0), (0, 0), 5), Stake::Aberta);
        // alternadas: o primeiro da rodada nunca decide; o segundo, sim
        assert_eq!(stake((5, 5), (5, 5), 5), Stake::Aberta);
        assert_eq!(stake((5, 5), (6, 6), 5), Stake::PrecisaMarcar);
        assert_eq!(stake((5, 5), (6, 5), 5), Stake::GolVence);
    }

    #[test]
    fn o_rascunho_vira_so_os_comandos_do_que_mudou() {
        let agora = Draft {
            formation: "4-3-3".into(),
            posture: PostureDto::Equilibrada,
            styles: vec![PlayStyleDto::ToqueCurto],
        };
        assert!(draft_changes(&agora, &agora).is_empty());
        let rascunho = Draft {
            posture: PostureDto::Ofensiva,
            ..agora.clone()
        };
        let c = draft_changes(&agora, &rascunho);
        assert!(matches!(
            c.as_slice(),
            [LiveCommandDto::Postura {
                posture: PostureDto::Ofensiva
            }]
        ));
    }

    /// Bug 2 (16/12): com 3 de 5 trocas e as 3 janelas gastas a tela so dizia
    /// "sem trocas ou paradas"; o motivo agora e o real, e a fila numa janela
    /// ja aberta nao trava.
    #[test]
    fn o_motivo_sem_troca_e_o_real() {
        let mut s = LiveSubstitutionsDto {
            used: 3,
            max: 5,
            windows_used: 3,
            windows_max: 3,
            free_window: false,
            can_substitute: false,
            extra_time_subs: 1,
            extra_time_windows: 1,
            half_time_counts_window: false,
            min_players: 7,
        };
        assert!(motivo(true, &s, 0).is_some_and(|m| m.contains("paradas")));
        // o intervalo isento abre a troca de novo
        s.free_window = true;
        assert_eq!(motivo(true, &s, 0), None);
        // a fila conta no limite de trocas
        assert!(motivo(true, &s, 2).is_some_and(|m| m.contains("trocas")));
        assert!(motivo(false, &s, 0).is_some());
    }
}
