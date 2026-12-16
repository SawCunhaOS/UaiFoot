//! Regras de posicao (`Docs/regras-posicoes-taticas.md`, parte 3): a perda e
//! a classe de cada jogador em cada posicao, a escolha do substituto
//! ([`melhor_para`]), o remanejamento, as sugestoes do auxiliar e os problemas
//! de uma escalacao ou troca. Uma regra, um lugar: a IA, o auxiliar e o
//! usuario passam todos por aqui. Tudo em inteiros, desempate pelo menor
//! [`PlayerId`].

use std::cmp::Reverse;

use uaifoot_rules::{Familiarity, PlayerRulesDef, Position, RuleSet};

use super::{Escalacao, Impedimento, aptos, disponivel, do_clube, impedimento, posicao_na_grade};
use crate::match_sim::laws::pode_substituir;
use crate::match_sim::state::fator_condicao;
use crate::{ClubId, CoreError, MatchState, Player, PlayerId, Setor, World, forca_efetiva_posicao};

/// Teto da classe [`Classe::Boa`], em pontos-base (3.1: perda 1..=10%).
pub const TETO_BOA_BPS: u16 = 1_000;
/// Teto da classe [`Classe::Aceitavel`], em pontos-base (3.1: perda 11..=25%).
pub const TETO_ACEITAVEL_BPS: u16 = 2_500;
/// Condicao de cansaco quando a partida nao tem conjunto de regras no mundo
/// (partida avulsa); com regras vale `RegrasTatica::condicao_rodizio`.
pub const CONDICAO_DE_CANSACO_PADRAO: u8 = 70;
/// Sugestoes do auxiliar por vez.
const MAX_SUGESTOES: usize = 3;

/// O quanto um jogador serve numa posicao, do melhor ao pior (3.1).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Classe {
    /// Perda 0.
    Natural,
    /// Perda ate [`TETO_BOA_BPS`]: sempre serve.
    Boa,
    /// Perda ate [`TETO_ACEITAVEL_BPS`]: so sem `Natural`/`Boa`.
    Aceitavel,
    /// Perda maior: so em troca obrigatoria e sem opcao melhor.
    Ruim,
    /// Goleiro na linha, linha no gol ou par ausente da matriz: so para nao
    /// deixar o gol vazio.
    Emergencia,
}

/// Quanto a vaga precisa ser preenchida; define a pior [`Classe`] aceita.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Urgencia {
    /// Cansaco, amarelo, sugestao, rodizio, placar: ate `Aceitavel`.
    Opcional,
    /// Lesao, inelegivel, vaga da escalacao: ate `Ruim`.
    Obrigatoria,
    /// O gol vazio: goleiros primeiro, senao o de linha que mais rende no gol.
    /// Numa vaga de linha vale como `Obrigatoria`.
    GolVazio,
}

impl Urgencia {
    fn teto(self, posicao: Position) -> Classe {
        match self {
            Self::Opcional => Classe::Aceitavel,
            Self::GolVazio if posicao == Position::Gol => Classe::Emergencia,
            Self::Obrigatoria | Self::GolVazio => Classe::Ruim,
        }
    }
}

/// O jogador e goleiro de oficio (a primeira posicao natural e o gol)?
pub fn eh_goleiro(p: &Player) -> bool {
    p.setor() == Some(Setor::Goleiro)
}

/// Atravessa a fronteira goleiro/linha sem ser natural da posicao? Quem nao
/// tem posicao natural nenhuma nao tem lado: vale so a familiaridade.
fn cruza(p: &Player, pos: Position) -> bool {
    p.setor().is_some()
        && p.familiaridade(pos) != Familiarity::Natural
        && eh_goleiro(p) != (pos == Position::Gol)
}

