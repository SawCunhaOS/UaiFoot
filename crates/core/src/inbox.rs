//! A politica padrao (AD-16): decide tudo que o usuario nao decidiu. E pura e
//! deterministica, entao pular e assistir dao o mesmo resultado.

use std::cmp::Reverse;

use serde::{Deserialize, Serialize};
use uaifoot_rules::Position;

use crate::match_sim::laws::pode_substituir;
use crate::match_sim::state::Team;
use crate::tactics::posicoes::{Classe, Urgencia, classe, limite_cansaco, melhor_ate, melhor_para};
use crate::{
    ClubId, Date, EmCampo, EmployerKind, InboxItemId, MatchId, MatchPhase, MatchState, NationId,
    Player, PlayerId, Proposta, World, forca_efetiva_posicao,
};
use uaifoot_rules::Posture;

/// Lesao mais longa que isto nao segue no sacrificio.
const DIAS_PARA_SAIR: u16 = 21;
/// Minuto do segundo tempo da ultima janela de trocas por cansaco regulamentar.
pub(crate) const ULTIMA_JANELA: u8 = 30;

/// Uma decisao de partida em aberto.
#[derive(Clone, Copy, Debug)]
pub struct Decisao<'a> {
    pub partida: &'a MatchState,
    /// `0` mandante, `1` visitante.
    pub lado: usize,
    pub motivo: Motivo,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Motivo {
    /// Lesao incapacitante de quem esta em campo.
    Lesao { jogador: PlayerId, dias: u16 },
    /// O time ficou sem goleiro.
    SemGoleiro,
    /// Janela de trocas (intervalo ou segundo tempo).
    Cansaco,
    /// Janela a partir dos 60': defensor pendurado, time empatando ou
    /// ganhando (3.3.2).
    Amarelo,
    /// O placar e o minuto pedem mudar o time (3.3.3).
    Placar,
    /// Um jogador de linha foi expulso da `posicao` e `desceu` ja ocupa a vaga
    /// (3.3.4): troca-o pelo reserva natural da vaga, se o time nao perde.
    Expulsao { desceu: PlayerId, posicao: Position },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Resposta {
    Manter,
    Substituir {
        sai: PlayerId,
        entra: PlayerId,
    },
    Sacrificio,
    AtuarComMenosUm,
    /// Troca em que quem entra joga na `posicao` dada, nao na de quem sai
    /// (a troca pelo placar).
    SubstituirEm {
        sai: PlayerId,
        entra: PlayerId,
        posicao: Position,
    },
}

/// Por que o auxiliar comanda o clube.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum DelegationReason {
    /// Clube e selecao jogam no mesmo dia e a selecao prevalece.
    ConflitoDeAgenda,
    /// Story 14.2: dia de aula do curso de licenca; o auxiliar comanda.
    CursoDeLicenca,
}

/// O auxiliar comanda `clube` pela [`politica_padrao`].
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Delegacao {
    pub clube: ClubId,
    pub motivo: DelegationReason,
}

/// As delegacoes por dia de jogo e as partidas que o usuario escolheu ao vivo
/// (`UserCommand::EscolherPartida`) ainda por jogar. So `apply` grava.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Delegacoes {
    pub ativas: Vec<(Date, Delegacao)>,
    pub escolhas: Vec<MatchId>,
}

/// O clube e a selecao (como `ClubId` da nacao) do tecnico do usuario, pelos
/// contratos vigentes em `dia`.
pub(crate) fn vinculos_do_usuario(world: &World, dia: Date) -> (Option<ClubId>, Option<ClubId>) {
    let Some(coach) = world.tecnico_do_usuario() else {
        return (None, None);
    };
    let (mut clube, mut selecao) = (None, None);
    for (_, c) in world.contratos.iter() {
        if c.coach_id != coach || c.start_date > dia || c.end_date <= dia {
            continue;
        }
        match c.employer {
            EmployerKind::Clube(k) => clube = Some(k),
            EmployerKind::Selecao(n) => {
                selecao = world
                    .clubes
                    .iter()
                    .find_map(|(id, k)| (k.selecao == Some(n)).then_some(id));
            }
        }
    }
    (clube, selecao)
}

