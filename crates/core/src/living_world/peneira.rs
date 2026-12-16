//! Story 19.2 (AD-22): a peneira anual da base. Na data das regras, o clube
//! do usuário avalia de 3 a 5 jovens de 16 a 20 anos (alguns estrangeiros,
//! mais quanto melhor a base, o CT e a divisão) e escolhe quem entra nos
//! juniores, até o teto da academia. Sem resposta no prazo, a política padrão
//! aprova os de maior potencial que couberem.

use serde::{Deserialize, Serialize};
use uaifoot_rules::RegrasPeneira;

use super::aging::{evoluir, nomes_por_nacao, potencial_da_base, regen};
use crate::gestao::{clube_do_usuario, estadio, financas};
use crate::mercado::{Assunto, ComandoMercado};
use crate::rng::{Sampling, SeedTree};
use crate::{ClubId, Command, CoreError, Date, NationId, Player, SystemTag, World};

const PROPOSITO_CANDIDATOS: u32 = 1;

/// Um jovem avaliado na peneira; vira atleta só se aprovado.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Candidato {
    pub nome: String,
    pub jogador: Player,
}

/// A peneira aberta do clube do usuário.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Peneira {
    pub clube: ClubId,
    pub candidatos: Vec<Candidato>,
}

/// As regras da peneira: as do [`RuleSet`](crate::rules::RuleSet) de menor `id`.
pub fn regras(world: &World) -> RegrasPeneira {
    world
        .regras
        .values()
        .next()
        .map(|r| r.clubes.peneira.clone())
        .unwrap_or_default()
}

/// O teto de juniores da academia do clube.
pub fn teto(world: &World, clube: ClubId) -> usize {
    let r = regras(world);
    let base = estadio::estadio(world, clube).base;
    usize::from(r.teto_juniores) + usize::from(r.teto_por_nivel) * usize::from(base)
}

/// Quantos candidatos ainda cabem nos juniores.
pub fn vagas(world: &World, clube: ClubId) -> usize {
    let juniores = world.clubes.get(clube).map_or(0, |c| c.juniores.len());
    teto(world, clube).saturating_sub(juniores)
}

/// A chance de cada candidato ser estrangeiro, em pontos-base.
pub fn chance_estrangeiro_bps(world: &World, clube: ClubId) -> u16 {
    let r = regras(world);
    let e = estadio::estadio(world, clube);
    let niveis = u32::from(e.base) + u32::from(e.ct);
    let acima = u32::from(5u8.saturating_sub(financas::divisao(world, clube)));
    let bps = u32::from(r.estrangeiro_bps)
        + niveis * u32::from(r.estrangeiro_nivel_bps)
        + acima * u32::from(r.estrangeiro_divisao_bps);
    bps.min(10_000) as u16
}

/// Abre a peneira no dia das regras, com o item na Caixa.
pub(crate) fn dia(world: &World, seed: u64, out: &mut Vec<Command>) {
    let r = regras(world);
    let Some(clube) = clube_do_usuario(world) else {
        return;
    };
    let hoje = (world.data.month(), world.data.day());
    if !r.ativa || hoje != r.dia || world.mercado.peneira.is_some() {
        return;
    }
    let Ok(candidatos) = candidatos(world, seed, clube) else {
        return;
    };
    if candidatos.is_empty() {
        return;
    }
    out.push(Command::Mercado(ComandoMercado::AbrirPeneira(Box::new(
        Peneira { clube, candidatos },
    ))));
    out.push(Command::Mercado(ComandoMercado::AbrirItem {
        assunto: Assunto::Peneira,
        opcoes: Assunto::Peneira.opcoes().0,
        padrao: Assunto::Peneira.opcoes().1,
        urgente: false,
    }));
}

