//! Stories 10.1 e 10.2, na versao anual: na virada cada atleta evolui (ou
//! declina) pela idade rumo ao potencial oculto, os veteranos penduram as
//! chuteiras, um jovem repoe cada um dos clubes e os juniores maduros sobem.
//!
//! ponytail: um passo por temporada, com a curva e as chances fixas aqui; passo
//! periodico no estagio `Club` e tabela no `RuleSet` quando o balanceamento pedir.

use std::collections::BTreeMap;

use uaifoot_rules::Familiarity;

use crate::rng::Sampling;
use crate::rng::SeedTree;
use crate::{
    Attributes, ClubId, Command, CoreError, Date, NameId, NationId, Player, PlayerId, PlayerState,
    SeasonRatingStats, Setor, SystemTag, World,
};

const PROPOSITO_EVOLUCAO: u32 = 1;
const PROPOSITO_APOSENTADORIA: u32 = 2;
const PROPOSITO_REGEN: u32 = 3;
/// Story 12.2: os jovens a mais da base de cada clube (id = `ClubId`).
const PROPOSITO_BASE: u32 = 4;

/// Idade a partir da qual o junior sobe ao profissional.
pub const IDADE_PROMOCAO: u8 = 19;
/// Com menos profissionais que isso, o jovem que repoe ja sobe direto.
pub const ELENCO_MINIMO: usize = 22;

/// Delta anual `(tecnico e mental, fisico)` por idade. A formação acaba aos
/// 23, como o treino ([`crate::gestao::treino::IDADE_MAX_BONUS`]); depois só
/// jogar faz subir ([`ganho_por_jogar`]). Até 16/12/2026 os 24 anos ainda
/// davam +1, e com o ganho por jogar a divisão 1 passava da faixa de ±4.
pub fn delta_por_idade(idade: u8) -> (i32, i32) {
    match idade {
        0..=19 => (3, 3),
        20..=21 => (2, 2),
        22..=23 => (1, 1),
        24..=29 => (0, 0),
        30..=31 => (0, -1),
        32..=33 => (-1, -2),
        _ => (-1, -3),
    }
}

/// Chance de aposentar, em pontos-base. Goleiro joga dois anos a mais.
pub fn chance_aposentar_bps(idade: u8, goleiro: bool) -> u16 {
    let idade = if goleiro {
        idade.saturating_sub(2)
    } else {
        idade
    };
    match idade {
        0..=32 => 0,
        33 => 1_500,
        34 => 3_000,
        35 => 5_000,
        36 => 7_000,
        _ => 10_000,
    }
}

fn atributo(valor: u8, delta: i32, teto: u8) -> u8 {
    let novo = i32::from(valor) + delta;
    // ganho nao passa do potencial (nem rebaixa quem ja esta acima dele)
    let novo = if delta > 0 {
        novo.min(i32::from(teto.max(valor)))
    } else {
        novo
    };
    novo.clamp(1, 99) as u8
}

/// Média da temporada (em centésimos) a partir da qual jogar bem rende +1 a
/// mais na virada: 7,00 (a nota base de um jogo é 5,50, `notas.base`).
pub const NOTA_EVOLUCAO: u16 = 700;
/// Jogos avaliados mínimos para a média de [`NOTA_EVOLUCAO`] contar.
pub const JOGOS_NOTA_EVOLUCAO: u16 = 5;
/// Chance de o atleta já formado (acima de
/// [`crate::gestao::treino::IDADE_MAX_BONUS`]) que jogou a temporada subir +1,
/// em pontos-base. Calibrada no teste de 20 temporadas (pack de amostra,
/// seeds 42, 1 e 7, 16/12/2026, base com a frente G): com 50% a divisão 1
/// passava 5 pontos do nível inicial por volta de 2035 (seeds 42 e 7), quando
/// o elenco do pack chega perto do potencial; com 30% fica em +4 a +5. Com
/// 20% ou 25%, ou somando no máximo +1 ao formado, a faixa não melhora.
// ponytail: constante aqui como a curva de idade; vai para o `RuleSet` (campo
// novo no save, com passo de migração) quando o balanceamento pedir
pub const CHANCE_JOGAR_FORMADO_BPS: u16 = 3_000;

