//! Convocacao: antes de cada data FIFA abre-se o prazo ao tecnico da selecao do
//! usuario; a lista e validada (tamanho, duplicidade, nacionalidade, goleiros,
//! lesao) e, sem resposta no prazo, a politica padrao convoca. Os convocados
//! ficam indisponiveis nos clubes de `D+1` ate o fim da janela. Puro e
//! inteiro; so `apply` grava.

use std::cmp::Reverse;
use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use uaifoot_rules::{Familiarity, SelecaoRules};

use crate::{
    ClubId, Command, CoreError, Date, EmployerKind, EventPriority, GameEventKind, InboxItem,
    InboxItemId, InboxKind, InboxOption, InboxOptionId, InboxStatus, NationId, NewEntity, PlayerId,
    Setor, TmpRef, World, forca_efetiva_posicao, politica_padrao_convocacao,
};

/// A unica opcao do item de convocacao, tambem a da politica padrao.
pub const OPCAO_CONVOCAR: InboxOptionId = InboxOptionId(0);
/// O prazo vence tantos dias antes da janela: a expiracao roda no fim do dia
/// do prazo, a politica padrao no dia seguinte, e os desfalques valem a partir
/// do dia depois dela, o primeiro da janela.
const FOLGA_PRAZO_DIAS: i32 = 2;
const TMP_CONVOCACAO: u32 = 5_000_000;

/// Os convocados de uma selecao para uma janela FIFA.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CallupAssignment {
    pub nation: NationId,
    /// Em ordem de `PlayerId`.
    pub players: Vec<PlayerId>,
    /// Primeiro dia de indisponibilidade nos clubes (`D+1` da confirmacao,
    /// nunca antes do inicio da janela).
    pub from: Date,
    /// Ultimo dia da janela, inclusivo.
    pub until: Date,
    /// O dia `D` em que a lista foi confirmada.
    pub confirmada_em: Date,
}

impl World {
    /// O atleta esta convocado em `data`? So vale para os clubes: a propria
    /// selecao o escala.
    pub fn convocado(&self, jogador: PlayerId, data: Date) -> bool {
        self.convocacoes
            .iter()
            .any(|c| c.from <= data && data <= c.until && c.players.contains(&jogador))
    }
}

fn invalida(motivo: &'static str) -> CoreError {
    CoreError::InvalidCallup { motivo }
}

/// A lista pode ser a convocacao de `nacao` hoje?
pub fn validate_callup_list(
    world: &World,
    nacao: NationId,
    jogadores: &[PlayerId],
) -> Result<(), CoreError> {
    let r = &world.regras_carreira()?.selecao;
    let tamanho = jogadores.len();
    if tamanho < usize::from(r.convocacao_min) || tamanho > usize::from(r.convocacao_max) {
        return Err(invalida("tamanho fora do limite"));
    }
    let mut vistos = BTreeSet::new();
    let mut goleiros = 0usize;
    for &id in jogadores {
        if !vistos.insert(id) {
            return Err(invalida("jogador repetido"));
        }
        let p = world
            .jogadores
            .get(id)
            .map_err(|_| invalida("jogador inexistente"))?;
        if p.pais != nacao {
            return Err(invalida("nacionalidade incompativel"));
        }
        if p.estado.lesao > r.convocacao_lesao_max_dias {
            return Err(invalida("lesionado alem do permitido"));
        }
        goleiros += usize::from(p.setor() == Some(Setor::Goleiro));
    }
    if goleiros < usize::from(r.convocacao_goleiros_min) {
        return Err(invalida("goleiros insuficientes"));
    }
    Ok(())
}

/// A melhor lista elegivel da `nacao`: os goleiros minimos primeiro e o resto
/// pela forca, ate o maximo; empate, o menor ID. `None` se nao fecha uma lista
/// valida.
pub fn melhor_lista(world: &World, nacao: NationId) -> Option<Vec<PlayerId>> {
    let r = &world.regras_carreira().ok()?.selecao;
    let mut candidatos: Vec<(Reverse<u16>, PlayerId, bool)> = world
        .jogadores
        .iter()
        .filter(|(_, p)| {
            p.pais == nacao && !p.aposentado && p.estado.lesao <= r.convocacao_lesao_max_dias
        })
        .filter_map(|(id, p)| {
            let (&posicao, _) = p
                .posicoes
                .iter()
                .find(|&(_, &f)| f == Familiarity::Natural)?;
            let forca = forca_efetiva_posicao(p, posicao, &world.regras_jogadores);
            Some((Reverse(forca), id, p.setor() == Some(Setor::Goleiro)))
        })
        .collect();
    candidatos.sort();
    let goleiros = candidatos
        .iter()
        .filter(|c| c.2)
        .take(usize::from(r.convocacao_goleiros_min));
    let mut lista: BTreeSet<PlayerId> = goleiros.map(|c| c.1).collect();
    for c in &candidatos {
        if lista.len() >= usize::from(r.convocacao_max) {
            break;
        }
        lista.insert(c.1);
    }
    let lista: Vec<PlayerId> = lista.into_iter().collect();
    validate_callup_list(world, nacao, &lista)
        .ok()
        .map(|_| lista)
}

/// A selecao do tecnico do usuario, pelo contrato vigente em `hoje`.
pub(crate) fn selecao_do_usuario(world: &World, hoje: Date) -> Option<NationId> {
    let coach = world.tecnico_do_usuario()?;
    world.contratos.iter().find_map(|(_, c)| match c.employer {
        EmployerKind::Selecao(n) if c.coach_id == coach && c.ativo(hoje) => Some(n),
        _ => None,
    })
}

