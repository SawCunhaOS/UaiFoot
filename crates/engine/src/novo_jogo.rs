//! Assistente de novo jogo: DTOs do pedido, previa de reputacao e criacao do
//! mundo a partir do que a UI coletou. A UI nunca replica a formula nem as
//! regras da ficha: tudo passa por `uaifoot-core`.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use uaifoot_core::rules::{FormationId, PlayStyle};

use uaifoot_core::{
    AtributosTecnico, ClubId, CoreError, Date, Licenca, MatchId, Money, NationId, Pretensoes,
    World, forca_efetiva_posicao, reputacao_inicial, validar_ficha,
};

use uaifoot_core::rules::ReputacaoInicialRules;
use uaifoot_pack::Pack;

use crate::dto::{ModoJogoDto, NewGameRequest, UserCommandDto, apply_user_command_dto};
use crate::{
    EngineError, FichaDto, FixedSaveOptions, GameSession, ModoJogo, new_game, new_game_com_ficha,
};

/// Conjunto de regras do pack usado pela ficha do tecnico.
const REGRAS_PADRAO: &str = "padrao";

/// Os seis atributos da ficha, como a UI os envia.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AtributosTecnicoDto {
    pub tatica: u8,
    pub leitura_de_jogo: u8,
    pub motivacao: u8,
    pub gestao_de_elenco: u8,
    pub desenvolvimento: u8,
    pub negociacao: u8,
}

/// Parte da ficha que o assistente coleta (nome e atributos).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoachDraftDto {
    pub nome: String,
    pub atributos: AtributosTecnicoDto,
}

/// VAR ligado/desligado numa competicao, pelo `id` textual do pack.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VarChoiceDto {
    pub competicao_id: String,
    pub ativo: bool,
}

/// Opcoes ajustaveis escolhidas no assistente (viram `DefinirOpcao`).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewGameOptionsDto {
    pub var_por_competicao: Vec<VarChoiceDto>,
    pub caos: u8,
    pub interrupcoes: Vec<String>,
    pub autosave_dias: u16,
}

/// `PrevisaoReputacao`: reputacao inicial que o motor daria a ficha.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrevisaoReputacao {
    /// Pontos-base `0..=10_000`.
    pub reputacao: u16,
    /// Soma atual dos atributos.
    pub soma: u16,
}

/// Competicao do pack com a informacao de VAR, para a etapa de opcoes.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackCompetitionDto {
    pub id: String,
    pub nome: String,
    pub var_disponivel: bool,
}

/// Resposta da previa: nao cria o mundo nem usa RNG.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewGamePreview {
    /// `None` no modo livre (sem ficha).
    pub previsao: Option<PrevisaoReputacao>,
    pub competicoes: Vec<PackCompetitionDto>,
}

fn ficha_de(coach: &CoachDraftDto) -> FichaDto {
    let a = &coach.atributos;
    FichaDto {
        nome: coach.nome.clone(),
        idade: 40,
        nacionalidade: NationId(0),
        estado_natal: "MG".to_owned(),
        passado: None,
        licenca: Licenca::C,
        estilo: PlayStyle::ToqueCurto,
        formacao_preferida: FormationId("4-3-3".to_owned()),
        pretensoes: Pretensoes {
            salario: Money(0),
            divisao_minima: 4,
        },
        apresentacao: String::new(),
        selecao_alvo: None,
        atributos: AtributosTecnico {
            tatica: a.tatica,
            leitura_de_jogo: a.leitura_de_jogo,
            motivacao: a.motivacao,
            gestao_de_elenco: a.gestao_de_elenco,
            desenvolvimento: a.desenvolvimento,
            negociacao: a.negociacao,
            lideranca: uaifoot_core::LIDERANCA_INICIAL,
        },
    }
}