/// Os jovens da peneira: moldados num atleta do elenco (posições), com o
/// potencial da base do clube e os anos a mais já evoluídos.
fn candidatos(world: &World, seed: u64, clube: ClubId) -> Result<Vec<Candidato>, CoreError> {
    let r = regras(world);
    let c = world.clubes.get(clube)?;
    let nomes = nomes_por_nacao(world);
    // os estrangeiros vêm dos outros países ativos (épico 18); sem outro
    // ativo, de qualquer seleção do pack. País sem atletas no mundo empresta
    // os nomes do país do clube.
    let mut fora: Vec<NationId> = world
        .recorte
        .paises_ativos
        .iter()
        .copied()
        .filter(|&n| n != c.pais)
        .collect();
    if fora.is_empty() {
        let todos: std::collections::BTreeSet<NationId> = world
            .selecoes
            .iter()
            .map(|(n, _)| n)
            .chain(world.clubes.iter().map(|(_, k)| k.pais))
            .chain(nomes.keys().copied())
            .collect();
        fora = todos.into_iter().filter(|&n| n != c.pais).collect();
    }
    let mut rng = SeedTree::stream(
        seed,
        SystemTag::Peneira,
        PROPOSITO_CANDIDATOS,
        world.data,
        clube.0,
        None,
    );
    let (min, max) = (r.candidatos.0.min(r.candidatos.1), r.candidatos.1);
    let n = rng.range_inclusive(i32::from(min), i32::from(max))?;
    let chance = chance_estrangeiro_bps(world, clube);
    let elenco = u32::try_from(c.profissionais.len()).map_err(|_| CoreError::InvalidRange)?;
    let mut out = Vec::new();
    for _ in 0..n {
        let molde = c
            .profissionais
            .get(rng.below(elenco)? as usize)
            .ok_or(CoreError::InvalidRange)?;
        let molde = world.jogadores.get(*molde)?;
        let estrangeiro = rng.chance_bps(chance)? && !fora.is_empty();
        let pais = if estrangeiro {
            let i = rng.below(u32::try_from(fora.len()).map_err(|_| CoreError::InvalidRange)?)?;
            *fora.get(i as usize).ok_or(CoreError::InvalidRange)?
        } else {
            c.pais
        };
        let Some(lista) = nomes
            .get(&pais)
            .or_else(|| nomes.get(&c.pais))
            .or_else(|| nomes.get(&molde.pais))
        else {
            continue;
        };
        let (nome, mut jogador) = regen(world, molde, lista, &mut rng)?;
        let idade = rng.range_inclusive(i32::from(r.idade.0), i32::from(r.idade.1))?;
        jogador.pais = pais;
        jogador.no_exterior = false;
        jogador.nascimento = Date::new(world.data.year() - idade, 1, 1)?;
        jogador.potencial = potencial_da_base(world, clube, jogador.potencial);
        // o regen nasce com 16: cada ano a mais já vem evoluído
        for a in 16..idade {
            jogador.atributos = evoluir(&jogador, a as u8, &mut rng)?;
        }
        out.push(Candidato { nome, jogador });
    }
    Ok(out)
}

/// A política padrão: os de maior potencial (o mais novo no empate) que
/// couberem nos juniores.
pub fn escolha_padrao(world: &World, p: &Peneira) -> Vec<u8> {
    let mut ordem: Vec<(u8, usize)> = p
        .candidatos
        .iter()
        .enumerate()
        .map(|(i, c)| (c.jogador.potencial, i))
        .collect();
    ordem.sort_by_key(|&(pot, i)| {
        let nasc = p.candidatos[i].jogador.nascimento;
        (std::cmp::Reverse(pot), std::cmp::Reverse(nasc), i)
    });
    let mut v: Vec<u8> = ordem
        .into_iter()
        .take(vagas(world, p.clube))
        .filter_map(|(_, i)| u8::try_from(i).ok())
        .collect();
    v.sort_unstable();
    v
}

/// A escolha cabe? Índices válidos, sem repetir, até as vagas.
pub fn validar(world: &World, escolhidos: &[u8]) -> Result<(), CoreError> {
    let invalido = |motivo| Err(CoreError::AcaoInvalida { motivo });
    let Some(p) = &world.mercado.peneira else {
        return invalido("nenhuma peneira aberta");
    };
    if Some(p.clube) != clube_do_usuario(world) {
        return invalido("a peneira é de outro clube");
    }
    let mut v = escolhidos.to_vec();
    v.sort_unstable();
    v.dedup();
    if v.len() != escolhidos.len() || v.iter().any(|&i| usize::from(i) >= p.candidatos.len()) {
        return invalido("candidato inválido");
    }
    if v.len() > vagas(world, p.clube) {
        return invalido("acima do teto de juniores da academia");
    }
    Ok(())
}

/// Os aprovados entram nos juniores; a peneira fecha.
pub fn comandos(world: &World, escolhidos: &[u8]) -> Vec<Command> {
    let Some(p) = &world.mercado.peneira else {
        return Vec::new();
    };
    let mut out: Vec<Command> = escolhidos
        .iter()
        .filter_map(|&i| p.candidatos.get(usize::from(i)))
        .map(|c| Command::CriarRegen {
            clube: Some(p.clube),
            profissional: false,
            nome: c.nome.clone(),
            jogador: Box::new(c.jogador.clone()),
        })
        .collect();
    out.push(Command::Mercado(ComandoMercado::FecharPeneira));
    out
}