/// As partidas de `dia` ainda sem resultado do clube e da selecao do tecnico do
/// usuario, na ordem de `MatchId`.
pub fn partidas_do_usuario(world: &World, dia: Date) -> (Option<MatchId>, Option<MatchId>) {
    let (clube, selecao) = vinculos_do_usuario(world, dia);
    let jogo = |k: Option<ClubId>| {
        let k = k?;
        world
            .partidas
            .iter()
            .find(|(_, f)| {
                f.data == dia && f.resultado.is_none() && (f.mandante == k || f.visitante == k)
            })
            .map(|(id, _)| id)
    };
    (jogo(clube), jogo(selecao))
}

/// A unica partida ao vivo do usuario em `dia`: em choque de agenda, a escolhida
/// por ele ou, sem escolha, a da selecao.
pub fn partida_ao_vivo(world: &World, dia: Date) -> Option<MatchId> {
    let (clube, selecao) = partidas_do_usuario(world, dia);
    match (clube, selecao) {
        (Some(c), Some(s)) => Some(if world.delegacoes.escolhas.contains(&c) {
            c
        } else {
            s
        }),
        // em dia de curso, o jogo do clube fica com o auxiliar
        (c, s) => c
            .filter(|_| !crate::career::patrimonio::dia_de_curso(world, dia))
            .or(s),
    }
}

/// As delegacoes de `dia`: choque de agenda entre clube e selecao delega o
/// clube, salvo se `escolhas` tem a partida do clube.
pub fn delegacoes_do_dia(world: &World, dia: Date, escolhas: &[MatchId]) -> Vec<Delegacao> {
    let (Some(clube), _) = vinculos_do_usuario(world, dia) else {
        return Vec::new();
    };
    let jogos = partidas_do_usuario(world, dia);
    if jogos.0.is_some() && crate::career::patrimonio::dia_de_curso(world, dia) {
        return vec![Delegacao {
            clube,
            motivo: DelegationReason::CursoDeLicenca,
        }];
    }
    match jogos {
        (Some(jogo), Some(_)) if !escolhas.contains(&jogo) => vec![Delegacao {
            clube,
            motivo: DelegationReason::ConflitoDeAgenda,
        }],
        _ => Vec::new(),
    }
}

/// A resposta do auxiliar: a [`politica_padrao`], se `clube` esta delegado.
pub fn politica_do_auxiliar(world: &World, clube: ClubId, decisao: Decisao) -> Option<Resposta> {
    world
        .delegacoes
        .ativas
        .iter()
        .any(|(dia, d)| *dia == world.data && d.clube == clube)
        .then(|| politica_padrao(world, decisao))
}

