//! Estado da carreira do tecnico do usuario que as telas de Inicio e Carreira
//! leem (auditoria 16/12, itens K3 a K5): pontos de atributo livres. As
//! escritas passam por [`ComandoCarreira`] e so [`aplicar`] grava (AD-2).

use serde::{Deserialize, Serialize};

use crate::{CoachId, Command, ContractId, CoreError, Date, EmployerKind, World};

/// K4: quantos dias de confianca o historico curto guarda, alem de hoje.
pub const DIAS_DE_CONFIANCA: i32 = 7;

/// K4: a confianca do contrato de clube do usuario no inicio de um dia.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AmostraConfianca {
    pub data: Date,
    pub contrato: ContractId,
    /// `0..=100`.
    pub diretoria: u8,
    /// `0..=100`.
    pub torcida: u8,
}

/// O que a carreira do tecnico do usuario guarda alem da ficha.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct CarreiraUsuario {
    /// K3: pontos de atributo ainda nao distribuidos.
    pub pontos_livres: u16,
    /// K3: total de pontos ganhos desde o inicio do save; os distribuidos
    /// nunca passam dele.
    pub pontos_ganhos: u16,
    /// K4: uma amostra por dia, a mais antiga primeiro, so do contrato atual e
    /// dos ultimos [`DIAS_DE_CONFIANCA`] dias.
    pub confianca: Vec<AmostraConfianca>,
    /// K5: as metas de competicao da temporada do clube atual.
    pub metas: Option<super::metas::MetasTemporada>,
    /// Item 6 de 16/12/2026: a resposta da diretoria ao ultimo pedido de
    /// liberacao da exclusividade (motivo na tela e intervalo apos recusa).
    #[serde(default)]
    pub exclusividade: Option<super::offers::RespostaExclusividade>,
}

/// Escritas da carreira do usuario (AD-2), aplicadas so por [`aplicar`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ComandoCarreira {
    /// K3: pontos novos no saldo livre (a evolucao anual do usuario).
    GanharPontos { pontos: u16 },
    /// K3: tira do saldo livre e soma aos atributos da ficha.
    DistribuirPontos { coach: CoachId, pontos: [u8; 7] },
    /// K4: guarda a amostra do dia e poda as velhas e as de outro contrato.
    RegistrarConfianca(AmostraConfianca),
    /// K5: grava as metas da temporada (substitui as anteriores).
    DefinirMetas(super::metas::MetasTemporada),
    /// K6: um titulo da temporada na linha do historico do tecnico.
    RegistrarTitulo {
        coach: CoachId,
        temporada: u16,
        titulo: crate::TituloTecnico,
    },
    /// Item 6: grava a resposta ao pedido de liberacao; liberado, a clausula
    /// sai do contrato; recusado, a diretoria perde
    /// `liberacao_queda_confianca`.
    ResponderExclusividade(super::offers::RespostaExclusividade),
    /// Itens 10 e 12 da 4.3: debita o curso do patrimonio e o inicia.
    IniciarCursoTecnico {
        curso: super::cursos::CursoTecnico,
        custo: crate::Money,
        conclusao: Date,
    },
    /// O curso acabou: habilitacao, pontos de atributo ou nivel do auxiliar.
    ConcluirCursoTecnico(super::cursos::CursoTecnico),
    /// Item 15 da 4.3: o titulo no historico de cada jogador do elenco.
    RegistrarTituloJogadores {
        titulo: super::premios::TituloJogador,
        jogadores: Vec<crate::PlayerId>,
    },
    /// Itens 16 e 17 da 4.3: premios sem aviso no feed (craque e selecao de
    /// cada campeonato), no historico permanente.
    RegistrarPremios(Vec<super::premios::Premio>),
    /// Item 12 da 4.3: debita a contratacao e troca o auxiliar (nivel 1).
    ContratarAuxiliar {
        perfil: super::cursos::PerfilAuxiliar,
        custo: crate::Money,
    },
}

impl ComandoCarreira {
    /// O alvo na chave de ordenacao; `0` sem entidade.
    pub fn entidade(&self) -> u32 {
        match self {
            Self::DistribuirPontos { coach, .. } => coach.0,
            Self::RegistrarConfianca(a) => a.contrato.0,
            Self::DefinirMetas(m) => m.clube.0,
            Self::RegistrarTitulo { coach, .. } => coach.0,
            Self::GanharPontos { .. }
            | Self::IniciarCursoTecnico { .. }
            | Self::ConcluirCursoTecnico(_)
            | Self::ContratarAuxiliar { .. }
            | Self::RegistrarPremios(_) => 0,
            Self::RegistrarTituloJogadores { titulo, .. } => titulo.clube.0,
            Self::ResponderExclusividade(r) => r.contrato.0,
        }
    }
}