/// Previa pura de reputacao e lista de competicoes do pack.
pub fn preview_new_game(
    pack_bytes: &[u8],
    req: &NewGameRequest,
) -> Result<NewGamePreview, EngineError> {
    let pack = uaifoot_pack::load_reader(pack_bytes)?;
    let competicoes = pack
        .competicoes
        .values()
        .map(|c| PackCompetitionDto {
            id: c.id.clone(),
            nome: c.nome.clone(),
            var_disponivel: c.var_disponivel,
        })
        .collect();
    let previsao = match (&req.coach, req.modo) {
        (Some(coach), ModoJogoDto::Carreira) => {
            let regras = &pack
                .regras
                .get(REGRAS_PADRAO)
                .ok_or(CoreError::NotFound {
                    kind: "regras",
                    id: 0,
                })?
                .carreira
                .reputacao_inicial;
            let ficha = ficha_de(coach);
            validar_ficha(&ficha, regras).map_err(CoreError::from)?;
            let soma = ficha
                .atributos
                .lista()
                .iter()
                .map(|(_, v)| u16::from(*v))
                .sum();
            Some(PrevisaoReputacao {
                reputacao: reputacao_inicial(&ficha, regras),
                soma,
            })
        }
        _ => None,
    };
    Ok(NewGamePreview {
        previsao,
        competicoes,
    })
}

/// Selecoes do pack, `(id, nome)` na ordem dos `NationId`: a nacionalidade
/// e a selecao-alvo do assistente.
pub fn pack_nations(pack_bytes: &[u8]) -> Result<Vec<(NationId, String)>, EngineError> {
    Ok(pack_do_assistente(pack_bytes)?.nations)
}

fn nations_de(pack: &Pack) -> Vec<(NationId, String)> {
    pack.selecoes
        .iter()
        .map(|(id, s)| (id, s.nome.clone()))
        .collect()
}

/// As formacoes das regras padrao do pack: a formacao preferida da ficha.
pub fn pack_formations(pack_bytes: &[u8]) -> Result<Vec<String>, EngineError> {
    Ok(pack_do_assistente(pack_bytes)?.formations)
}

fn formations_de(pack: &Pack) -> Vec<String> {
    pack.regras
        .get(REGRAS_PADRAO)
        .map(|r| r.tatica.formacoes.iter().map(|f| f.id.0.clone()).collect())
        .unwrap_or_default()
}

/// Acima disto o Novo jogo avisa do desempenho (FR-37): no PC e na web.
pub const PAISES_ATIVOS_PC: usize = 8;
pub const PAISES_ATIVOS_WEB: usize = 4;

/// Um pais do pack com clubes, para a escolha dos paises ativos (Story 18.1).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PaisDoPack {
    pub id: NationId,
    pub nome: String,
    pub clubes: usize,
    /// O continente do pais na lista agrupada do Novo jogo (a confederacao
    /// da selecao no pack); `None` quando o pack nao informa.
    pub confederacao: Option<uaifoot_core::rules::Confederation>,
    /// Competicoes nacionais (nem continentais nem de selecoes) so com clubes
    /// do pais.
    pub competicoes: usize,
}

/// Os paises com clubes no pack, do que tem mais clubes ao que tem menos (o
/// primeiro e o padrao do Novo jogo).
pub fn pack_countries(pack_bytes: &[u8]) -> Result<Vec<PaisDoPack>, EngineError> {
    Ok(pack_do_assistente(pack_bytes)?.countries)
}

fn countries_de(pack: &Pack) -> Result<Vec<PaisDoPack>, EngineError> {
    let mut paises: std::collections::BTreeMap<NationId, PaisDoPack> = Default::default();
    let mut pais_do_clube = std::collections::BTreeMap::new();
    for (_, c) in pack.clubes.iter() {
        pais_do_clube.insert(c.id.as_str(), c.pais);
        let sel = pack.selecoes.get(c.pais)?;
        let nome = sel.nome.clone();
        // a da geracao vale sobre a avulsa, como no loader
        let confederacao = sel
            .geracao
            .as_ref()
            .map(|g| g.confederacao)
            .or(sel.confederacao);
        paises
            .entry(c.pais)
            .or_insert(PaisDoPack {
                id: c.pais,
                nome,
                confederacao,
                clubes: 0,
                competicoes: 0,
            })
            .clubes += 1;
    }
    for def in pack.competicoes.values() {
        let mut donos = def
            .participantes
            .iter()
            .map(|p| pais_do_clube.get(p.as_str()));
        if let Some(Some(&pais)) = donos.next()
            && donos.all(|d| d == Some(&pais))
            && let Some(p) = paises.get_mut(&pais)
        {
            p.competicoes += 1;
        }
    }
    let mut lista: Vec<PaisDoPack> = paises.into_values().collect();
    lista.sort_by(|a, b| b.clubes.cmp(&a.clubes).then(a.id.cmp(&b.id)));
    Ok(lista)
}

