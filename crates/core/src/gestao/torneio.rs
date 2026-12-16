//! FR-60: torneio amistoso criado pelo usuário na pré-temporada.
//!
//! Três ou quatro clubes, em pontos corridos (turno único) ou mata-mata
//! (semifinais e final). Os jogos são amistosos comuns: rendem bilheteria ao
//! mandante e não contam em tabela nem ranking. O campeão ganha moral.
//!
//! Também o convite ([`ConviteTorneio`]): depois da virada um clube da IA
//! de força parecida pode chamar o clube do usuário para o seu torneio de
//! pré-temporada; aceito, vira um torneio como os do usuário, com a sede.

use serde::{Deserialize, Serialize};

use super::ComandoGestao;
use crate::rng::{Sampling, SeedTree};
use crate::{ClubId, Command, CoreError, Date, MatchId, Ref, SystemTag, World};

/// Dias entre as rodadas.
pub const INTERVALO_DIAS: i32 = 3;
/// O convidado recusa quem é mais fraco que ele por mais que isso (força média
/// do elenco, `0..=100`).
pub const FOLGA_DE_FORCA: u8 = 8;
/// Moral do elenco campeão.
const MORAL_CAMPEAO: i64 = 5;
/// Chance, por temporada, de o clube do usuário ser convidado, em
/// pontos-base: metade das pré-temporadas tem um convite.
pub const CONVITE_BPS: u16 = 5_000;
/// O início do torneio do convite: o primeiro dia que serve entre tantos
/// dias depois do convite (a semana para responder) e o limite.
const CONVITE_DIAS: (i32, i32) = (7, 45);
/// Os convidados saem dos clubes de força mais próxima da do usuário.
const CONVITE_CANDIDATOS: usize = 8;
/// O sorteio do convite sob `SystemTag::Financas`, com id = `ClubId` do
/// usuário (1 a 4 são do estádio e do patrocínio).
const PROPOSITO_CONVITE: u32 = 5;

/// Um convite de um clube da IA para o seu torneio de pré-temporada: quatro
/// clubes, em mata-mata, na casa da sede.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ConviteTorneio {
    /// O clube do usuário.
    pub convidado: ClubId,
    pub nome: String,
    pub sede: ClubId,
    /// Os três clubes além da sede, o do usuário inclusive.
    pub convidados: Vec<ClubId>,
    pub inicio: Date,
    /// Último dia para aceitar.
    pub prazo: Date,
}

/// Um torneio amistoso.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TorneioAmistoso {
    pub nome: String,
    /// Manda os jogos de que participa.
    pub sede: ClubId,
    /// O organizador primeiro.
    pub clubes: Vec<ClubId>,
    pub mata_mata: bool,
    pub inicio: Date,
    /// As partidas criadas, em ordem de rodada (no mata-mata, a final entra
    /// depois das semifinais).
    pub partidas: Vec<MatchId>,
    pub campeao: Option<ClubId>,
}

fn invalido<T>(motivo: &'static str) -> Result<T, CoreError> {
    Err(CoreError::AcaoInvalida { motivo })
}

/// Os pares (índices em `clubes`) de cada rodada.
fn rodadas(n: usize, mata_mata: bool) -> Vec<Vec<(usize, usize)>> {
    match (n, mata_mata) {
        (4, true) => vec![vec![(0, 3), (1, 2)]],
        (4, false) => vec![
            vec![(0, 1), (2, 3)],
            vec![(0, 2), (1, 3)],
            vec![(0, 3), (1, 2)],
        ],
        (3, false) => vec![vec![(0, 1)], vec![(0, 2)], vec![(1, 2)]],
        _ => Vec::new(),
    }
}

/// A data da rodada `r` (no mata-mata, a final é a rodada 1).
fn data_da_rodada(inicio: Date, r: usize) -> Result<Date, CoreError> {
    inicio.add_days(INTERVALO_DIAS * i32::try_from(r).map_err(|_| CoreError::InvalidRange)?)
}