/// K3: o pedido do Aplicar da tela de Carreira: os pontos somados a cada
/// atributo, na ordem de [`AtributosTecnico::todos`](crate::AtributosTecnico::todos)
/// (a lideranca no fim, item 11 da 4.3).
/// A tela acumula os "+" e manda um pedido so; o Desfazer e da tela, antes de
/// mandar. Entra na fila como `UserCommand::Carreira`, que o `cycle.rs`
/// transforma em comandos por [`comandos_do_pedido`].
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PedidoCarreira {
    pub pontos: [u8; 7],
}

/// Confere a distribuicao `pontos` contra o saldo livre e o teto;
/// `anteriores` sao as distribuicoes ja na fila do dia, que gastam o mesmo
/// saldo.
pub fn validar(world: &World, pontos: &[u8; 7], anteriores: &[[u8; 7]]) -> Result<(), CoreError> {
    let coach = world.tecnico_do_usuario().ok_or(CoreError::AcaoInvalida {
        motivo: "sem tecnico do usuario",
    })?;
    let atuais = world
        .tecnicos
        .get(coach)?
        .ficha
        .as_ref()
        .ok_or(CoreError::AcaoInvalida {
            motivo: "tecnico sem ficha",
        })?
        .atributos
        .todos();
    let teto = world.regras_carreira()?.evolucao.teto;
    let soma = |p: &[u8; 7]| p.iter().map(|&v| u16::from(v)).sum::<u16>();
    let gasto: u16 = anteriores.iter().map(soma).sum();
    if soma(pontos) == 0 || soma(pontos) + gasto > world.patrimonio.carreira.pontos_livres {
        return Err(CoreError::AcaoInvalida {
            motivo: "pontos alem do saldo livre",
        });
    }
    for (i, (_, valor)) in atuais.iter().enumerate() {
        let na_fila: u16 = anteriores.iter().map(|p| u16::from(p[i])).sum();
        if u16::from(*valor) + na_fila + u16::from(pontos[i]) > u16::from(teto) {
            return Err(CoreError::AcaoInvalida {
                motivo: "atributo acima do teto",
            });
        }
    }
    Ok(())
}

/// Os comandos da distribuicao ja na fila; o que deixou de valer some sem
/// efeito.
pub fn comandos_do_pedido(world: &World, pedido: &PedidoCarreira) -> Vec<Command> {
    let pontos = &pedido.pontos;
    match (validar(world, pontos, &[]), world.tecnico_do_usuario()) {
        (Ok(()), Some(coach)) => vec![Command::Carreira(ComandoCarreira::DistribuirPontos {
            coach,
            pontos: *pontos,
        })],
        _ => Vec::new(),
    }
}

/// K4: a amostra de hoje do contrato de clube vigente do usuario, se ainda
/// nao houver uma. Roda na etapa `Career`, antes dos deltas do dia.
pub fn comandos_confianca_recente(world: &World) -> Vec<Command> {
    let Some(coach) = world.tecnico_do_usuario() else {
        return Vec::new();
    };
    let vigente = world.contratos.iter().find(|(_, c)| {
        c.coach_id == coach && c.ativo(world.data) && matches!(c.employer, EmployerKind::Clube(_))
    });
    let Some((contrato, c)) = vigente else {
        return Vec::new();
    };
    let ja_tem = world
        .patrimonio
        .carreira
        .confianca
        .last()
        .is_some_and(|a| a.data == world.data && a.contrato == contrato);
    if ja_tem {
        return Vec::new();
    }
    vec![Command::Carreira(ComandoCarreira::RegistrarConfianca(
        AmostraConfianca {
            data: world.data,
            contrato,
            diretoria: c.board_confidence,
            torcida: c.fan_confidence,
        },
    ))]
}

