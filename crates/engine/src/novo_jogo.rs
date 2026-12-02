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
                .find(|(_, c)| c.def.id == v.competicao_id && c.def.var_disponivel);
            if let Some((id, _)) = alvo {
                cmds.push((format!("var:{}", id.0), v.ativo.to_string()));
            }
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
    use std::fs;
    use std::path::Path;

    use super::*;
    use crate::{PackFiles, build_pack};

    type TestResult = Result<(), Box<dyn Error>>;

    fn read_dir(dir: &Path, prefix: &str, files: &mut PackFiles) -> std::io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
            if entry.file_type()?.is_dir() {
                read_dir(&entry.path(), &format!("{name}/"), files)?;
            } else {
                files.insert(name, fs::read(entry.path())?);
            }
        }
        Ok(())
    }

    fn pack() -> Result<Vec<u8>, Box<dyn Error>> {
        let mut files = PackFiles::new();
        read_dir(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/mini"),
            "",
            &mut files,
        )?;
        Ok(build_pack(&files)?.0)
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
        assert!(preview_new_game(&bytes, &req(6)).is_err());
        assert!(new_game_from_request(&bytes, &req(6)).is_err());
        Ok(())
    }

    #[test]
    fn modo_livre_nao_tem_previa() -> TestResult {
        let mut r = req(5);
        r.modo = ModoJogoDto::Livre;
        assert!(preview_new_game(&pack()?, &r)?.previsao.is_none());
        Ok(())
    }
}