/// Perda de forca de `p` em `pos`, em pontos-base: a menor entre a
/// familiaridade declarada (`Adaptado`) e a matriz a partir de cada posicao
/// natural; atravessar goleiro/linha (ou par ausente da matriz) vale a de
/// emergencia. Sem matriz nas regras, so a familiaridade (o teto fixo antigo).
pub fn perda_bps(p: &Player, pos: Position, rules: &PlayerRulesDef) -> u16 {
    let familiaridade = p.familiaridade(pos);
    let legado = rules.perda_familiaridade_bps(familiaridade);
    if familiaridade == Familiarity::Natural || rules.compatibilidade.is_empty() {
        return legado;
    }
    if cruza(p, pos) {
        return rules.perda_emergencia_bps;
    }
    let naturais = p
        .posicoes
        .iter()
        .filter(|&(_, &f)| f == Familiarity::Natural)
        .map(|(&n, _)| n);
    let mut tem_natural = false;
    let matriz = naturais
        .inspect(|_| tem_natural = true)
        .filter_map(|n| rules.compatibilidade.get(&n)?.get(&pos).copied())
        .min();
    let adaptado = (familiaridade == Familiarity::Adaptado).then_some(legado);
    matriz
        .into_iter()
        .chain(adaptado)
        .min()
        // sem posicao natural nao ha linha na matriz: fica o teto antigo
        .unwrap_or(if tem_natural {
            rules.perda_emergencia_bps
        } else {
            legado
        })
}

/// A [`Classe`] de `p` em `pos` pela [`perda_bps`].
pub fn classe(p: &Player, pos: Position, rules: &PlayerRulesDef) -> Classe {
    if p.familiaridade(pos) == Familiarity::Natural {
        return Classe::Natural;
    }
    if cruza(p, pos) {
        return Classe::Emergencia;
    }
    let perda = perda_bps(p, pos, rules);
    match perda {
        0 => Classe::Natural,
        _ if perda <= TETO_BOA_BPS => Classe::Boa,
        _ if perda <= TETO_ACEITAVEL_BPS => Classe::Aceitavel,
        _ if !rules.compatibilidade.is_empty() && perda >= rules.perda_emergencia_bps => {
            Classe::Emergencia
        }
        _ => Classe::Ruim,
    }
}

/// A chave de ordem de um candidato: classe, depois forca pela condicao,
/// depois o menor ID.
fn chave(
    world: &World,
    id: PlayerId,
    p: &Player,
    pos: Position,
    cond: u8,
) -> (Classe, Reverse<u32>, PlayerId) {
    let rules = &world.regras_jogadores;
    let forca = u32::from(forca_efetiva_posicao(p, pos, rules)) * fator_condicao(cond);
    (classe(p, pos, rules), Reverse(forca), id)
}

/// O melhor candidato para `pos` na `urgencia`, ou `None` se nenhum e
/// permitido. Classe vem antes da forca: um volante (`Boa`) entra na zaga
/// antes de um centroavante mais forte (`Ruim`). `condicao` da a condicao de
/// cada um agora (a de hoje, ou a da partida).
pub fn melhor_para(
    world: &World,
    candidatos: &[(PlayerId, &Player)],
    pos: Position,
    urgencia: Urgencia,
    condicao: impl Fn(PlayerId, &Player) -> u8,
) -> Option<PlayerId> {
    melhor_ate(world, candidatos, pos, urgencia.teto(pos), condicao)
}

/// Como [`melhor_para`], com a pior classe aceita dada direto.
pub(crate) fn melhor_ate(
    world: &World,
    candidatos: &[(PlayerId, &Player)],
    pos: Position,
    teto: Classe,
    condicao: impl Fn(PlayerId, &Player) -> u8,
) -> Option<PlayerId> {
    candidatos
        .iter()
        .map(|&(id, p)| chave(world, id, p, pos, condicao(id, p)))
        .filter(|(c, ..)| *c <= teto)
        .min()
        .map(|(.., id)| id)
}

/// Uma troca indicada: sai um, entra outro e, no remanejamento, um titular
/// muda de lugar para a vaga de `sai` e `entra` fica com o lugar dele.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Troca {
    pub sai: PlayerId,
    pub entra: PlayerId,
    /// O titular que vai para a vaga de `sai` (3.2.2).
    pub remaneja: Option<PlayerId>,
    /// A classe de quem ocupa a vaga de `sai` depois da troca.
    pub classe: Classe,
}