/// O ganho por jogar na temporada (story 10.10, decisão de 16/12/2026), somado
/// ao delta da idade nos atributos técnicos e mentais: +1 com ao menos
/// `min_jogos` jogos avaliados (o `notas.min_jogos_media_temporada` do
/// `RuleSet`, 10 no pack de amostra) e +1 com média de [`NOTA_EVOLUCAO`].
/// Vale em qualquer idade até a aposentadoria: o treino e a idade só formam
/// até os 23 ([`crate::gestao::treino::IDADE_MAX_BONUS`]); depois, quem joga
/// segue subindo (em [`CHANCE_JOGAR_FORMADO_BPS`] das temporadas) enquanto
/// tiver espaço até o potencial, o teto de [`atributo`]. No veterano o ganho
/// compensa parte do declínio da idade.
pub fn ganho_por_jogar(
    p: &Player,
    idade: u8,
    min_jogos: u16,
    rng: &mut impl Sampling,
) -> Result<i32, CoreError> {
    let n = &p.notas_temporada;
    let formado = idade > crate::gestao::treino::IDADE_MAX_BONUS;
    let jogou =
        n.jogos_avaliados >= min_jogos && (!formado || rng.chance_bps(CHANCE_JOGAR_FORMADO_BPS)?);
    let bem = n
        .media_centesimos(JOGOS_NOTA_EVOLUCAO)
        .is_some_and(|m| m >= NOTA_EVOLUCAO);
    Ok(i32::from(jogou) + i32::from(bem))
}

/// Os atributos de `p` depois de um ano, aos `idade` anos; `min_jogos` é o de
/// [`ganho_por_jogar`].
pub fn evoluir(
    p: &Player,
    idade: u8,
    min_jogos: u16,
    rng: &mut impl Sampling,
) -> Result<Attributes, CoreError> {
    let (mut base, fisico) = delta_por_idade(idade);
    base += ganho_por_jogar(p, idade, min_jogos, rng)?;
    let goleiro = delta_por_idade(idade.saturating_sub(2)).0;
    let teto = p.potencial;
    let mut a = p.atributos;
    let mut passo = |v: &mut u8, d: i32| -> Result<(), CoreError> {
        *v = atributo(*v, d + rng.range_inclusive(-1, 1)?, teto);
        Ok(())
    };
    let t = &mut a.tecnicos;
    for v in [
        &mut t.finalizacao,
        &mut t.passe,
        &mut t.drible,
        &mut t.cruzamento,
        &mut t.desarme,
        &mut t.cabeceio,
    ] {
        passo(v, base)?;
    }
    let m = &mut a.mentais;
    // experiencia: a cabeca nao declina com a idade
    for v in [
        &mut m.posicionamento,
        &mut m.decisao,
        &mut m.lideranca,
        &mut m.temperamento,
    ] {
        passo(v, base.max(0))?;
    }
    let f = &mut a.fisicos;
    for v in [&mut f.velocidade, &mut f.resistencia, &mut f.forca] {
        passo(v, fisico)?;
    }
    let g = &mut a.goleiro;
    for v in [&mut g.reflexo, &mut g.posicionamento, &mut g.saida_do_gol] {
        passo(v, goleiro)?;
    }
    Ok(a)
}

/// Os sobrenomes e prenomes ja usados por atletas de cada nacao.
pub(crate) fn nomes_por_nacao(world: &World) -> BTreeMap<NationId, Vec<NameId>> {
    let mut m: BTreeMap<NationId, Vec<NameId>> = BTreeMap::new();
    for (_, p) in world.jogadores.iter() {
        m.entry(p.pais).or_default().push(p.nome);
    }
    m
}