/// Os grupos de competicoes de FR-51 que o pack tem, com os nomes de cada um.
pub fn pack_groups(
    pack_bytes: &[u8],
) -> Result<Vec<(uaifoot_core::GrupoCompeticao, Vec<String>)>, EngineError> {
    Ok(pack_do_assistente(pack_bytes)?.groups)
}

fn groups_de(pack: &Pack) -> Vec<(uaifoot_core::GrupoCompeticao, Vec<String>)> {
    let selecoes: std::collections::BTreeSet<&str> =
        pack.selecoes.iter().map(|(_, s)| s.id.as_str()).collect();
    let mut grupos: std::collections::BTreeMap<_, Vec<String>> = Default::default();
    for def in pack.competicoes.values() {
        if !pack.calendario.competicoes.contains(&def.id) {
            continue;
        }
        if let Some(g) = uaifoot_pack::grupo_da_competicao(def, |p| selecoes.contains(p)) {
            let nomes = grupos.entry(g).or_default();
            if !nomes.contains(&def.nome) {
                nomes.push(def.nome.clone());
            }
        }
    }
    grupos.into_iter().collect()
}

/// Reputacao inicial que a ficha completa (com passado e licenca) teria.
pub fn preview_ficha(pack_bytes: &[u8], ficha: &FichaDto) -> Result<u16, EngineError> {
    pack_do_assistente(pack_bytes)?.reputacao(ficha)
}

/// Tudo o que o assistente le do pack, numa leitura so: ler o pack custa ~2 s
/// com o `brasfoot-full` (16/12/2026), e eram cinco leituras ao escolher o
/// pack e mais uma a cada redesenho da ficha (a previa da reputacao).
#[derive(Clone, Debug)]
pub struct PackDoAssistente {
    pub pack_id: String,
    pub nations: Vec<(NationId, String)>,
    pub countries: Vec<PaisDoPack>,
    pub groups: Vec<(uaifoot_core::GrupoCompeticao, Vec<String>)>,
    pub formations: Vec<String>,
    /// Regras da reputacao inicial (`None` sem as regras padrao).
    regras_reputacao: Option<ReputacaoInicialRules>,
}

/// Tela 77: o que a ficha do tecnico aceita, das regras padrao do pack.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LimitesDaFicha {
    pub idade_minima: u8,
    pub idade_maxima: u8,
    /// A soma exata dos seis atributos; `soma_atributos - 6 * base` sao os
    /// pontos livres que a tela distribui.
    pub soma_atributos: u8,
    /// A faixa de cada atributo, inclusiva (a da validacao da ficha).
    pub atributo_min: u8,
    pub atributo_max: u8,
}

impl PackDoAssistente {
    /// Os limites da ficha; `None` sem as regras padrao no pack.
    pub fn limites_da_ficha(&self) -> Option<LimitesDaFicha> {
        self.regras_reputacao.as_ref().map(|r| LimitesDaFicha {
            idade_minima: r.idade_minima,
            idade_maxima: r.idade_maxima,
            soma_atributos: r.soma_atributos,
            atributo_min: uaifoot_core::career::ATRIBUTO_MIN,
            atributo_max: uaifoot_core::career::ATRIBUTO_MAX,
        })
    }