/// A decisao do auxiliar e da IA numa partida (AD-16), pelas regras de
/// posicao (`Docs/regras-posicoes-taticas.md`, 3.2 e 3.3): quem entra sempre
/// serve na posicao ([`melhor_para`]); goleiro so no gol e jogador de linha
/// nunca no gol. As trocas opcionais guardam uma para lesao.
pub fn politica_padrao(world: &World, decisao: Decisao) -> Resposta {
    let Decisao {
        partida,
        lado,
        motivo,
    } = decisao;
    let Some(time) = partida.times.get(lado) else {
        return Resposta::Manter;
    };
    let pode = pode_substituir(partida, time);
    let condicao = |j: &EmCampo| partida.condicao_em_jogo(world, j.id);
    match motivo {
        Motivo::Lesao { jogador, dias } => {
            let troca = time
                .jogadores
                .iter()
                .find(|j| j.id == jogador)
                .filter(|_| pode)
                .and_then(|sai| {
                    melhor_reserva(world, partida, lado, sai.posicao, Urgencia::Obrigatoria)
                });
            match troca {
                Some(entra) => Resposta::Substituir {
                    sai: jogador,
                    entra,
                },
                None if dias > DIAS_PARA_SAIR => Resposta::AtuarComMenosUm,
                None => Resposta::Sacrificio,
            }
        }
        Motivo::SemGoleiro => {
            let entra = melhor_reserva(world, partida, lado, Position::Gol, Urgencia::Opcional);
            match (pode, sai_pelo_goleiro(time), entra) {
                (true, Some(sai), Some(entra)) => Resposta::Substituir { sai, entra },
                _ => Resposta::Manter,
            }
        }
        Motivo::Cansaco => {
            if !opcional(partida, time) {
                return Resposta::Manter;
            }
            let limite = limite_cansaco(world, partida);
            let Some(sai) = time
                .jogadores
                .iter()
                .filter(|j| j.posicao != Position::Gol && !j.no_sacrificio)
                .filter(|j| condicao(j) < limite)
                .min_by_key(|j| (condicao(j), j.id))
            else {
                return Resposta::Manter;
            };
            match melhor_reserva(world, partida, lado, sai.posicao, Urgencia::Opcional)
                .filter(|&id| partida.condicao_em_jogo(world, id) > condicao(sai))
            {
                Some(entra) => Resposta::Substituir { sai: sai.id, entra },
                None => Resposta::Manter,
            }
        }
        Motivo::Amarelo => {
            if !opcional(partida, time)
                || minuto_do_relogio(partida) < MINUTO_DO_AMARELO
                || saldo(partida, lado) < 0
            {
                return Resposta::Manter;
            }
            let pendurado = |j: &&EmCampo| {
                DEFENSORES.contains(&j.posicao)
                    && !j.no_sacrificio
                    && partida.atuacoes.get(&j.id).is_some_and(|a| a.amarelos > 0)
            };
            time.jogadores
                .iter()
                .filter(pendurado)
                .find_map(|sai| {
                    let entra =
                        melhor_reserva(world, partida, lado, sai.posicao, Urgencia::Opcional)?;
                    Some(Resposta::Substituir { sai: sai.id, entra })
                })
                .unwrap_or(Resposta::Manter)
        }
        Motivo::Placar => {
            if !opcional(partida, time) {
                return Resposta::Manter;
            }
            troca_pelo_placar(world, partida, lado).unwrap_or(Resposta::Manter)
        }
        Motivo::Expulsao { desceu, posicao } => {
            if !(pode && saldo(partida, lado) >= 0 && opcional(partida, time)) {
                return Resposta::Manter;
            }
            let banco = banco(world, time);
            let condicao = |id: PlayerId, _: &Player| partida.condicao_em_jogo(world, id);
            // so o reserva natural (ou quase) da vaga desfaz a recomposicao
            match melhor_ate(world, &banco, posicao, Classe::Boa, condicao) {
                Some(entra) => Resposta::Substituir { sai: desceu, entra },
                None => Resposta::Manter,
            }
        }
    }
}

/// Posicoes cujo amarelo pesa (3.3.2): quem marca de perto.
const DEFENSORES: [Position; 5] = [
    Position::Zag,
    Position::Vol,
    Position::Ld,
    Position::Le,
    Position::Ala,
];
/// Posicoes de ataque, para recompor e reagir ao placar.
const ATACANTES: [Position; 4] = [Position::Pd, Position::Pe, Position::Sa, Position::Ca];
/// Posicoes de meio-campo.
const MEIAS: [Position; 3] = [Position::Vol, Position::Mc, Position::Mei];
/// Minuto do relogio a partir do qual o amarelo leva a troca.
const MINUTO_DO_AMARELO: u8 = 60;

/// Ha troca opcional? Pode trocar, guarda uma troca para lesao e, antes da
/// ultima janela, uma parada.
fn opcional(partida: &MatchState, time: &Team) -> bool {
    let ultima = match partida.fase {
        MatchPhase::SegundoTempo => partida.minuto_do_tempo >= ULTIMA_JANELA,
        // a janela com a bola rolando no segundo tempo extra
        MatchPhase::ExtraSecondHalf => true,
        _ => false,
    };
    let sobra_troca = time.trocas_feitas + 1 < partida.max_trocas();
    let sobra_parada = ultima
        || partida.parada_livre()
        || time.parada_aberta
        || time.paradas_usadas + 1 < partida.max_paradas();
    pode_substituir(partida, time) && sobra_troca && sobra_parada
}