pub(crate) fn nome_novo(
    world: &World,
    nomes: &[NameId],
    rng: &mut impl Sampling,
) -> Result<String, CoreError> {
    let mut parte = |primeiro: bool| -> Result<String, CoreError> {
        let n = u32::try_from(nomes.len()).map_err(|_| CoreError::InvalidRange)?;
        let id = *nomes
            .get(rng.below(n)? as usize)
            .ok_or(CoreError::InvalidRange)?;
        let nome = world.nomes.get(id)?;
        let mut tokens = nome.split_whitespace();
        let t = if primeiro {
            tokens.next()
        } else {
            tokens.last()
        };
        Ok(t.unwrap_or(nome).to_owned())
    };
    Ok(format!("{} {}", parte(true)?, parte(false)?))
}

/// O jovem de 16 ou 17 anos que repoe `velho`: mesma nacao e posicoes,
/// atributos modestos e um potencial perto do dele.
pub(crate) fn regen(
    world: &World,
    velho: &Player,
    nomes: &[NameId],
    rng: &mut impl Sampling,
) -> Result<(String, Player), CoreError> {
    let nome = nome_novo(world, nomes, rng)?;
    let idade = rng.range_inclusive(16, 17)?;
    let nascimento = Date::new(
        world.data.year() - idade,
        rng.range_inclusive(1, 12)? as u8,
        rng.range_inclusive(1, 28)? as u8,
    )?;
    let r = crate::gestao::estadio::regras(world);
    let (menos, mais) = r.regen_potencial;
    let sorteio = rng.range_inclusive(i32::from(menos), i32::from(mais))?;
    let potencial = (i32::from(velho.potencial) + sorteio).clamp(30, 95);
    // distância fixa, não fração: a idade soma o mesmo em todos, e com 72%
    // o regen de potencial baixo chegava ao teto aos 23 e o de alto não
    let base = potencial - i32::from(r.regen_inicio_abaixo);
    let goleiro = velho.setor() == Some(Setor::Goleiro);
    let mut a = velho.atributos;
    let mut sortear = |v: &mut u8, b: i32| -> Result<(), CoreError> {
        *v = (b + rng.range_inclusive(-6, 6)?).clamp(1, 99) as u8;
        Ok(())
    };
    let (tec, gol) = if goleiro {
        (base / 3, base)
    } else {
        (base, base / 4)
    };
    let t = &mut a.tecnicos;
    for v in [
        &mut t.finalizacao,
        &mut t.passe,
        &mut t.drible,
        &mut t.cruzamento,
        &mut t.desarme,
        &mut t.cabeceio,
    ] {
        sortear(v, tec)?;
    }
    let m = &mut a.mentais;
    for v in [
        &mut m.posicionamento,
        &mut m.decisao,
        &mut m.lideranca,
        &mut m.temperamento,
    ] {
        sortear(v, base)?;
    }
    let f = &mut a.fisicos;
    for v in [&mut f.velocidade, &mut f.resistencia, &mut f.forca] {
        sortear(v, base)?;
    }
    let g = &mut a.goleiro;
    for v in [&mut g.reflexo, &mut g.posicionamento, &mut g.saida_do_gol] {
        sortear(v, gol)?;
    }
    let posicoes = velho
        .posicoes
        .iter()
        .filter(|&(_, &f)| f == Familiarity::Natural)
        .map(|(&p, &f)| (p, f))
        .collect();
    let player = Player {
        origem: None,
        nome: velho.nome,
        pais: velho.pais,
        nascimento,
        atributos: a,
        potencial: potencial as u8,
        caracteristicas: Vec::new(),
        posicoes,
        estado: PlayerState {
            moral: rng.range_inclusive(55, 75)? as u8,
            condicao: 100,
            forma: 50,
            lesao: 0,
            suspensao: 0,
            amarelos: 0,
            lesao_desde: None,
            suspensao_desde: None,
            craque_bicho_dobrado: false,
            atuou_no_dia: None,
        },
        notas_temporada: SeasonRatingStats::default(),
        no_exterior: velho.no_exterior,
        aposentado: false,
    };
    Ok((nome, player))
}