/// O convidado aceita? Clube de fora do país, seleção ou bem mais forte recusa.
pub fn aceita(world: &World, organizador: ClubId, convidado: ClubId) -> bool {
    let (Ok(o), Ok(c)) = (world.clubes.get(organizador), world.clubes.get(convidado)) else {
        return false;
    };
    let forca = crate::mercado::sistema::forca_media;
    c.selecao.is_none()
        && o.pais == c.pais
        && forca(world, convidado) <= forca(world, organizador).saturating_add(FOLGA_DE_FORCA)
}

/// Confere o torneio: 3 ou 4 clubes (4 no mata-mata), convidados que aceitam,
/// datas futuras livres para todos e antes do primeiro jogo oficial do
/// organizador na temporada.
pub fn validar(
    world: &World,
    clube: ClubId,
    nome: &str,
    convidados: &[ClubId],
    mata_mata: bool,
    inicio: Date,
) -> Result<(), CoreError> {
    if nome.trim().is_empty() || nome.chars().count() > 40 {
        return invalido("nome do torneio vazio ou longo demais");
    }
    let mut clubes = vec![clube];
    for &c in convidados {
        if clubes.contains(&c) {
            return invalido("clube repetido no torneio");
        }
        clubes.push(c);
    }
    if rodadas(clubes.len(), mata_mata).is_empty() {
        return invalido("o torneio tem 3 ou 4 clubes (4 no mata-mata)");
    }
    if world
        .gestao
        .torneios
        .iter()
        .any(|t| t.campeao.is_none() && t.clubes.contains(&clube))
    {
        return invalido("o clube já tem um torneio em andamento");
    }
    if convidados.iter().any(|&c| !aceita(world, clube, c)) {
        return invalido("um convidado recusou o convite");
    }
    if inicio <= world.data {
        return invalido("data passada");
    }
    let n = if mata_mata { 2 } else { 3 };
    let fim = data_da_rodada(inicio, n - 1)?;
    let oficial = world
        .partidas
        .iter()
        .filter(|(_, f)| f.fase.is_some() && f.resultado.is_none())
        .filter(|(_, f)| f.mandante == clube || f.visitante == clube)
        .map(|(_, f)| f.data)
        .min();
    if oficial.is_some_and(|d| fim >= d) {
        return invalido("o torneio é de pré-temporada: antes do primeiro jogo oficial");
    }
    for r in 0..n {
        let d = data_da_rodada(inicio, r)?;
        if clubes
            .iter()
            .any(|&c| super::amistosos::ocupado(world, c, d))
        {
            return invalido("data ocupada por outro jogo");
        }
    }
    Ok(())
}

/// O torneio novo e as partidas da primeira fase (todas as rodadas, ou as
/// semifinais).
pub fn criar(
    world: &World,
    clube: ClubId,
    nome: &str,
    convidados: &[ClubId],
    mata_mata: bool,
    inicio: Date,
) -> Result<(TorneioAmistoso, Vec<crate::Fixture>), CoreError> {
    let mut clubes = vec![clube];
    clubes.extend_from_slice(convidados);
    let mut jogos = Vec::new();
    for (r, pares) in rodadas(clubes.len(), mata_mata).into_iter().enumerate() {
        let data = data_da_rodada(inicio, r)?;
        for (a, b) in pares {
            jogos.push(jogo(world, clube, clubes[a], clubes[b], data));
        }
    }
    let t = TorneioAmistoso {
        nome: nome.trim().to_owned(),
        sede: clube,
        clubes,
        mata_mata,
        inicio,
        partidas: Vec::new(),
        campeao: None,
    };
    Ok((t, jogos))
}

/// O jogo do torneio: a sede manda quando joga.
fn jogo(world: &World, sede: ClubId, a: ClubId, b: ClubId, data: Date) -> crate::Fixture {
    let (m, v) = if b == sede { (b, a) } else { (a, b) };
    super::amistosos::partida(world, m, v, data)
}