/// Gols pro menos gols contra do `lado`.
fn saldo(partida: &MatchState, lado: usize) -> i16 {
    i16::from(partida.times[lado].gols) - i16::from(partida.times[1 - lado].gols)
}

/// O minuto do relogio: 0 a 45 no primeiro tempo, 45 a 90 no segundo, e assim
/// na prorrogacao.
pub(crate) fn minuto_do_relogio(partida: &MatchState) -> u8 {
    let jogado = partida.minuto_do_tempo;
    match partida.fase {
        MatchPhase::PrimeiroTempo => jogado,
        MatchPhase::Intervalo => 45,
        MatchPhase::SegundoTempo => 45u8.saturating_add(jogado),
        MatchPhase::ExtraFirstHalf => 90u8.saturating_add(jogado),
        MatchPhase::ExtraHalfTime => 105,
        MatchPhase::ExtraSecondHalf => 105u8.saturating_add(jogado),
        MatchPhase::PenaltyShootout | MatchPhase::Encerrada => 120,
    }
}

/// Os reservas do time no banco.
fn banco<'a>(world: &'a World, time: &Team) -> Vec<(PlayerId, &'a Player)> {
    time.banco
        .iter()
        .filter_map(|r| Some((r.id, world.jogadores.get(r.id).ok()?)))
        .collect()
}

/// O reserva que serve na posicao pela [`melhor_para`], com a condicao do jogo.
fn melhor_reserva(
    world: &World,
    partida: &MatchState,
    lado: usize,
    posicao: Position,
    urgencia: Urgencia,
) -> Option<PlayerId> {
    let banco = banco(world, partida.times.get(lado)?);
    melhor_para(world, &banco, posicao, urgencia, |id, _| {
        partida.condicao_em_jogo(world, id)
    })
}

/// O mais fraco em campo entre os de `posicoes`, se o time tem pelo menos
/// `minimo` deles.
fn mais_fraco(time: &Team, posicoes: &[Position], minimo: usize) -> Option<PlayerId> {
    let deles = || {
        time.jogadores
            .iter()
            .filter(|j| posicoes.contains(&j.posicao))
    };
    (deles().count() >= minimo)
        .then(|| deles().min_by_key(|j| (j.forca, j.id)).map(|j| j.id))
        .flatten()
}

/// Quem sai para o goleiro reserva entrar (3.2.4): o atacante mais fraco se ha
/// dois ou mais, senao o jogador de linha mais fraco.
fn sai_pelo_goleiro(time: &Team) -> Option<PlayerId> {
    mais_fraco(time, &ATACANTES, 2).or_else(|| {
        time.jogadores
            .iter()
            .filter(|j| j.posicao != Position::Gol)
            .min_by_key(|j| (j.forca, j.id))
            .map(|j| j.id)
    })
}

/// Quem desce para a `vaga` deixada por um expulso de linha (3.3.4): o
/// atacante mais fraco, se ha dois ou mais; vaga na defesa com um atacante so,
/// o meia mais fraco (se ha dois ou mais). `None`: o time segue sem recompor.
pub(crate) fn quem_desce(partida: &MatchState, lado: usize, vaga: Position) -> Option<PlayerId> {
    let time = partida.times.get(lado)?;
    if vaga == Position::Gol || ATACANTES.contains(&vaga) {
        return None;
    }
    mais_fraco(time, &ATACANTES, 2).or_else(|| {
        if MEIAS.contains(&vaga) {
            None
        } else {
            mais_fraco(time, &MEIAS, 2)
        }
    })
}

/// O melhor par (reserva, posicao) entre `posicoes`, so `Natural`/`Boa`.
fn entra_em(
    world: &World,
    partida: &MatchState,
    time: &Team,
    posicoes: &[Position],
) -> Option<(PlayerId, Position)> {
    let banco = banco(world, time);
    let condicao = |id: PlayerId, _: &Player| partida.condicao_em_jogo(world, id);
    posicoes
        .iter()
        .filter_map(|&pos| {
            let id = melhor_ate(world, &banco, pos, Classe::Boa, condicao)?;
            let p = world.jogadores.get(id).ok()?;
            let rules = &world.regras_jogadores;
            Some((
                (
                    classe(p, pos, rules),
                    Reverse(forca_efetiva_posicao(p, pos, rules)),
                    id,
                ),
                pos,
            ))
        })
        .min()
        .map(|((.., id), pos)| (id, pos))
}