    /// [`preview_ficha`] sem ler o pack de novo.
    pub fn reputacao(&self, ficha: &FichaDto) -> Result<u16, EngineError> {
        let regras = self.regras_reputacao.as_ref().ok_or(CoreError::NotFound {
            kind: "regras",
            id: 0,
        })?;
        crate::views::coaches::previsao_reputacao(ficha, regras)
            .map_err(|e| EngineError::from(CoreError::from(e)))
    }
}

/// Le e valida o pack uma vez e monta o [`PackDoAssistente`].
pub fn pack_do_assistente(pack_bytes: &[u8]) -> Result<PackDoAssistente, EngineError> {
    pack_do_assistente_de(&uaifoot_pack::load_reader(pack_bytes)?)
}

/// [`pack_do_assistente`] de um pack ja lido (por [`crate::abrir_pack`]).
pub fn pack_do_assistente_de(pack: &uaifoot_pack::Pack) -> Result<PackDoAssistente, EngineError> {
    Ok(PackDoAssistente {
        nations: nations_de(pack),
        countries: countries_de(pack)?,
        groups: groups_de(pack),
        formations: formations_de(pack),
        regras_reputacao: pack
            .regras
            .get(REGRAS_PADRAO)
            .map(|r| r.carreira.reputacao_inicial.clone()),
        pack_id: pack.manifest.pack_id.clone(),
    })
}

/// Cria o mundo do pedido: ficha (so carreira) e opcoes ajustaveis validadas
/// pelo motor. Qualquer erro recusa tudo; nenhuma sessao e devolvida.
/// O pais com mais clubes do pack (fora as selecoes); empate, o de menor id.
fn pais_principal(pack_bytes: &[u8]) -> Result<NationId, EngineError> {
    let pack = uaifoot_pack::load_reader(pack_bytes)?;
    let mut contagem: std::collections::BTreeMap<NationId, usize> = Default::default();
    for (_, c) in pack.clubes.iter() {
        *contagem.entry(c.pais).or_default() += 1;
    }
    Ok(contagem
        .into_iter()
        .max_by_key(|&(n, k)| (k, std::cmp::Reverse(n)))
        .map_or(NationId(0), |(n, _)| n))
}

pub fn new_game_from_request(
    pack_bytes: &[u8],
    req: &NewGameRequest,
) -> Result<GameSession, EngineError> {
    let modo = match req.modo {
        ModoJogoDto::Carreira => ModoJogo::Carreira,
        ModoJogoDto::Livre => ModoJogo::Livre,
    };
    let fixas = FixedSaveOptions {
        pack_id: req.pack_id.clone(),
        seed: req.seed,
        modo,
        selecao_alvo: None,
    };
    let mut session = match (&req.coach, modo) {
        (Some(coach), ModoJogo::Carreira) => {
            // item 10 da 4.3: o pedido nao traz nacionalidade; a do pais com
            // mais clubes evita que todo clube conte como "exterior"
            let mut ficha = ficha_de(coach);
            ficha.nacionalidade = pais_principal(pack_bytes)?;
            new_game_com_ficha(pack_bytes, req.seed, fixas, REGRAS_PADRAO, ficha)?
        }
        // ponytail: o modo livre nao tem ficha na UI; o tecnico do usuario nasce
        // com atributos parelhos para a escolha do clube (dia 0) ter quem assumir
        (Some(coach), ModoJogo::Livre) => {
            new_game_com_ficha(pack_bytes, req.seed, fixas, REGRAS_PADRAO, ficha_de(coach))?
        }
        (None, ModoJogo::Livre) => {
            let coach = CoachDraftDto {
                nome: "Treinador".to_owned(),
                atributos: AtributosTecnicoDto {
                    tatica: 5,
                    leitura_de_jogo: 5,
                    motivacao: 5,
                    gestao_de_elenco: 5,
                    desenvolvimento: 5,
                    negociacao: 5,
                },
            };
            new_game_com_ficha(pack_bytes, req.seed, fixas, REGRAS_PADRAO, ficha_de(&coach))?
        }
        _ => new_game(pack_bytes, req.seed, fixas)?,
    };
    if let Some(op) = &req.options {
        let mut cmds = vec![
            ("caos".to_owned(), op.caos.to_string()),
            ("autosaveDias".to_owned(), op.autosave_dias.to_string()),
            ("interrupcoes".to_owned(), op.interrupcoes.join(",")),
        ];
        for v in &op.var_por_competicao {
            let alvo = session
                .sim_state()
                .world
                .competicoes
                .iter()
                .find(|(_, c)| c.def.id == v.competicao_id);
            let Some((id, comp)) = alvo else {
                return Err(CoreError::NotFound {
                    kind: "competicao",
                    id: 0,
                }
                .into());
            };
            if !comp.def.var_disponivel {
                return Err(CoreError::VarUnavailableForCompetition { competicao: id.0 }.into());
            }
            cmds.push((format!("var:{}", id.0), v.ativo.to_string()));
        }
        for (chave, valor) in cmds {
            apply_user_command_dto(&mut session, UserCommandDto::DefinirOpcao { chave, valor })?;
        }
    }
    Ok(session)
}