/// Quem substitui `sai` na `vaga`: o melhor reserva por [`melhor_para`] e, se
/// ele so for `Aceitavel` ou pior, um remanejamento em dois passos (um titular
/// `Natural`/`Boa` na vaga e um reserva `Natural`/`Boa` no lugar dele), o par
/// com a menor soma de perdas. `em_campo` sao os outros titulares e as suas
/// posicoes.
pub fn troca_com_remanejamento(
    world: &World,
    sai: PlayerId,
    vaga: Position,
    em_campo: &[(PlayerId, &Player, Position)],
    reservas: &[(PlayerId, &Player)],
    urgencia: Urgencia,
    condicao: impl Fn(PlayerId, &Player) -> u8,
) -> Option<Troca> {
    let rules = &world.regras_jogadores;
    let direto = melhor_para(world, reservas, vaga, urgencia, &condicao).and_then(|id| {
        let p = reservas.iter().find(|r| r.0 == id)?.1;
        Some(Troca {
            sai,
            entra: id,
            remaneja: None,
            classe: classe(p, vaga, rules),
        })
    });
    if direto.is_some_and(|t| t.classe <= Classe::Boa) || vaga == Position::Gol {
        return direto;
    }
    let mut melhor: Option<(u32, PlayerId, PlayerId, Classe)> = None;
    for &(t, pt, lugar) in em_campo {
        let classe_t = classe(pt, vaga, rules);
        if t == sai || lugar == Position::Gol || classe_t > Classe::Boa {
            continue;
        }
        for &(r, pr) in reservas {
            if classe(pr, lugar, rules) > Classe::Boa {
                continue;
            }
            let soma =
                u32::from(perda_bps(pt, vaga, rules)) + u32::from(perda_bps(pr, lugar, rules));
            let nota = (soma, t, r, classe_t);
            if melhor.is_none_or(|m| (nota.0, nota.1, nota.2) < (m.0, m.1, m.2)) {
                melhor = Some(nota);
            }
        }
    }
    match melhor {
        Some((_, t, r, classe)) => Some(Troca {
            sai,
            entra: r,
            remaneja: Some(t),
            classe,
        }),
        None => direto,
    }
}

/// Por que o auxiliar sugere tirar um titular.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum MotivoSugestao {
    /// Lesionado, suspenso, convocado ou fora do clube (na partida: lesionado).
    Indisponivel,
    /// Abaixo da condicao de rodizio; a condicao de agora.
    Cansado(u8),
    /// Fora de posicao (`Aceitavel` ou pior); a perda em pontos-base.
    ForaDePosicao(u16),
    /// Defensor com um amarelo na partida.
    Pendurado,
}

/// Uma troca indicada pelo auxiliar. Ele so indica: cada troca e um comando do
/// tecnico.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Sugestao {
    pub troca: Troca,
    pub motivo: MotivoSugestao,
}

/// Um titular com problema e o lugar dele.
struct Caso<'a> {
    id: PlayerId,
    p: &'a Player,
    pos: Position,
    motivo: MotivoSugestao,
    condicao: u8,
}

/// Ate [`MAX_SUGESTOES`] trocas, do caso mais grave ao mais leve: so com
/// reserva permitido pela urgencia do motivo, que melhore a vaga, sem repetir
/// ninguem.
fn sugerir(
    world: &World,
    mut casos: Vec<Caso>,
    titulares: &[(PlayerId, &Player, Position)],
    reservas: &[(PlayerId, &Player)],
    limite: u8,
    condicao: &dyn Fn(PlayerId, &Player) -> u8,
) -> Vec<Sugestao> {
    let rules = &world.regras_jogadores;
    // indisponiveis primeiro, depois o mais cansado
    casos.sort_by_key(|c| (c.motivo != MotivoSugestao::Indisponivel, c.condicao, c.id));
    let mut usados: Vec<PlayerId> = Vec::new();
    let mut out = Vec::new();
    for caso in casos {
        if usados.contains(&caso.id) {
            continue;
        }
        let urgencia = if caso.motivo == MotivoSugestao::Indisponivel {
            Urgencia::Obrigatoria
        } else {
            Urgencia::Opcional
        };
        // so entra quem esta inteiro e mais inteiro que quem sai
        let piso = limite.max(caso.condicao);
        let livres: Vec<(PlayerId, &Player)> = reservas
            .iter()
            .copied()
            .filter(|&(id, p)| !usados.contains(&id) && condicao(id, p) >= piso)
            .collect();
        let outros: Vec<(PlayerId, &Player, Position)> = titulares
            .iter()
            .copied()
            .filter(|&(id, ..)| id != caso.id && !usados.contains(&id))
            .collect();
        let Some(troca) = troca_com_remanejamento(
            world, caso.id, caso.pos, &outros, &livres, urgencia, condicao,
        ) else {
            continue;
        };
        // fora de posicao: so vale se a vaga melhora
        if matches!(caso.motivo, MotivoSugestao::ForaDePosicao(_))
            && troca.classe >= classe(caso.p, caso.pos, rules)
        {
            continue;
        }
        usados.extend([caso.id, troca.entra].into_iter().chain(troca.remaneja));
        out.push(Sugestao {
            troca,
            motivo: caso.motivo,
        });
        if out.len() == MAX_SUGESTOES {
            break;
        }
    }
    out
}