/// Story FR-60: no dia seguinte à virada, talvez um clube da IA do país do
/// usuário, de força parecida, o convide para o seu torneio. Os outros dois
/// convidados saem dos [`CONVITE_CANDIDATOS`] mais próximos em força; a sede
/// é a mais forte dos três, e o torneio termina antes do primeiro jogo
/// oficial do usuário e da sede.
pub fn convite(world: &World, seed: u64) -> Option<ConviteTorneio> {
    let clube = super::clube_do_usuario(world)?;
    let mut rng = SeedTree::stream(
        seed,
        SystemTag::Financas,
        PROPOSITO_CONVITE,
        world.data,
        clube.0,
        None,
    );
    if !rng.chance_bps(CONVITE_BPS).ok()? {
        return None;
    }
    let forca = crate::mercado::sistema::forca_media;
    let (pais, minha) = (world.clubes.get(clube).ok()?.pais, forca(world, clube));
    let mut perto: Vec<(u8, ClubId)> = world
        .gestao
        .financas
        .keys()
        .filter(|&&c| c != clube)
        .filter(|&&c| {
            world
                .clubes
                .get(c)
                .is_ok_and(|k| k.selecao.is_none() && k.pais == pais)
        })
        .map(|&c| (forca(world, c).abs_diff(minha), c))
        .filter(|&(d, _)| d <= FOLGA_DE_FORCA)
        .collect();
    perto.sort_unstable();
    perto.truncate(CONVITE_CANDIDATOS);
    let mut outros = Vec::new();
    for _ in 0..3 {
        let n = u32::try_from(perto.len()).ok()?;
        let i = rng.below(n).ok()? as usize;
        outros.push(perto.remove(i).1);
    }
    // a sede é a mais forte: assim todos aceitam o convite dela
    outros.sort_by_key(|&c| (std::cmp::Reverse(forca(world, c)), c));
    let sede = outros.remove(0);
    let mut convidados = outros;
    convidados.push(clube);
    let nome_sede = world
        .clubes
        .get(sede)
        .ok()
        .and_then(|k| world.nomes.get(k.nome).ok())
        .unwrap_or_default();
    let nome = format!("Torneio {nome_sede} {}", world.season);
    let oficial = world
        .partidas
        .iter()
        .filter(|(_, f)| f.fase.is_some() && f.resultado.is_none())
        .filter(|(_, f)| f.mandante == clube || f.visitante == clube)
        .map(|(_, f)| f.data)
        .min();
    (CONVITE_DIAS.0..=CONVITE_DIAS.1).find_map(|dias| {
        let inicio = world.data.add_days(dias).ok()?;
        let fim = data_da_rodada(inicio, 1).ok()?;
        let serve = oficial.is_none_or(|d| fim < d)
            && validar(world, sede, &nome, &convidados, true, inicio).is_ok();
        serve.then(|| ConviteTorneio {
            convidado: clube,
            nome: nome.clone(),
            sede,
            convidados: convidados.clone(),
            inicio,
            prazo: inicio.add_days(-1).unwrap_or(inicio),
        })
    })
}

/// O convite em aberto para `clube` hoje (dentro do prazo).
pub fn convite_aberto(world: &World, clube: ClubId) -> Option<&ConviteTorneio> {
    world
        .gestao
        .convite
        .as_ref()
        .filter(|c| c.convidado == clube && c.prazo >= world.data)
}

/// Confere a resposta: há convite em aberto e, para aceitar, o torneio
/// ainda cabe nas datas de todos.
pub fn validar_resposta(world: &World, clube: ClubId, aceitar: bool) -> Result<(), CoreError> {
    let Some(c) = convite_aberto(world, clube) else {
        return invalido("sem convite em aberto");
    };
    if aceitar {
        validar(world, c.sede, &c.nome, &c.convidados, true, c.inicio)?;
    }
    Ok(())
}

/// Os comandos da resposta: aceito, nasce o torneio da sede; nos dois casos
/// o convite sai.
pub fn responder(world: &World, clube: ClubId, aceitar: bool) -> Vec<Command> {
    let Some(c) = convite_aberto(world, clube) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    if aceitar && let Ok(t) = criar(world, c.sede, &c.nome, &c.convidados, true, c.inicio) {
        out.push(Command::Gestao(ComandoGestao::CriarTorneio(Box::new(t))));
    }
    out.push(Command::Gestao(ComandoGestao::Convite {
        clube,
        convite: None,
    }));
    out
}