/// Quao dificil e comecar num clube (tela 78).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Dificuldade {
    Facil,
    Medio,
    Dificil,
}

/// Um clube na escolha do Novo jogo (tela 78) e no resumo (tela 79).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClubeParaEscolha {
    pub clube: ClubId,
    pub nome: String,
    /// O pais do clube, para o filtro por pais na escolha.
    pub pais: NationId,
    /// UF, quando o pack informa.
    pub estado: Option<String>,
    /// `1` = primeira divisao do pais.
    pub divisao: u8,
    /// Media dos 11 mais fortes, cada um na sua melhor posicao, `0..=100`.
    pub forca: u8,
    pub caixa: Money,
    pub capacidade: u32,
    /// Folha mensal dos atletas e o teto que a diretoria cobra.
    pub folha: Money,
    pub teto_folha: Money,
    pub dificuldade: Dificuldade,
    /// O primeiro jogo do clube: data e adversario.
    pub primeiro_jogo: Option<(Date, ClubId, String)>,
    /// A meta da diretoria em cada competicao ja aberta para o clube, com o
    /// nome dela ("Estadual: semifinal"), pelas regras do K5
    /// (`career::metas::metas_do_clube`).
    pub metas: Vec<MetaDoClube>,
}

/// Uma meta da diretoria na escolha do clube (tela 78).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MetaDoClube {
    pub competicao: uaifoot_core::CompetitionId,
    pub nome: String,
    pub alvo: uaifoot_core::career::metas::AlvoMeta,
}

/// A dificuldade pela posicao da forca dentro da divisao (terco de cima
/// facil, do meio medio, de baixo dificil), um degrau mais dificil com o
/// caixa negativo.
// ponytail: so forca e caixa; a meta da diretoria (`ClubeParaEscolha::metas`)
// ainda nao pesa: entra aqui se o desenho pedir
fn dificuldade(indice: usize, total: usize, caixa: Money) -> Dificuldade {
    let terco = (indice * 3) / total.max(1);
    let base = match terco {
        0 => Dificuldade::Facil,
        1 => Dificuldade::Medio,
        _ => Dificuldade::Dificil,
    };
    match (base, caixa.0 < 0) {
        (Dificuldade::Facil, true) => Dificuldade::Medio,
        (_, true) => Dificuldade::Dificil,
        (b, false) => b,
    }
}