/// A troca pelo placar (3.3.3): perdendo, sai o zagueiro ou volante excedente
/// mais cansado e entra um atacante na posicao dele; ganhando por um no fim,
/// sai o atacante mais cansado e entra um volante ou zagueiro.
fn troca_pelo_placar(world: &World, partida: &MatchState, lado: usize) -> Option<Resposta> {
    let time = partida.times.get(lado)?;
    let s = saldo(partida, lado);
    let m = minuto_do_relogio(partida).saturating_add(adiantamento(world, time));
    let condicao = |j: &&EmCampo| (partida.condicao_em_jogo(world, j.id), j.id);
    let conta = |pos| time.jogadores.iter().filter(|j| j.posicao == pos).count();
    let (sai, posicoes): (Option<&EmCampo>, &[Position]) =
        if (s == -1 && m >= 60) || (s <= -2 && m >= 70) {
            let excedente = |j: &&EmCampo| {
                (j.posicao == Position::Zag && conta(Position::Zag) > 2)
                    || (j.posicao == Position::Vol && conta(Position::Vol) > 1)
            };
            let sai = time.jogadores.iter().filter(excedente).min_by_key(condicao);
            (
                sai,
                &[
                    Position::Ca,
                    Position::Sa,
                    Position::Mei,
                    Position::Pd,
                    Position::Pe,
                ],
            )
        } else if s == 1 && m >= 75 {
            let atacante = |j: &&EmCampo| ATACANTES.contains(&j.posicao);
            let sai = time.jogadores.iter().filter(atacante).min_by_key(condicao);
            (sai, &[Position::Vol, Position::Zag])
        } else {
            return None;
        };
    let sai = sai.filter(|j| !j.no_sacrificio)?;
    let (entra, posicao) = entra_em(world, partida, time, posicoes)?;
    Some(Resposta::SubstituirEm {
        sai: sai.id,
        entra,
        posicao,
    })
}

/// Quantos minutos antes o tecnico reage ao placar: a Tatica dele dividida
/// por 4 (Tatica 20 reage 5 minutos antes).
fn adiantamento(world: &World, time: &Team) -> u8 {
    world.tecnicos.get(time.tecnico).map_or(0, |t| t.tatica / 4)
}

/// Um nivel de postura acima (`passos` > 0) ou abaixo, sem passar dos extremos.
fn mover_postura(postura: Posture, passos: i8) -> Posture {
    const ORDEM: [Posture; 5] = [
        Posture::Retranca,
        Posture::Defensiva,
        Posture::Equilibrada,
        Posture::Ofensiva,
        Posture::TudoAoAtaque,
    ];
    let atual = ORDEM.iter().position(|&p| p == postura).unwrap_or(2) as i8;
    ORDEM[(atual + passos).clamp(0, 4) as usize]
}

/// A forca media dos titulares em campo, `0..=100`, sem os fatores do dia.
fn forca_media(world: &World, time: &Team) -> i16 {
    let (soma, n) = time.jogadores.iter().fold((0u32, 0u32), |(s, n), j| {
        let forca = world.jogadores.get(j.id).map_or(0, |p| {
            u32::from(forca_efetiva_posicao(p, j.posicao, &world.regras_jogadores))
        });
        (s + forca, n + 1)
    });
    (soma.checked_div(n).unwrap_or(0) / 100) as i16
}