/// Uma linha da classificação do torneio.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LinhaTorneio {
    pub clube: ClubId,
    pub pontos: u16,
    pub jogos: u16,
    pub saldo: i32,
    pub gols: u16,
}

/// A classificação dos jogos já disputados: pontos, saldo, gols e a ordem de
/// inscrição.
pub fn classificacao(world: &World, t: &TorneioAmistoso) -> Vec<LinhaTorneio> {
    let mut linhas: Vec<LinhaTorneio> = t
        .clubes
        .iter()
        .map(|&clube| LinhaTorneio {
            clube,
            pontos: 0,
            jogos: 0,
            saldo: 0,
            gols: 0,
        })
        .collect();
    for f in t
        .partidas
        .iter()
        .filter_map(|&id| world.partidas.get(id).ok())
    {
        let Some(r) = f.resultado else { continue };
        for (c, pro, contra) in [
            (f.mandante, r.gols_mandante, r.gols_visitante),
            (f.visitante, r.gols_visitante, r.gols_mandante),
        ] {
            if let Some(l) = linhas.iter_mut().find(|l| l.clube == c) {
                l.jogos += 1;
                l.gols += u16::from(pro);
                l.saldo += i32::from(pro) - i32::from(contra);
                l.pontos += match pro.cmp(&contra) {
                    std::cmp::Ordering::Greater => 3,
                    std::cmp::Ordering::Equal => 1,
                    std::cmp::Ordering::Less => 0,
                };
            }
        }
    }
    // ordenacao estavel: o empate total fica na ordem de inscricao
    linhas.sort_by_key(|l| std::cmp::Reverse((l.pontos, l.saldo, l.gols)));
    linhas
}

/// O vencedor de um jogo encerrado; no empate, o mandante.
// ponytail: amistoso nao tem penaltis; disputa no mata-mata se pedirem
fn vencedor(world: &World, id: MatchId) -> Option<ClubId> {
    let f = world.partidas.get(id).ok()?;
    let r = f.resultado?;
    Some(if r.gols_visitante > r.gols_mandante {
        f.visitante
    } else {
        f.mandante
    })
}

/// Todo dia, na etapa `Club`: tira o convite vencido, abre a final do
/// mata-mata e fecha o torneio encerrado, com a moral do campeão.
pub fn diario(world: &World, out: &mut Vec<Command>) {
    if let Some(c) = &world.gestao.convite
        && c.prazo < world.data
    {
        out.push(Command::Gestao(ComandoGestao::Convite {
            clube: c.convidado,
            convite: None,
        }));
    }
    for (i, t) in world.gestao.torneios.iter().enumerate() {
        if t.campeao.is_some() || t.partidas.is_empty() {
            continue;
        }
        let jogados = t
            .partidas
            .iter()
            .all(|&id| world.partidas.get(id).is_ok_and(|f| f.resultado.is_some()));
        if !jogados {
            continue;
        }
        let campeao = if t.mata_mata {
            match t.partidas.as_slice() {
                [a, b] => {
                    let (Some(x), Some(y)) = (vencedor(world, *a), vencedor(world, *b)) else {
                        continue;
                    };
                    let Ok(data) = data_da_rodada(t.inicio, 1) else {
                        continue;
                    };
                    let f = jogo(world, t.sede, x, y, data);
                    out.push(Command::Gestao(ComandoGestao::TorneioPartida {
                        torneio: i,
                        partida: Box::new(f),
                    }));
                    continue;
                }
                [.., final_] => vencedor(world, *final_),
                [] => None,
            }
        } else {
            classificacao(world, t).first().map(|l| l.clube)
        };
        let Some(campeao) = campeao else { continue };
        out.push(Command::Gestao(ComandoGestao::TorneioCampeao {
            torneio: i,
            campeao,
        }));
        if let Ok(c) = world.clubes.get(campeao) {
            out.extend(c.profissionais.iter().map(|&j| Command::DeltaMoral {
                jogador: Ref::Id(j),
                delta: MORAL_CAMPEAO,
            }));
        }
    }
}