/// O motivo de cansaco ou de posicao de um titular saudavel, se houver.
fn motivo_em_campo(
    p: &Player,
    pos: Position,
    cond: u8,
    limite: u8,
    rules: &PlayerRulesDef,
) -> Option<MotivoSugestao> {
    if cond < limite {
        return Some(MotivoSugestao::Cansado(cond));
    }
    (pos != Position::Gol && classe(p, pos, rules) >= Classe::Aceitavel)
        .then(|| MotivoSugestao::ForaDePosicao(perda_bps(p, pos, rules)))
}

/// As sugestoes do auxiliar para a escalacao `e` do clube hoje (Tatica e
/// pre-jogo): titulares indisponiveis, cansados ou fora de posicao, cada um
/// com o reserva (ou o remanejamento) que serve na vaga. Goleiro so por
/// goleiro; jogador de linha nunca no gol.
pub fn sugestoes(
    world: &World,
    clube: ClubId,
    regras: &RuleSet,
    e: &Escalacao,
) -> Result<Vec<Sugestao>, CoreError> {
    let rules = &world.regras_jogadores;
    let limite = regras.tatica.condicao_rodizio;
    let mut titulares = Vec::with_capacity(e.starters.len());
    let mut casos = Vec::new();
    for slot in &e.starters {
        let p = world.jogadores.get(slot.jogador)?;
        let Some(pos) = posicao_na_grade(&regras.tatica, slot.celula) else {
            continue;
        };
        titulares.push((slot.jogador, p, pos));
        let cond = p.estado.condicao;
        let motivo = if impedimento(world, clube, slot.jogador)?.is_some() {
            Some(MotivoSugestao::Indisponivel)
        } else {
            motivo_em_campo(p, pos, cond, limite, rules)
        };
        if let Some(motivo) = motivo {
            casos.push(Caso {
                id: slot.jogador,
                p,
                pos,
                motivo,
                condicao: cond,
            });
        }
    }
    let mut reservas = aptos(world, clube)?;
    reservas.retain(|r| e.starters.iter().all(|s| s.jogador != r.0));
    // titular indisponivel nao remaneja
    titulares.retain(|t| {
        casos
            .iter()
            .all(|c| c.id != t.0 || c.motivo != MotivoSugestao::Indisponivel)
    });
    Ok(sugerir(
        world,
        casos,
        &titulares,
        &reservas,
        limite,
        &|_, p| p.estado.condicao,
    ))
}

/// A condicao de cansaco da partida: a de rodizio do conjunto de regras dela.
pub(crate) fn limite_cansaco(world: &World, partida: &MatchState) -> u8 {
    world
        .partidas
        .get(partida.partida)
        .ok()
        .and_then(|f| world.conjunto(&f.regras).ok())
        .map_or(CONDICAO_DE_CANSACO_PADRAO, |r| r.tatica.condicao_rodizio)
}