/// K4: a confianca `(diretoria, torcida)` de [`DIAS_DE_CONFIANCA`] dias atras
/// no contrato `contrato`: a amostra mais recente ate aquele dia; num contrato
/// mais novo que isso, a primeira dele. `None` sem amostra.
pub fn confianca_ha_uma_semana(world: &World, contrato: ContractId) -> Option<(u8, u8)> {
    let alvo = world.data.add_days(-DIAS_DE_CONFIANCA).ok()?;
    let do_contrato: Vec<&AmostraConfianca> = world
        .patrimonio
        .carreira
        .confianca
        .iter()
        .filter(|a| a.contrato == contrato)
        .collect();
    do_contrato
        .iter()
        .rev()
        .find(|a| a.data <= alvo)
        .or_else(|| do_contrato.first())
        .map(|a| (a.diretoria, a.torcida))
}

/// Grava o comando no mundo.
pub(crate) fn aplicar(world: &mut World, comando: ComandoCarreira) -> Result<(), CoreError> {
    match comando {
        ComandoCarreira::GanharPontos { pontos } => {
            let c = &mut world.patrimonio.carreira;
            c.pontos_livres = c.pontos_livres.saturating_add(pontos);
            c.pontos_ganhos = c.pontos_ganhos.saturating_add(pontos);
        }
        ComandoCarreira::DistribuirPontos { coach, pontos } => {
            let total: u16 = pontos.iter().map(|&v| u16::from(v)).sum();
            if total > world.patrimonio.carreira.pontos_livres {
                return Err(CoreError::AcaoInvalida {
                    motivo: "pontos alem do saldo livre",
                });
            }
            let teto = world.regras_carreira()?.evolucao.teto;
            let tecnico = world.tecnicos.get_mut(coach)?;
            let ficha = tecnico.ficha.as_mut().ok_or(CoreError::AcaoInvalida {
                motivo: "tecnico sem ficha",
            })?;
            let a = &mut ficha.atributos;
            let attrs = a.todos_mut();
            if attrs
                .iter()
                .zip(pontos)
                .any(|(v, p)| u16::from(**v) + u16::from(p) > u16::from(teto))
            {
                return Err(CoreError::AcaoInvalida {
                    motivo: "atributo acima do teto",
                });
            }
            for (v, p) in attrs.into_iter().zip(pontos) {
                *v += p;
            }
            tecnico.tatica = a.tatica;
            world.patrimonio.carreira.pontos_livres -= total;
        }
        ComandoCarreira::RegistrarConfianca(a) => {
            let corte = a.data.add_days(-DIAS_DE_CONFIANCA)?;
            let h = &mut world.patrimonio.carreira.confianca;
            h.retain(|x| x.contrato == a.contrato && x.data >= corte && x.data < a.data);
            h.push(a);
        }
        ComandoCarreira::DefinirMetas(m) => world.patrimonio.carreira.metas = Some(m),
        ComandoCarreira::RegistrarTitulo {
            coach,
            temporada,
            titulo,
        } => {
            let linha = world
                .tecnicos
                .get_mut(coach)?
                .ranking
                .temporada_mut(temporada);
            if let Err(i) = linha.conquistas.binary_search(&titulo) {
                linha.conquistas.insert(i, titulo);
            }
        }
        ComandoCarreira::ResponderExclusividade(r) => {
            let queda = world.regras_carreira()?.ofertas.liberacao_queda_confianca;
            let c = world.contratos.get_mut(r.contrato)?;
            if r.recusa.is_some() {
                c.board_confidence = c.board_confidence.saturating_sub(queda);
            } else {
                c.exclusive_to_club = false;
            }
            world.patrimonio.carreira.exclusividade = Some(r);
        }
        ComandoCarreira::IniciarCursoTecnico {
            curso,
            custo,
            conclusao,
        } => super::cursos::iniciar(world, curso, custo, conclusao)?,
        ComandoCarreira::ConcluirCursoTecnico(curso) => super::cursos::concluir(world, curso)?,
        ComandoCarreira::RegistrarTituloJogadores { titulo, jogadores } => {
            let mapa = &mut world.premiacoes.titulos_jogadores;
            for j in jogadores {
                let lista = mapa.entry(j).or_default();
                if let Err(i) = lista.binary_search(&titulo) {
                    lista.insert(i, titulo);
                }
            }
        }
        ComandoCarreira::RegistrarPremios(premios) => {
            world.premiacoes.historico.extend(premios);
        }
        ComandoCarreira::ContratarAuxiliar { perfil, custo } => {
            super::cursos::contratar_auxiliar(world, perfil, custo)?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "painel_tests.rs"]
mod tests;
