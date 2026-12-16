//! Assistente de novo jogo: DTOs do pedido, previa de reputacao e criacao do
//! mundo a partir do que a UI coletou. A UI nunca replica a formula nem as
//! regras da ficha: tudo passa por `uaifoot-core`.

use serde::{Deserialize, Serialize};
use specta::Type;
use uaifoot_core::rules::{FormationId, PlayStyle};
use uaifoot_core::{
    AtributosTecnico, CoreError, Licenca, Money, NationId, Pretensoes, reputacao_inicial,
    validar_ficha,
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
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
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
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CoachDraftDto {
    pub nome: String,
    pub atributos: AtributosTecnicoDto,
}

/// VAR ligado/desligado numa competicao, pelo `id` textual do pack.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct VarChoiceDto {
    pub competicao_id: String,
    pub ativo: bool,
}

/// Opcoes ajustaveis escolhidas no assistente (viram `DefinirOpcao`).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct NewGameOptionsDto {
    pub var_por_competicao: Vec<VarChoiceDto>,
    pub caos: u8,
    pub interrupcoes: Vec<String>,
    pub autosave_dias: u16,
}

/// `PrevisaoReputacao`: reputacao inicial que o motor daria a ficha.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PrevisaoReputacao {
    /// Pontos-base `0..=10_000`.
    pub reputacao: u16,
    /// Soma atual dos atributos.
    pub soma: u16,
}

/// Competicao do pack com a informacao de VAR, para a etapa de opcoes.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PackCompetitionDto {
    pub id: String,
    pub nome: String,
    pub var_disponivel: bool,
}

/// Resposta da previa: nao cria o mundo nem usa RNG.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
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
        },
    }
}

/// Previa pura de reputacao e lista de competicoes do pack.
pub fn preview_new_game(
    pack_bytes: &[u8],
    req: &NewGameRequest,
) -> Result<NewGamePreview, EngineError> {
    let pack = uaifoot_pack::load_bytes(pack_bytes)?;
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
        let nome = pack.selecoes.get(c.pais).map(|s| s.nome.clone())?;
        paises
            .entry(c.pais)
            .or_insert(PaisDoPack {
                id: c.pais,
                nome,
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

impl PackDoAssistente {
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
    let pack = uaifoot_pack::load_bytes(pack_bytes)?;
    Ok(PackDoAssistente {
        nations: nations_de(&pack),
        countries: countries_de(&pack)?,
        groups: groups_de(&pack),
        formations: formations_de(&pack),
        regras_reputacao: pack
            .regras
            .get(REGRAS_PADRAO)
            .map(|r| r.carreira.reputacao_inicial.clone()),
        pack_id: pack.manifest.pack_id,
    })
}

/// Cria o mundo do pedido: ficha (so carreira) e opcoes ajustaveis validadas
/// pelo motor. Qualquer erro recusa tudo; nenhuma sessao e devolvida.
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
            new_game_com_ficha(pack_bytes, req.seed, fixas, REGRAS_PADRAO, ficha_de(coach))?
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

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::path::Path;

    use super::*;
    use crate::build_pack;

    type TestResult = Result<(), Box<dyn Error>>;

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