/// As sugestoes do auxiliar ao vivo para o `lado`: lesionado no sacrificio,
/// cansado, fora de posicao ou defensor pendurado, so com troca disponivel.
/// Sem remanejamento: ao vivo o comando so troca quem sai por quem entra, na
/// mesma vaga, e a sugestao tem de caber num clique.
pub fn sugestoes_ao_vivo(world: &World, estado: &MatchState, lado: usize) -> Vec<Sugestao> {
    let Some(time) = estado.times.get(lado) else {
        return Vec::new();
    };
    if !pode_substituir(estado, time) {
        return Vec::new();
    }
    let rules = &world.regras_jogadores;
    let limite = limite_cansaco(world, estado);
    let condicao = |id: PlayerId, _: &Player| estado.condicao_em_jogo(world, id);
    let mut casos = Vec::new();
    for j in &time.jogadores {
        let Ok(p) = world.jogadores.get(j.id) else {
            continue;
        };
        let cond = condicao(j.id, p);
        let pendurado = matches!(
            j.posicao,
            Position::Zag | Position::Ld | Position::Le | Position::Ala | Position::Vol
        ) && estado.atuacoes.get(&j.id).is_some_and(|a| a.amarelos > 0);
        let motivo = if j.no_sacrificio {
            Some(MotivoSugestao::Indisponivel)
        } else {
            motivo_em_campo(p, j.posicao, cond, limite, rules)
                .or(pendurado.then_some(MotivoSugestao::Pendurado))
        };
        if let Some(motivo) = motivo {
            casos.push(Caso {
                id: j.id,
                p,
                pos: j.posicao,
                motivo,
                condicao: cond,
            });
        }
    }
    let reservas: Vec<(PlayerId, &Player)> = time
        .banco
        .iter()
        .filter_map(|r| Some((r.id, world.jogadores.get(r.id).ok()?)))
        .collect();
    sugerir(world, casos, &[], &reservas, limite, &condicao)
}

/// O quanto um problema pesa: trava o comando ou so avisa.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Gravidade {
    /// Quebra uma regra: o motor recusa o comando.
    Trava,
    /// So e ruim: o tecnico pode confirmar.
    Aviso,
}

/// O que ha de errado.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MotivoProblema {
    /// Titular que nao pode jogar hoje.
    Impedido(Impedimento),
    /// Goleiro numa posicao de linha.
    GoleiroNaLinha,
    /// Jogador de linha no gol.
    LinhaNoGol,
    /// Posicao `Aceitavel` ou `Ruim` na matriz.
    ForaDePosicao(Classe),
    /// A formacao pede mais jogadores na posicao do que o elenco tem que
    /// encaixem (`Natural`/`Boa`).
    FormacaoSemEncaixe,
    /// Ao vivo: sem troca ou sem janela agora.
    SemTroca,
}

/// Um problema de escalacao ou de troca, com a perda de forca (0 se nao se
/// aplica).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Problema {
    pub gravidade: Gravidade,
    pub jogador: Option<PlayerId>,
    pub posicao: Option<Position>,
    pub motivo: MotivoProblema,
    pub perda_bps: u16,
}

impl Problema {
    /// O texto do erro do motor quando o problema trava o comando.
    pub fn motivo_da_trava(&self) -> &'static str {
        match self.motivo {
            MotivoProblema::Impedido(_) => "jogador impedido de jogar",
            MotivoProblema::GoleiroNaLinha => "goleiro numa posicao de linha",
            MotivoProblema::LinhaNoGol => "jogador de linha no gol com goleiro disponivel",
            MotivoProblema::SemTroca => "sem troca ou sem janela agora",
            MotivoProblema::ForaDePosicao(_) | MotivoProblema::FormacaoSemEncaixe => {
                "escalacao invalida"
            }
        }
    }
}