/// Os clubes que o usuario pode assumir no mundo recem-criado, por divisao e
/// da maior forca para a menor (empate: o menor id). So os clubes com
/// financas (os do pais simulado).
pub fn clubes_para_escolha(world: &World) -> Result<Vec<ClubeParaEscolha>, EngineError> {
    use uaifoot_core::gestao::{estadio, financas};
    // o primeiro jogo de cada clube numa passada so pelas partidas
    let mut primeiro: BTreeMap<ClubId, (Date, MatchId, ClubId)> = BTreeMap::new();
    for (id, f) in world.partidas.iter() {
        if f.resultado.is_some() || f.data < world.data {
            continue;
        }
        for (c, adv) in [(f.mandante, f.visitante), (f.visitante, f.mandante)] {
            let novo = (f.data, id, adv);
            primeiro
                .entry(c)
                .and_modify(|v| *v = (*v).min(novo))
                .or_insert(novo);
        }
    }
    let mut lista = Vec::new();
    for (&clube, fin) in &world.gestao.financas {
        let c = world.clubes.get(clube)?;
        let mut forcas: Vec<u16> = Vec::with_capacity(c.profissionais.len());
        for &id in &c.profissionais {
            let p = world.jogadores.get(id)?;
            let melhor = p
                .posicoes
                .keys()
                .map(|&pos| forca_efetiva_posicao(p, pos, &world.regras_jogadores))
                .max()
                .unwrap_or(0);
            forcas.push(melhor);
        }
        forcas.sort_unstable_by(|a, b| b.cmp(a));
        forcas.truncate(11);
        let media = forcas.iter().map(|&f| u32::from(f)).sum::<u32>() / forcas.len().max(1) as u32;
        let primeiro_jogo = primeiro.get(&clube).map(|&(data, _, adv)| {
            (
                data,
                adv,
                crate::views::competitions::nome_clube(world, adv),
            )
        });
        lista.push(ClubeParaEscolha {
            clube,
            nome: world.nomes.get(c.nome)?.to_owned(),
            pais: c.pais,
            estado: c.estado.clone(),
            divisao: financas::divisao(world, clube),
            // media de valores ate 10_000: cabe em u16
            forca: crate::views::tactics::percentual(media as u16),
            caixa: fin.caixa,
            capacidade: estadio::estadio(world, clube).capacidade(),
            folha: uaifoot_core::mercado::folha_atletas(world, clube).unwrap_or(Money::ZERO),
            teto_folha: financas::teto_folha(world, clube),
            dificuldade: Dificuldade::Medio,
            primeiro_jogo,
            metas: uaifoot_core::career::metas::metas_do_clube(world, clube)
                .into_iter()
                .map(|m| MetaDoClube {
                    competicao: m.competicao,
                    nome: world
                        .competicoes
                        .get(m.competicao)
                        .map_or_else(|_| String::new(), |c| c.def.nome.clone()),
                    alvo: m.alvo,
                })
                .collect(),
        });
    }
    lista.sort_by_key(|c| (c.divisao, std::cmp::Reverse(c.forca), c.clube));
    // a dificuldade compara com a divisao: a lista ja esta agrupada por ela
    let mut i = 0;
    while i < lista.len() {
        let d = lista[i].divisao;
        let fim = lista[i..]
            .iter()
            .position(|c| c.divisao != d)
            .map_or(lista.len(), |n| i + n);
        let total = fim - i;
        for (k, c) in lista[i..fim].iter_mut().enumerate() {
            c.dificuldade = dificuldade(k, total, c.caixa);
        }
        i = fim;
    }
    Ok(lista)
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::path::Path;

    use super::*;
    use crate::build_pack;

    type TestResult = Result<(), Box<dyn Error>>;

    #[test]
    fn difficulty_goes_by_thirds_and_a_negative_cash_makes_it_harder() {
        let zero = Money::ZERO;
        assert_eq!(dificuldade(0, 9, zero), Dificuldade::Facil);
        assert_eq!(dificuldade(4, 9, zero), Dificuldade::Medio);
        assert_eq!(dificuldade(8, 9, zero), Dificuldade::Dificil);
        assert_eq!(dificuldade(0, 9, Money(-1)), Dificuldade::Medio);
        assert_eq!(dificuldade(4, 9, Money(-1)), Dificuldade::Dificil);
    }

    #[test]
    fn clubs_to_pick_are_sorted_by_division_then_strength() -> TestResult {
        let s = new_game(
            &pack()?,
            42,
            FixedSaveOptions {
                pack_id: String::new(),
                seed: 42,
                modo: ModoJogo::Livre,
                selecao_alvo: None,
            },
        )?;
        let lista = clubes_para_escolha(&s.sim_state().world)?;
        assert!(!lista.is_empty());
        for par in lista.windows(2) {
            assert!(
                (par[0].divisao, std::cmp::Reverse(par[0].forca))
                    <= (par[1].divisao, std::cmp::Reverse(par[1].forca))
            );
        }
        assert!(lista.iter().all(|c| c.forca > 0 && c.forca <= 100));
        assert!(lista.iter().any(|c| c.primeiro_jogo.is_some()));
        // o pais do clube e o do mundo
        let w = &s.sim_state().world;
        for c in &lista {
            assert_eq!(c.pais, w.clubes.get(c.clube)?.pais);
        }
        Ok(())
    }

    #[test]
    fn profile_limits_come_from_the_pack_rules() -> TestResult {
        let l = pack_do_assistente(&pack()?)?
            .limites_da_ficha()
            .ok_or("sem regras")?;
        assert!(l.idade_minima < l.idade_maxima);
        assert!(l.soma_atributos >= 6);
        assert_eq!((l.atributo_min, l.atributo_max), (1, 20));
        assert!(u16::from(l.soma_atributos) <= 6 * u16::from(l.atributo_max));
        Ok(())
    }

    /// A licenca e o passado entram na previa; a lista de selecoes vem do pack.
    #[test]
    fn preview_ficha_counts_license_and_nations_come_from_pack() -> TestResult {
        let bytes = pack()?;
        let nations = pack_nations(&bytes)?;
        assert!(!nations.is_empty());
        let coach = CoachDraftDto {
            nome: "T".to_owned(),
            atributos: AtributosTecnicoDto {
                tatica: 5,
                leitura_de_jogo: 5,
                motivacao: 5,
                gestao_de_elenco: 5,
                desenvolvimento: 5,
                negociacao: 5,
            },
        };
        let mut ficha = ficha_de(&coach);
        let c = preview_ficha(&bytes, &ficha)?;
        ficha.licenca = Licenca::Pro;
        assert!(preview_ficha(&bytes, &ficha)? > c);
        ficha.idade = 5;
        assert!(matches!(
            preview_ficha(&bytes, &ficha),
            Err(crate::EngineError::Core(uaifoot_core::CoreError::Ficha(
                uaifoot_core::FichaError::IdadeInvalida { idade: 5 }
            )))
        ));
        Ok(())
    }

    fn pack() -> Result<Vec<u8>, Box<dyn Error>> {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/mini");
        Ok(build_pack(&crate::storage::read_pack_dir(&dir)?)?.0)
    }

    fn req(soma_tatica: u8) -> NewGameRequest {
        NewGameRequest {
            pack_id: "mini".to_owned(),
            seed: 7,
            modo: ModoJogoDto::Carreira,
            coach: Some(CoachDraftDto {
                nome: "Tite Junior".to_owned(),
                atributos: AtributosTecnicoDto {
                    tatica: soma_tatica,
                    leitura_de_jogo: 5,
                    motivacao: 5,
                    gestao_de_elenco: 5,
                    desenvolvimento: 5,
                    negociacao: 5,
                },
            }),
            options: Some(NewGameOptionsDto {
                var_por_competicao: Vec::new(),
                caos: 80,
                interrupcoes: Vec::new(),
                autosave_dias: 3,
            }),
        }
    }

    #[test]
    fn previa_bate_com_new_game_e_recusa_soma_errada() -> TestResult {
        let bytes = pack()?;
        let previa = preview_new_game(&bytes, &req(5))?
            .previsao
            .ok_or("sem previa")?;
        assert_eq!(previa.soma, 30);
        let session = new_game_from_request(&bytes, &req(5))?;
        let coach = session
            .sim_state()
            .world
            .tecnicos
            .iter()
            .find(|(_, c)| c.controle == crate::Controle::Usuario)
            .map(|(_, c)| c.reputacao)
            .ok_or("sem tecnico")?;
        assert_eq!(coach, previa.reputacao);
        assert!(matches!(
            preview_new_game(&bytes, &req(6)),
            Err(crate::EngineError::Core(uaifoot_core::CoreError::Ficha(
                uaifoot_core::FichaError::PontosInvalidos { soma: 31 }
            )))
        ));
        assert!(matches!(
            new_game_from_request(&bytes, &req(6)),
            Err(crate::EngineError::Core(uaifoot_core::CoreError::Ficha(
                uaifoot_core::FichaError::PontosInvalidos { soma: 31 }
            )))
        ));
        Ok(())
    }

    #[test]
    fn options_do_pedido_sao_aplicadas_na_sessao() -> TestResult {
        let bytes = pack()?;
        let preview = preview_new_game(&bytes, &req(5))?;
        let var = preview
            .competicoes
            .iter()
            .find(|c| c.var_disponivel)
            .ok_or("sem competicao com VAR")?;
        let mut r = req(5);
        let op = r.options.as_mut().ok_or("sem options")?;
        op.interrupcoes = vec!["mesIniciado".to_owned()];
        op.var_por_competicao = vec![VarChoiceDto {
            competicao_id: var.id.clone(),
            ativo: false,
        }];
        let session = new_game_from_request(&bytes, &r)?;
        let raw = crate::dto::serialize_view(Some(&session), crate::dto::ViewKey::Settings)?;
        let view: crate::dto::SettingsView = serde_json::from_str(&raw)?;
        let adj = view.adjustable.ok_or("sem ajustaveis")?;
        assert_eq!(adj.caos, 80);
        assert_eq!(adj.autosave_dias, 3);
        assert_eq!(adj.interrupcoes, vec!["mesIniciado".to_owned()]);
        let v = adj
            .var_por_competicao
            .iter()
            .find(|v| v.name == var.nome)
            .ok_or("sem VAR na view")?;
        assert!(!v.enabled);
        Ok(())
    }

    #[test]
    fn var_de_competicao_desconhecida_ou_sem_var_e_recusado() -> TestResult {
        let bytes = pack()?;
        let preview = preview_new_game(&bytes, &req(5))?;
        let sem_var = preview
            .competicoes
            .iter()
            .find(|c| !c.var_disponivel)
            .ok_or("sem competicao sem VAR")?;
        for (id, conhecida) in [("nao-existe", false), (sem_var.id.as_str(), true)] {
            let mut r = req(5);
            r.options.as_mut().ok_or("sem options")?.var_por_competicao = vec![VarChoiceDto {
                competicao_id: id.to_owned(),
                ativo: true,
            }];
            // desconhecida: nao encontrada; conhecida sem VAR: indisponivel
            let erro = new_game_from_request(&bytes, &r);
            let esperado = match erro {
                Err(crate::EngineError::Core(uaifoot_core::CoreError::NotFound {
                    kind: "competicao",
                    ..
                })) => !conhecida,
                Err(crate::EngineError::Core(
                    uaifoot_core::CoreError::VarUnavailableForCompetition { .. },
                )) => conhecida,
                _ => false,
            };
            assert!(esperado, "{id}");
        }
        Ok(())
    }

    #[test]
    fn modo_livre_nao_tem_previa() -> TestResult {
        let mut r = req(5);
        r.modo = ModoJogoDto::Livre;
        assert!(preview_new_game(&pack()?, &r)?.previsao.is_none());
        Ok(())
    }

    #[test]
    fn livre_usa_a_ficha_enviada_e_o_padrao_so_sem_ficha() -> TestResult {
        let bytes = pack()?;
        let nome = |coach| -> Result<String, Box<dyn Error>> {
            let r = NewGameRequest {
                modo: ModoJogoDto::Livre,
                coach,
                options: None,
                ..req(5)
            };
            let s = new_game_from_request(&bytes, &r)?;
            let w = &s.sim_state().world;
            let id = w.tecnico_do_usuario().ok_or("sem tecnico")?;
            Ok(w.nomes.get(w.tecnicos.get(id)?.nome)?.to_owned())
        };
        assert_eq!(nome(None)?, "Treinador");
        assert_eq!(nome(req(5).coach)?, "Tite Junior");
        Ok(())
    }
}