/// A janela FIFA cujo prazo ja abriu e que ainda nao acabou, a mais proxima.
fn janela_ativa(world: &World, hoje: Date, r: &SelecaoRules) -> Option<(Date, Date)> {
    let antecedencia = i32::from(r.convocacao_antecedencia_dias);
    [hoje.year(), hoje.year().saturating_add(1)]
        .into_iter()
        .flat_map(|ano| {
            world.calendario.fifa_windows.iter().filter_map(move |w| {
                let ini = Date::new(ano, w.start.mes, w.start.dia).ok()?;
                let fim = Date::new(ano, w.end.mes, w.end.dia).ok()?;
                Some((ini, fim))
            })
        })
        .filter(|&(ini, fim)| {
            hoje <= fim && ini.add_days(-antecedencia).is_ok_and(|abre| abre <= hoje)
        })
        .min()
}

fn registro(
    nacao: NationId,
    jogadores: Vec<PlayerId>,
    hoje: Date,
    ini: Date,
    fim: Date,
) -> Option<Command> {
    let from = hoje.add_days(1).ok()?.max(ini);
    Some(Command::RegistrarConvocacao(CallupAssignment {
        nation: nacao,
        players: jogadores,
        from,
        until: fim,
        confirmada_em: hoje,
    }))
}

fn clube_da_selecao(world: &World, nacao: NationId) -> Option<ClubId> {
    world
        .clubes
        .iter()
        .find_map(|(id, c)| (c.selecao == Some(nacao)).then_some(id))
}

/// O dia da caixa de entrada da convocacao do usuario: abre o prazo (item
/// interruptor) e, resolvido o item sem lista, aplica a politica padrao.
pub fn comandos_de_convocacao(world: &World) -> Vec<Command> {
    let Ok(carreira) = world.regras_carreira() else {
        return Vec::new();
    };
    let hoje = world.data;
    let Some(nacao) = selecao_do_usuario(world, hoje) else {
        return Vec::new();
    };
    let Some((ini, fim)) = janela_ativa(world, hoje, &carreira.selecao) else {
        return Vec::new();
    };
    if world
        .convocacoes
        .iter()
        .any(|c| c.nation == nacao && c.until == fim)
    {
        return Vec::new();
    }
    let (Ok(prazo), Some(selecao)) = (
        ini.add_days(-FOLGA_PRAZO_DIAS),
        clube_da_selecao(world, nacao),
    ) else {
        return Vec::new();
    };
    let item = world
        .inbox
        .iter()
        .find(|(_, i)| i.tipo == InboxKind::Convocacao && i.prazo == prazo);
    match item {
        None if hoje <= prazo => vec![
            Command::Create {
                tmp: TmpRef(TMP_CONVOCACAO + nacao.0),
                entity: NewEntity::Inbox(InboxItem {
                    id: InboxItemId(0),
                    tipo: InboxKind::Convocacao,
                    criado_em: hoje,
                    prazo,
                    urgente: true,
                    estado: InboxStatus::Pendente,
                    opcoes: vec![InboxOption {
                        id: OPCAO_CONVOCAR,
                        padrao: true,
                    }],
                    proposta: None,
                }),
            },
            Command::Emit {
                priority: EventPriority::Interrompe,
                kind: GameEventKind::JanelaDeConvocacao { selecao },
            },
        ],
        // a janela chegou sem prazo aberto (cargo assumido tarde) ou o usuario
        // ainda decide
        None => Vec::new(),
        Some((_, i)) if i.estado == InboxStatus::Pendente => Vec::new(),
        // respondido sem lista ou vencido: a politica padrao convoca
        Some(_) => politica_padrao_convocacao(world, nacao)
            .and_then(|lista| registro(nacao, lista, hoje, ini, fim))
            .into_iter()
            .collect(),
    }
}

/// O que `UserCommand::Convocar(lista)` precisa estar valido: a selecao do
/// usuario, o item pendente do prazo e a lista.
pub(crate) fn check_convocar(
    world: &World,
    lista: &[PlayerId],
) -> Result<(NationId, InboxItemId, Date, Date), CoreError> {
    let hoje = world.data;
    let nacao =
        selecao_do_usuario(world, hoje).ok_or_else(|| invalida("sem selecao para convocar"))?;
    let (ini, fim) = janela_ativa(world, hoje, &world.regras_carreira()?.selecao)
        .ok_or_else(|| invalida("sem janela FIFA proxima"))?;
    let prazo = ini.add_days(-FOLGA_PRAZO_DIAS)?;
    let (item, _) = world
        .inbox
        .iter()
        .find(|(_, i)| {
            i.tipo == InboxKind::Convocacao && i.prazo == prazo && i.estado == InboxStatus::Pendente
        })
        .ok_or_else(|| invalida("sem prazo de convocacao aberto"))?;
    validate_callup_list(world, nacao, lista)?;
    Ok((nacao, item, ini, fim))
}

/// A convocacao do usuario: registra a lista e fecha o item do prazo.
pub fn comandos_convocar(world: &World, lista: &[PlayerId]) -> Result<Vec<Command>, CoreError> {
    let (nacao, item, ini, fim) = check_convocar(world, lista)?;
    let registro = registro(nacao, lista.to_vec(), world.data, ini, fim)
        .ok_or_else(|| invalida("data fora do calendario"))?;
    Ok(vec![
        registro,
        Command::ResponderInbox {
            id: item,
            opcao: OPCAO_CONVOCAR,
            negociacao: None,
        },
    ])
}

#[cfg(test)]
#[path = "callup_tests.rs"]
mod tests;