/// O problema de posicao de quem esta em `pos`: goleiro na linha ou linha no
/// gol (trava se ha alternativa: `goleiro_livre` para o gol, `linha_livre`
/// para a linha), ou o aviso de posicao ruim.
fn problema_de_posicao(
    id: PlayerId,
    p: &Player,
    pos: Position,
    rules: &PlayerRulesDef,
    goleiro_livre: bool,
    linha_livre: bool,
) -> Option<Problema> {
    let perda = perda_bps(p, pos, rules);
    let problema = |gravidade, motivo| Problema {
        gravidade,
        jogador: Some(id),
        posicao: Some(pos),
        motivo,
        perda_bps: perda,
    };
    let trava_ou_aviso = |livre: bool| {
        if livre {
            Gravidade::Trava
        } else {
            Gravidade::Aviso
        }
    };
    match classe(p, pos, rules) {
        Classe::Natural | Classe::Boa => None,
        _ if pos == Position::Gol && !eh_goleiro(p) => Some(problema(
            trava_ou_aviso(goleiro_livre),
            MotivoProblema::LinhaNoGol,
        )),
        _ if pos != Position::Gol && eh_goleiro(p) => Some(problema(
            trava_ou_aviso(linha_livre),
            MotivoProblema::GoleiroNaLinha,
        )),
        c => Some(problema(Gravidade::Aviso, MotivoProblema::ForaDePosicao(c))),
    }
}

/// As travas de posicao de `e` hoje, sem olhar a grade: goleiro escalado na
/// linha tendo jogador de linha disponivel fora do XI, e jogador de linha no
/// gol tendo goleiro disponivel. Sem alternativa, viram aviso (emergencia).
fn problemas_do_gol(
    world: &World,
    clube: ClubId,
    e: &Escalacao,
) -> Result<Vec<Problema>, CoreError> {
    let club = world.clubes.get(clube)?;
    let rules = &world.regras_jogadores;
    let titular = |id: PlayerId| e.starters.iter().any(|s| s.jogador == id);
    let (mut goleiro_livre, mut linha_livre) = (false, false);
    for &id in &club.profissionais {
        let p = world.jogadores.get(id)?;
        if !disponivel(world, club, id, p) {
            continue;
        }
        // o goleiro que esta na linha tambem poderia ir para o gol
        let no_gol = e
            .starters
            .iter()
            .any(|s| s.jogador == id && s.celula.is_none());
        if eh_goleiro(p) && !no_gol {
            goleiro_livre = true;
        } else if !eh_goleiro(p) && !titular(id) {
            linha_livre = true;
        }
    }
    let mut out = Vec::new();
    for slot in &e.starters {
        let p = world.jogadores.get(slot.jogador)?;
        let no_gol = slot.celula.is_none();
        if no_gol == eh_goleiro(p) || !do_clube(club, slot.jogador) {
            continue;
        }
        // a perda e a da emergencia; a posicao de linha exata sai da grade
        let pos = if no_gol { Position::Gol } else { Position::Zag };
        if let Some(mut problema) =
            problema_de_posicao(slot.jogador, p, pos, rules, goleiro_livre, linha_livre)
        {
            if !no_gol {
                problema.posicao = None;
            }
            out.push(problema);
        }
    }
    Ok(out)
}

/// So as travas de posicao (goleiro na linha, linha no gol) de `e` hoje; o
/// resto da validade e de `check_escalacao`.
pub(crate) fn travas_de_posicao(
    world: &World,
    clube: ClubId,
    e: &Escalacao,
) -> Result<Option<Problema>, CoreError> {
    Ok(problemas_do_gol(world, clube, e)?
        .into_iter()
        .find(|p| p.gravidade == Gravidade::Trava))
}