/// A postura que a IA quer agora (3.3.3 e 3.3.4), a partir da do apito:
/// pela inferioridade ou superioridade numerica e pelo placar e o minuto.
/// E uma funcao do placar e do minuto, crescente no minuto para o mesmo
/// placar: a postura nunca sobe e desce pelo mesmo placar. `None`: time sem
/// tatica.
pub fn postura_da_ia(world: &World, partida: &MatchState, lado: usize) -> Option<Posture> {
    let time = partida.times.get(lado)?;
    let outro = partida.times.get(1 - lado)?;
    let mut base = time.tatica.postura_base?;
    let s = saldo(partida, lado);
    if time.total() < outro.total() {
        base = match s {
            1.. => base.min(Posture::Defensiva),
            0 => Posture::Equilibrada,
            _ => base,
        };
    } else if outro.total() < time.total() && s <= 0 {
        base = mover_postura(base, 1);
    }
    let m = minuto_do_relogio(partida).saturating_add(adiantamento(world, time));
    let d = forca_media(world, time) - forca_media(world, outro) + if lado == 0 { 3 } else { -3 };
    Some(match s {
        ..=-2 if m >= 70 => Posture::TudoAoAtaque,
        -1 if m >= 60 => mover_postura(base, 1),
        0 if m >= 70 && lado == 0 && d >= 4 => mover_postura(base, 1),
        1 if m >= 85 => Posture::Retranca,
        1 if m >= 75 => mover_postura(base, -1),
        2.. if m >= 70 => Posture::Defensiva,
        _ => base,
    })
}

/// Numero de uma opcao dentro do [`InboxItem`]; nao e chave de arena.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct InboxOptionId(pub u8);

/// Uma resposta possivel; `padrao` marca a que a [`politica_padrao_item`]
/// escolhe.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct InboxOption {
    pub id: InboxOptionId,
    pub padrao: bool,
}

/// Que decisao o item pede. Variante nova vai no fim (o save grava a posicao).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum InboxKind {
    Proposta,
    Contrato,
    Diretoria,
    Delegacao,
    /// Convite de uma selecao vaga; leva a `Proposta` com `clube` = a selecao.
    ConviteSelecao,
    /// Prazo da convocacao de uma data FIFA; a lista vem de
    /// `UserCommand::Convocar`.
    Convocacao,
    /// Taxa anual da licenca sem saldo: a licenca fica suspensa ate o
    /// pagamento, avisado com prazo.
    TaxaLicenca,
    /// FR-53: o cargo recusou a candidatura; a `proposta` (ja processada)
    /// leva o clube.
    CandidaturaRecusada,
    /// Épico 11: o assunto fica em `Mercado::itens`.
    Mercado,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum InboxStatus {
    Pendente,
    Respondido(InboxOptionId),
    /// Resolvido pela [`politica_padrao_item`] com a opcao indicada.
    Expirado(InboxOptionId),
}

/// Decisao pendente do usuario. So `apply` a cria e a muda.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct InboxItem {
    pub id: InboxItemId,
    pub tipo: InboxKind,
    pub criado_em: Date,
    pub prazo: Date,
    pub urgente: bool,
    pub estado: InboxStatus,
    pub opcoes: Vec<InboxOption>,
    /// A oferta, nos itens `Proposta`.
    pub proposta: Option<Proposta>,
}

impl InboxItem {
    pub fn tem_opcao(&self, opcao: InboxOptionId) -> bool {
        self.opcoes.iter().any(|o| o.id == opcao)
    }
}

/// A convocacao da politica padrao: a melhor lista elegivel da `nacao`, ou
/// `None` se nenhuma fecha as regras. Pura, sem RNG.
pub fn politica_padrao_convocacao(world: &World, nacao: NationId) -> Option<Vec<PlayerId>> {
    crate::melhor_lista(world, nacao)
}

/// A regra unica de fallback dos itens da caixa: a opcao marcada como padrao;
/// sem marca, a de menor ID. Pura, sem RNG.
// ponytail: fixa, nao olha o mundo; desempates configurados entram com o
// `SystemTag::Inbox` quando um tipo de item precisar
pub fn politica_padrao_item(_world: &World, item: &InboxItem) -> InboxOptionId {
    item.opcoes
        .iter()
        .find(|o| o.padrao)
        .or_else(|| item.opcoes.iter().min_by_key(|o| o.id))
        .map_or(InboxOptionId(0), |o| o.id)
}