/// Os comandos da virada: evolucao, aposentadorias, reposicoes e promocoes.
pub fn envelhecer(world: &World, seed: u64) -> Result<Vec<Command>, CoreError> {
    let mut clube_de: BTreeMap<PlayerId, (ClubId, bool)> = BTreeMap::new();
    for (id, c) in world.clubes.iter() {
        if c.selecao.is_some() {
            continue;
        }
        clube_de.extend(c.profissionais.iter().map(|&p| (p, (id, true))));
        clube_de.extend(c.juniores.iter().map(|&p| (p, (id, false))));
    }
    let mut profissionais: BTreeMap<ClubId, usize> = world
        .clubes
        .iter()
        .map(|(id, c)| (id, c.profissionais.len()))
        .collect();
    let maximo = usize::from(crate::mercado::regras(world).elenco_maximo);
    let nomes = nomes_por_nacao(world);
    let stream = |proposito, id: PlayerId| {
        SeedTree::stream(seed, SystemTag::Clube, proposito, world.data, id.0, None)
    };
    let min_jogos = world.conjunto("padrao")?.notas.min_jogos_media_temporada;
    let mut commands = Vec::new();
    for (id, p) in world.jogadores.iter() {
        if p.aposentado {
            continue;
        }
        let clube = clube_de.get(&id).copied();
        // sem clube e sem ser do exterior: o agente livre do pack fica como
        // esta; o do mercado (liberado por um clube) envelhece e se aposenta.
        // Antes o liberado nunca se aposentava: o mercado virava um asilo de
        // veteranos que a IA nao quer. Ninguem o repoe (story 10.10): o jovem
        // nascia livre com o potencial do veterano de divisao de cima e os
        // clubes da divisao 5 o contratavam de graca, subindo o nivel dela.
        let livre = world.mercado.livres.contains(&id);
        if clube.is_none() && !p.no_exterior && !livre {
            continue;
        }
        let idade = p.idade_em(world.data);
        let goleiro = p.setor() == Some(Setor::Goleiro);
        let mut rng = stream(PROPOSITO_APOSENTADORIA, id);
        if rng.chance_bps(chance_aposentar_bps(idade, goleiro))? {
            commands.push(Command::AposentarJogador { jogador: id });
            if livre && clube.is_none() {
                continue;
            }
            let Some(nomes) = nomes.get(&p.pais) else {
                continue;
            };
            let mut rng = stream(PROPOSITO_REGEN, id);
            let (nome, mut jogador) = regen(world, p, nomes, &mut rng)?;
            if let Some((c, _)) = clube {
                jogador.potencial = potencial_da_base(world, c, jogador.potencial);
            }
            let profissional = match clube {
                Some((c, era_pro)) => {
                    let n = profissionais.entry(c).or_default();
                    if era_pro {
                        *n = n.saturating_sub(1);
                    }
                    let sobe = *n < ELENCO_MINIMO;
                    *n += usize::from(sobe);
                    sobe
                }
                None => false,
            };
            commands.push(Command::CriarRegen {
                clube: clube.map(|(c, _)| c),
                profissional,
                nome,
                jogador: Box::new(jogador),
            });
            continue;
        }
        let mut rng = stream(PROPOSITO_EVOLUCAO, id);
        let atributos = evoluir(p, idade, min_jogos, &mut rng)?;
        // story 10.4: o treino da temporada soma ao ano
        let atributos = crate::bonus_de_treino(world, id, p, atributos);
        if atributos != p.atributos {
            commands.push(Command::EvoluirJogador {
                jogador: id,
                atributos: Box::new(atributos),
            });
        }
        // sobe so com vaga no elenco profissional: a IA completa o elenco com
        // livres o ano todo, e a promocao da virada o estourava
        if let Some((c, false)) = clube
            && idade >= IDADE_PROMOCAO
        {
            let n = profissionais.entry(c).or_default();
            if *n < maximo {
                *n += 1;
                commands.push(Command::PromoverJunior {
                    clube: c,
                    jogador: id,
                });
            }
        }
    }
    base(world, seed, &nomes, &mut commands)?;
    Ok(commands)
}