/// Todos os problemas de `e` hoje, travas antes dos avisos: titulares
/// impedidos, goleiro na linha, linha no gol, posicoes ruins (com a perda) e a
/// formacao sem quem encaixe. A mesma regra para o usuario, o auxiliar e a
/// IA; o comando que grava a escalacao recusa qualquer trava.
pub fn validar_escalacao(
    world: &World,
    clube: ClubId,
    regras: &RuleSet,
    e: &Escalacao,
) -> Result<Vec<Problema>, CoreError> {
    let rules = &world.regras_jogadores;
    let mut out = Vec::new();
    for slot in &e.starters {
        if let Some(motivo) = impedimento(world, clube, slot.jogador)? {
            out.push(Problema {
                gravidade: Gravidade::Trava,
                jogador: Some(slot.jogador),
                posicao: posicao_na_grade(&regras.tatica, slot.celula),
                motivo: MotivoProblema::Impedido(motivo),
                perda_bps: 0,
            });
        }
    }
    let mut gol = problemas_do_gol(world, clube, e)?;
    for problema in &mut gol {
        if let Some(slot) = e
            .starters
            .iter()
            .find(|s| Some(s.jogador) == problema.jogador)
        {
            problema.posicao = posicao_na_grade(&regras.tatica, slot.celula);
            if let (Some(pos), Ok(p)) = (problema.posicao, world.jogadores.get(slot.jogador)) {
                problema.perda_bps = perda_bps(p, pos, rules);
            }
        }
    }
    let cruzados: Vec<PlayerId> = gol.iter().filter_map(|p| p.jogador).collect();
    out.extend(gol);
    for slot in &e.starters {
        if cruzados.contains(&slot.jogador) {
            continue;
        }
        let Some(pos) = posicao_na_grade(&regras.tatica, slot.celula) else {
            continue;
        };
        let p = world.jogadores.get(slot.jogador)?;
        if let Some(problema) = problema_de_posicao(slot.jogador, p, pos, rules, false, false) {
            out.push(problema);
        }
    }
    // a formacao: posicoes que pedem mais gente do que o elenco tem que encaixe
    if let Some(formacao) = regras.tatica.formacoes.iter().find(|f| f.id == e.formation) {
        let elenco = aptos(world, clube)?;
        let mut pedidas: Vec<(Position, usize)> = Vec::new();
        for &celula in &formacao.celulas {
            if let Some(pos) = posicao_na_grade(&regras.tatica, Some(celula)) {
                match pedidas.iter_mut().find(|(p, _)| *p == pos) {
                    Some((_, n)) => *n += 1,
                    None => pedidas.push((pos, 1)),
                }
            }
        }
        for (pos, n) in pedidas {
            let encaixam = elenco
                .iter()
                .filter(|(_, p)| classe(p, pos, rules) <= Classe::Boa)
                .count();
            if encaixam < n {
                out.push(Problema {
                    gravidade: Gravidade::Aviso,
                    jogador: None,
                    posicao: Some(pos),
                    motivo: MotivoProblema::FormacaoSemEncaixe,
                    perda_bps: 0,
                });
            }
        }
    }
    out.sort_by_key(|p| p.gravidade);
    Ok(out)
}

/// Os problemas de trocar `sai` (em campo) por `entra` (do banco) agora: sem
/// troca ou janela, linha no gol com goleiro no banco, goleiro na linha com
/// jogador de linha no banco (travas), ou a posicao ruim de quem entra
/// (aviso). Quem entra herda a posicao de quem sai.
pub fn validar_troca(
    world: &World,
    estado: &MatchState,
    lado: usize,
    sai: PlayerId,
    entra: PlayerId,
) -> Vec<Problema> {
    let Some(time) = estado.times.get(lado) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    if !pode_substituir(estado, time) {
        out.push(Problema {
            gravidade: Gravidade::Trava,
            jogador: Some(sai),
            posicao: None,
            motivo: MotivoProblema::SemTroca,
            perda_bps: 0,
        });
    }
    let (Some(vaga), Ok(p)) = (
        time.jogadores
            .iter()
            .find(|j| j.id == sai)
            .map(|j| j.posicao),
        world.jogadores.get(entra),
    ) else {
        return out;
    };
    // sem goleiro em campo (expulso), o goleiro que entra vai para o gol, como
    // em `MatchState::substituir`
    let sem_goleiro = !time.jogadores.iter().any(|j| j.posicao == Position::Gol);
    let vaga = if sem_goleiro && eh_goleiro(p) {
        Position::Gol
    } else {
        vaga
    };
    let banco = || {
        time.banco
            .iter()
            .filter(move |r| r.id != entra)
            .filter_map(|r| world.jogadores.get(r.id).ok())
    };
    // com o time ja tendo goleiro, a vaga de linha nao precisa de outro
    let goleiro_livre = banco().any(eh_goleiro);
    let linha_livre = banco().any(|r| !eh_goleiro(r));
    out.extend(problema_de_posicao(
        entra,
        p,
        vaga,
        &world.regras_jogadores,
        goleiro_livre,
        linha_livre,
    ));
    out
}

#[cfg(test)]
mod tests;