/// Story 12.2: a base melhora o potencial dos jovens do clube.
pub(crate) fn potencial_da_base(world: &World, clube: ClubId, potencial: u8) -> u8 {
    let r = crate::gestao::estadio::regras(world);
    let nivel = crate::gestao::estadio::estadio(world, clube).base;
    potencial
        .saturating_add(nivel.saturating_mul(r.base_potencial))
        .min(95)
}

/// Story 12.2: cada nível de base revela juniores a mais na virada, moldados
/// num atleta do elenco sorteado.
fn base(
    world: &World,
    seed: u64,
    nomes: &BTreeMap<crate::NationId, Vec<NameId>>,
    commands: &mut Vec<Command>,
) -> Result<(), CoreError> {
    let r = crate::gestao::estadio::regras(world);
    for (&clube, e) in &world.gestao.estadios {
        let n = e.base.saturating_mul(r.base_juniores);
        let Ok(c) = world.clubes.get(clube) else {
            continue;
        };
        if n == 0 || c.profissionais.is_empty() {
            continue;
        }
        let mut rng = SeedTree::stream(
            seed,
            SystemTag::Clube,
            PROPOSITO_BASE,
            world.data,
            clube.0,
            None,
        );
        for _ in 0..n {
            let i = rng.below(c.profissionais.len() as u32)? as usize;
            let Ok(molde) = world.jogadores.get(c.profissionais[i]) else {
                continue;
            };
            let Some(nomes) = nomes.get(&molde.pais) else {
                continue;
            };
            let (nome, mut jogador) = regen(world, molde, nomes, &mut rng)?;
            jogador.potencial = potencial_da_base(world, clube, jogador.potencial);
            commands.push(Command::CriarRegen {
                clube: Some(clube),
                profissional: false,
                nome,
                jogador: Box::new(jogador),
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curva_sobe_estabiliza_e_cai() {
        assert!(delta_por_idade(18).0 > delta_por_idade(23).0);
        assert_eq!(delta_por_idade(27), (0, 0));
        // a formação acaba aos 23, como o treino
        assert_eq!(delta_por_idade(23), (1, 1));
        assert_eq!(delta_por_idade(24), (0, 0));
        assert!(delta_por_idade(35).1 < 0);
    }

    #[test]
    fn ganho_respeita_o_potencial_e_a_escala() {
        assert_eq!(atributo(60, 3, 61), 61);
        // acima do potencial nao rebaixa, so nao cresce
        assert_eq!(atributo(70, 3, 61), 70);
        assert_eq!(atributo(2, -5, 50), 1);
        assert_eq!(atributo(98, 5, 99), 99);
    }

    /// Story 10.10: jogar faz subir em qualquer idade; o formado sobe em
    /// 30% das temporadas jogadas, e jogar bem soma sempre.
    #[test]
    fn jogar_faz_subir_ate_a_aposentadoria() -> Result<(), CoreError> {
        let w = crate::match_sim::tests::world()?;
        let mut p = w.jogadores.get(PlayerId(0))?.clone();
        let rng = |i| SeedTree::stream(1, SystemTag::Clube, PROPOSITO_EVOLUCAO, w.data, i, None);
        assert_eq!(ganho_por_jogar(&p, 20, 10, &mut rng(0))?, 0);
        // dez jogos com média 6,00
        p.notas_temporada.jogos_avaliados = 10;
        p.notas_temporada.soma_meias_estrelas = 10 * 12;
        assert_eq!(ganho_por_jogar(&p, 20, 10, &mut rng(0))?, 1);
        assert_eq!(ganho_por_jogar(&p, 20, 11, &mut rng(0))?, 0);
        let mut sobe = 0;
        for i in 0..1_000 {
            sobe += ganho_por_jogar(&p, 34, 10, &mut rng(i))?;
        }
        assert!((200..=400).contains(&sobe), "{sobe} de 1000");
        // média 7,00: +1 a mais, também no veterano
        p.notas_temporada.soma_meias_estrelas = 10 * 14;
        assert_eq!(ganho_por_jogar(&p, 20, 10, &mut rng(0))?, 2);
        assert!(ganho_por_jogar(&p, 34, 10, &mut rng(0))? >= 1);
        Ok(())
    }

    /// A virada zera os jogos e a média da temporada, e mantém a forma.
    #[test]
    fn a_virada_zera_a_conta_da_temporada() -> Result<(), CoreError> {
        let mut w = crate::match_sim::tests::world()?;
        let id = PlayerId(0);
        for _ in 0..3 {
            w.jogadores.get_mut(id)?.notas_temporada.registrar(Some(14));
        }
        let temporada = w.season + 1;
        crate::apply(&mut w, Command::AdvanceSeason { temporada })?;
        let n = &w.jogadores.get(id)?.notas_temporada;
        assert_eq!((n.jogos_avaliados, n.soma_meias_estrelas), (0, 0));
        assert_eq!(n.ultimas_notas_validas, vec![14; 3]);
        Ok(())
    }

    /// O liberado do mercado envelhece e se aposenta, sem jovem que o reponha
    /// (story 10.10); sem vaga no elenco, o júnior de 19 espera.
    #[test]
    fn livre_se_aposenta_e_junior_so_sobe_com_vaga() -> Result<(), CoreError> {
        let mut w = crate::match_sim::tests::world()?;
        w.ids.player = 1_000;
        let velho = PlayerId(0);
        crate::apply(
            &mut w,
            Command::Mercado(crate::mercado::ComandoMercado::Liberar { jogador: velho }),
        )?;
        // o fixture nao tem contratos: tira do elenco a mao
        w.clubes
            .get_mut(ClubId(0))?
            .profissionais
            .retain(|&p| p != velho);
        w.jogadores.get_mut(velho)?.nascimento = Date::new(w.data.year() - 40, 1, 1)?;
        let junior = PlayerId(11);
        let c = w.clubes.get_mut(ClubId(1))?;
        c.profissionais.retain(|&p| p != junior);
        c.juniores.push(junior);
        w.jogadores.get_mut(junior)?.nascimento = Date::new(w.data.year() - 19, 1, 1)?;
        for r in w.regras.values_mut() {
            r.mercado.elenco_maximo = 10;
        }
        for c in envelhecer(&w, 1)? {
            crate::apply(&mut w, c)?;
        }
        assert!(w.jogadores.get(velho)?.aposentado);
        assert!(!w.mercado.livres.contains(&velho));
        assert!(
            matches!(
                w.jogadores.get(PlayerId(1_000)),
                Err(crate::CoreError::NotFound {
                    kind: "PlayerId",
                    id: 1_000
                })
            ),
            "ninguém repõe o livre"
        );
        assert!(w.clubes.get(ClubId(1))?.juniores.contains(&junior));
        Ok(())
    }

    #[test]
    fn veterano_aposenta_e_goleiro_dura_mais() {
        assert_eq!(chance_aposentar_bps(30, false), 0);
        assert_eq!(chance_aposentar_bps(37, false), 10_000);
        assert!(chance_aposentar_bps(35, true) < chance_aposentar_bps(35, false));
    }
}
