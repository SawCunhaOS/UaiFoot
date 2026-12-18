//! Propostas iniciais de clubes: leva, contraproposta e posse. Tudo puro e
//! inteiro; so `apply` grava o que estes comandos pedem.

use std::cmp::Reverse;
use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use uaifoot_rules::{FaixaDivisao, OfertasRules, PlayStyle};

use crate::SeedTree;
use crate::rng::{Rng, Sampling};
use crate::{BoardPressureState, Contract, ContractId, EmployerKind};
use crate::{
    Club, ClubId, CoachId, Command, Controle, CoreError, Date, Delegacoes, Ficha, InboxItem,
    InboxItemId, InboxKind, InboxOption, InboxOptionId, InboxStatus, MatchId, ModoJogo, Money,
    NewEntity, Stage, System, SystemTag, Termos, TmpRef, World, delegacoes_do_dia,
};

pub const OPCAO_ACEITAR: InboxOptionId = InboxOptionId(0);
pub const OPCAO_NEGOCIAR: InboxOptionId = InboxOptionId(1);
/// A opcao da politica padrao: prazo vencido e recusa.
pub const OPCAO_RECUSAR: InboxOptionId = InboxOptionId(2);

const PROPOSITO_PERFIL: u32 = 1;
const PROPOSITO_DESEMPATE: u32 = 2;
const PROPOSITO_QUANTIDADE: u32 = 3;
const PROPOSITO_DURACAO: u32 = 4;

const ESTILOS: [PlayStyle; 8] = [
    PlayStyle::MarcacaoAlta,
    PlayStyle::MarcacaoMedia,
    PlayStyle::MarcacaoBaixa,
    PlayStyle::ToqueCurto,
    PlayStyle::BolaLonga,
    PlayStyle::ContraAtaque,
    PlayStyle::AtacarPeloMeio,
    PlayStyle::AtacarPelasLaterais,
];

/// Pedido de ajuste do usuario a uma proposta.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Negociacao {
    pub salario: Money,
    pub duracao_anos: u8,
    pub orcamento: Money,
    /// Item 6 de 16/12/2026: pede o contrato sem exclusividade (livre para
    /// acumular uma selecao); a diretoria decide por
    /// [`sem_exclusividade_na_proposta`].
    #[serde(default)]
    pub sem_exclusividade: bool,
}

/// Por que a diretoria nao abre mao da exclusividade (item 6).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum MotivoExclusividade {
    /// Confianca da diretoria abaixo de `liberacao_confianca_min`.
    ConfiancaBaixa { confianca: u8, minima: u8 },
    /// Reputacao do tecnico abaixo do que a divisao do clube exige.
    ReputacaoBaixa { reputacao: u16, minima: u16 },
}

/// Item 6: a diretoria tira a exclusividade da proposta (na contraproposta)?
/// So se o tecnico ja esta no nivel do clube: reputacao na faixa da divisao,
/// sem folga. Assim a elite (faixa 8,0) so cede a tecnico de ponta, e a Serie
/// B (6,0) a quem a supera; quanto mais o clube quer o tecnico, mais cede.
pub fn sem_exclusividade_na_proposta(
    r: &OfertasRules,
    divisao: u8,
    reputacao: u16,
) -> Result<(), MotivoExclusividade> {
    let minima = faixa(r, divisao).map_or(0, |f| f.reputacao);
    if reputacao < minima {
        return Err(MotivoExclusividade::ReputacaoBaixa { reputacao, minima });
    }
    Ok(())
}

/// Item 6: a diretoria libera o tecnico da exclusividade do contrato vigente
/// (convite de selecao ou pedido no meio do contrato)? Confianca dela de pelo
/// menos `liberacao_confianca_min` e reputacao ate `liberacao_folga_reputacao`
/// abaixo da faixa da divisao do clube.
pub fn liberacao_exclusividade(
    world: &World,
    coach: CoachId,
) -> Result<Result<(), MotivoExclusividade>, CoreError> {
    let (_, c, clube) = contrato_clube(world, coach).ok_or(CoreError::AcaoInvalida {
        motivo: "sem contrato de clube",
    })?;
    let r = &world.regras_carreira()?.ofertas;
    if c.board_confidence < r.liberacao_confianca_min {
        return Ok(Err(MotivoExclusividade::ConfiancaBaixa {
            confianca: c.board_confidence,
            minima: r.liberacao_confianca_min,
        }));
    }
    let divisao = divisao_do_clube(world, world.clubes.get(clube)?, r);
    let minima = faixa(r, divisao)
        .map_or(0, |f| f.reputacao)
        .saturating_sub(r.liberacao_folga_reputacao);
    let reputacao = world.tecnicos.get(coach)?.reputacao;
    Ok(if reputacao < minima {
        Err(MotivoExclusividade::ReputacaoBaixa { reputacao, minima })
    } else {
        Ok(())
    })
}

/// A resposta da diretoria ao ultimo pedido de liberacao (item 6), guardada
/// no [`World`] para a tela e para o intervalo depois de uma recusa.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RespostaExclusividade {
    pub data: Date,
    pub contrato: ContractId,
    /// `None`: a diretoria liberou.
    pub recusa: Option<MotivoExclusividade>,
}

/// Item 6: o pedido de liberacao pode entrar na fila hoje? Exige contrato de
/// clube exclusivo e, depois de uma recusa, `liberacao_intervalo_dias`.
pub fn checar_pedido_exclusividade(world: &World, coach: CoachId) -> Result<(), CoreError> {
    let (id, c, _) = contrato_clube(world, coach).ok_or(CoreError::AcaoInvalida {
        motivo: "sem contrato de clube",
    })?;
    if !c.exclusive_to_club {
        return Err(CoreError::AcaoInvalida {
            motivo: "o contrato ja nao tem exclusividade",
        });
    }
    if let Some(livre) = proximo_pedido_exclusividade(world, id)?
        && world.data < livre
    {
        return Err(CoreError::AcaoInvalida {
            motivo: "a diretoria recusou ha pouco; espere para pedir de novo",
        });
    }
    Ok(())
}

/// Depois de uma recusa ao contrato `id`, o primeiro dia de um novo pedido.
pub fn proximo_pedido_exclusividade(
    world: &World,
    id: ContractId,
) -> Result<Option<Date>, CoreError> {
    let r = &world.regras_carreira()?.ofertas;
    world
        .patrimonio
        .carreira
        .exclusividade
        .filter(|x| x.contrato == id && x.recusa.is_some())
        .map(|x| x.data.add_days(i32::from(r.liberacao_intervalo_dias)))
        .transpose()
}

/// Item 6: a resposta ao pedido de liberacao que entrou na fila ontem. Grava a
/// resposta (e, na recusa, a queda de confianca) e avisa na caixa de entrada.
pub fn responder_pedido_exclusividade(
    world: &World,
    coach: CoachId,
) -> Result<Vec<Command>, CoreError> {
    let (contrato, ..) = contrato_clube(world, coach).ok_or(CoreError::AcaoInvalida {
        motivo: "sem contrato de clube",
    })?;
    let r = &world.regras_carreira()?.ofertas;
    let recusa = liberacao_exclusividade(world, coach)?.err();
    let item = InboxItem {
        id: InboxItemId(0),
        tipo: InboxKind::Contrato,
        criado_em: world.data,
        prazo: world.data.add_days(i32::from(r.prazo_dias))?,
        urgente: false,
        estado: InboxStatus::Pendente,
        opcoes: vec![InboxOption {
            id: super::confidence::OPCAO_CIENTE,
            padrao: true,
        }],
        proposta: None,
    };
    Ok(vec![
        Command::Carreira(super::painel::ComandoCarreira::ResponderExclusividade(
            RespostaExclusividade {
                data: world.data,
                contrato,
                recusa,
            },
        )),
        criar(0, item),
    ])
}

/// Oferta de um clube, guardada no [`InboxItem`] que a carrega.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Proposta {
    pub clube: ClubId,
    pub divisao: u8,
    /// Colocacao final que a diretoria espera.
    pub meta_posicao: u8,
    pub termos: Termos,
    /// `0` na oferta original; cada contraproposta soma um.
    pub rodada: u8,
    /// O ajuste pedido quando o usuario respondeu `Negociar`.
    pub pedido: Option<Negociacao>,
    /// A `Career` ja agiu sobre a resposta.
    pub processada: bool,
    /// Proposta a tecnico empregado: o que o clube interessado paga ao atual
    /// para o liberar (negociavel). `None` na proposta a desempregado e na
    /// renovacao.
    pub multa_troca: Option<Money>,
}

/// O sistema `Carreira`: propostas, contrapropostas e posse. A seed vem de
/// fora do [`World`].
pub struct Career {
    pub seed: u64,
}

impl System for Career {
    fn stage(&self) -> Stage {
        Stage::Career
    }

    fn tag(&self) -> SystemTag {
        SystemTag::Carreira
    }

    fn run(&self, world: &World) -> Vec<Command> {
        // ponytail: os sorteios usam faixas nao vazias, entao so um pack sem
        // regras de oferta cai aqui, e ai nao ha proposta a fazer
        self.try_run(world).unwrap_or_default()
    }

    fn try_run(&self, world: &World) -> Result<Vec<Command>, CoreError> {
        let mut comandos = comandos_carreira(world, self.seed)?;
        // a danca das cadeiras vem depois da confianca do usuario
        comandos.extend(super::ai_coaches::run_ai_coach_carousel(world, self.seed)?);
        comandos.extend(crate::national::run_national_appointments(
            world, self.seed,
        )?);
        comandos.extend(delegacoes_da_vespera(world));
        comandos.extend(super::confidence::comandos_convocacao_proprio_clube(world));
        comandos.extend(super::patrimonio::comandos_patrimonio(world)?);
        // a taxa da licenca tambem cria item: numeracao unica no lote
        renumerar_itens(&mut comandos);
        Ok(comandos)
    }
}

/// Na vespera, o choque de agenda entre clube e selecao do usuario vira
/// `Delegacao` do clube (salvo `EscolherPartida`); escolhas de jogos ja
/// disputados saem.
fn delegacoes_da_vespera(world: &World) -> Option<Command> {
    let amanha = world.data.add_days(1).ok()?;
    let escolhas: Vec<MatchId> = world
        .delegacoes
        .escolhas
        .iter()
        .copied()
        .filter(|&m| world.partidas.get(m).is_ok_and(|f| f.resultado.is_none()))
        .collect();
    let ativas = delegacoes_do_dia(world, amanha, &escolhas)
        .into_iter()
        .map(|d| (amanha, d))
        .collect();
    let novas = Delegacoes { ativas, escolhas };
    (novas != world.delegacoes).then_some(Command::DefinirDelegacoes(novas))
}

/// Soma dos salarios anuais dos contratos vigentes do tecnico (clube e
/// selecao); so a remuneracao acumulada, nunca o caixa do clube.
pub fn remuneracao_anual(world: &World, coach: CoachId) -> Money {
    Money(
        world
            .contratos
            .iter()
            .filter(|(_, c)| c.coach_id == coach && c.ativo(world.data))
            .fold(0i64, |acc, (_, c)| acc.saturating_add(c.salary.0)),
    )
}

/// As opcoes de uma proposta; `negociavel` inclui `Negociar`.
pub fn opcoes_da_proposta(negociavel: bool) -> Vec<InboxOption> {
    let opcao = |id, padrao| InboxOption { id, padrao };
    let mut opcoes = vec![opcao(OPCAO_ACEITAR, false)];
    if negociavel {
        opcoes.push(opcao(OPCAO_NEGOCIAR, false));
    }
    opcoes.push(opcao(OPCAO_RECUSAR, true));
    opcoes
}

fn bps(valor: i64, bps: u16) -> i64 {
    valor.saturating_mul(i64::from(bps)) / 10_000
}

/// A divisao de uma liga: a do pack (Story 18.3) ou a da serie nas regras.
pub fn divisao_da_competicao(def: &uaifoot_rules::CompetitionDef, r: &OfertasRules) -> Option<u8> {
    def.divisao
        .or_else(|| r.divisao_por_serie.get(def.serie_id()).copied())
}

/// Pior divisao do clube nas competicoes que valem na temporada; `1` = elite.
pub fn divisao_do_clube(world: &World, clube: &Club, r: &OfertasRules) -> u8 {
    let Some(origem) = clube.origem.as_ref() else {
        return r.divisao_padrao;
    };
    // as vigentes saem do índice do dia quando há um (`crate::indices`)
    let mut menor: Option<u8> = None;
    crate::indices::para_cada_vigente(world, origem.as_str(), |_, c| {
        let d = &c.def;
        let div =
            divisao_da_competicao(d, r).or_else(|| d.estado.as_ref().map(|_| r.divisao_estadual));
        menor = menor.into_iter().chain(div).min();
    });
    menor.unwrap_or(r.divisao_padrao)
}

/// A faixa da divisao; divisao sem faixa usa a mais baixa.
pub fn faixa(r: &OfertasRules, divisao: u8) -> Option<&FaixaDivisao> {
    r.faixas
        .get(&divisao)
        .or_else(|| r.faixas.values().next_back())
}

/// Salario inicial de um tecnico de reputacao `rep` na faixa.
pub fn salario_de(r: &OfertasRules, f: &FaixaDivisao, rep: u16) -> Money {
    let base = f.orcamento_salarial;
    Money(bps(base, r.salario_base_bps) + bps(bps(base, r.salario_reputacao_bps), rep))
}

/// Completa as clausulas derivadas do salario.
pub fn termos_de(
    r: &OfertasRules,
    divisao: u8,
    salario: Money,
    duracao_anos: u8,
    orcamento: Money,
) -> Termos {
    Termos {
        salario,
        duracao_anos,
        multa_clube: Money(bps(salario.0, r.multa_clube_bps)),
        multa_tecnico: Money(bps(salario.0, r.multa_tecnico_bps)),
        bonus_meta: Money(bps(salario.0, r.bonus_meta_bps)),
        orcamento,
        autonomia: r.autonomia.min(100),
        exclusividade: divisao <= r.exclusividade_ate_divisao,
        clausula_saida: divisao >= r.clausula_saida_a_partir_divisao,
    }
}

/// Quanto o estilo do tecnico combina com o do clube.
fn afinidade(r: &OfertasRules, a: PlayStyle, b: PlayStyle) -> i64 {
    let familia = |s| match s {
        PlayStyle::MarcacaoAlta | PlayStyle::MarcacaoMedia | PlayStyle::MarcacaoBaixa => 0,
        PlayStyle::ToqueCurto | PlayStyle::BolaLonga => 1,
        PlayStyle::ContraAtaque => 2,
        PlayStyle::AtacarPeloMeio | PlayStyle::AtacarPelasLaterais => 3,
    };
    if a == b {
        i64::from(r.afinidade_igual)
    } else if familia(a) == familia(b) {
        i64::from(r.afinidade_familia)
    } else {
        0
    }
}

/// Escore inteiro do clube para o tecnico: reputacao, estilo, salario pedido
/// contra o orcamento e estado natal.
fn escore(
    r: &OfertasRules,
    rep: u16,
    ficha: &Ficha,
    perfil: PlayStyle,
    divisao: u8,
    f: &FaixaDivisao,
    origem: u16,
) -> i64 {
    let dist = i64::from(rep.abs_diff(f.reputacao)).min(10_000);
    let p_rep = i64::from(r.peso_reputacao) * (10_000 - dist) / 10_000;
    let razao = ficha.pretensoes.salario.0.saturating_mul(10_000) / f.orcamento_salarial.max(1);
    let p_sal = i64::from(r.peso_salario) * (20_000 - razao).clamp(0, 10_000) / 10_000;
    let penal = if divisao > ficha.pretensoes.divisao_minima {
        i64::from(r.penalidade_divisao)
    } else {
        0
    };
    p_rep + afinidade(r, ficha.estilo, perfil) + p_sal + i64::from(origem) - penal
}

/// Story 18.3 (AD-20): o bonus do estado natal mais o do clube do pais do
/// tecnico ou, fora dele, da mesma confederacao.
fn bonus_de_origem(world: &World, r: &OfertasRules, ficha: &Ficha, clube: &Club) -> u16 {
    let confederacao = |n| world.selecoes.get(n).ok().and_then(|s| s.confederacao);
    let estado = if clube.estado.as_deref() == Some(ficha.estado_natal.as_str()) {
        r.bonus_estado_natal
    } else {
        0
    };
    estado.saturating_add(if clube.pais == ficha.nacionalidade {
        r.bonus_pais_natal
    } else if confederacao(clube.pais).is_some()
        && confederacao(clube.pais) == confederacao(ficha.nacionalidade)
    {
        r.bonus_continente
    } else {
        0
    })
}

/// A diretoria cede ate a tolerancia; alem da ruptura, retira a proposta.
pub enum Contraoferta {
    Retirada,
    Contra(Termos),
}

/// A contraproposta da diretoria ao `pedido`; `reputacao` e a do tecnico, para
/// o pedido sem exclusividade (item 6): aceito, a clausula sai e o salario cai
/// `sem_exclusividade_desconto_bps`; recusado, a clausula fica e o resto segue.
pub fn contraproposta(
    r: &OfertasRules,
    p: &Proposta,
    pedido: &Negociacao,
    reputacao: u16,
) -> Contraoferta {
    let o = &p.termos;
    let teto = |valor: Money, tol: u16| Money(valor.0.saturating_add(bps(valor.0, tol)));
    if pedido.salario > teto(o.salario, r.ruptura_bps)
        || pedido.orcamento > teto(o.orcamento, r.ruptura_bps)
    {
        return Contraoferta::Retirada;
    }
    let salario = pedido
        .salario
        .min(teto(o.salario, r.tolerancia_salario_bps));
    let orcamento = pedido
        .orcamento
        .min(teto(o.orcamento, r.tolerancia_orcamento_bps));
    let mut termos = termos_de(r, p.divisao, salario, pedido.duracao_anos, orcamento);
    if pedido.sem_exclusividade
        && termos.exclusividade
        && sem_exclusividade_na_proposta(r, p.divisao, reputacao).is_ok()
    {
        let salario = Money(salario.0 - bps(salario.0, r.sem_exclusividade_desconto_bps));
        termos = Termos {
            exclusividade: false,
            ..termos_de(r, p.divisao, salario, pedido.duracao_anos, orcamento)
        };
    }
    Contraoferta::Contra(termos)
}

pub(super) fn item_de(
    world: &World,
    r: &OfertasRules,
    proposta: Proposta,
) -> Result<InboxItem, CoreError> {
    Ok(InboxItem {
        id: InboxItemId(0),
        tipo: InboxKind::Proposta,
        criado_em: world.data,
        prazo: world.data.add_days(i32::from(r.prazo_dias))?,
        urgente: false,
        estado: InboxStatus::Pendente,
        opcoes: opcoes_da_proposta(proposta.rodada < r.rodadas_negociacao),
        proposta: Some(proposta),
    })
}

fn criar(tmp: u32, item: InboxItem) -> Command {
    Command::Create {
        tmp: TmpRef(tmp),
        entity: NewEntity::Inbox(item),
    }
}

/// O que a `Career` pede hoje: posse de contrato vencido, resposta do usuario
/// a propostas e, sem emprego nem proposta aberta, a nova leva.
pub fn comandos_carreira(world: &World, seed: u64) -> Result<Vec<Command>, CoreError> {
    let Some(coach_id) = world.tecnico_do_usuario() else {
        return Ok(Vec::new());
    };
    let mut comandos: Vec<Command> = world
        .contratos
        .iter()
        .filter(|(_, c)| {
            c.coach_id == coach_id && c.start_date <= world.data && c.end_date > world.data
        })
        .filter(|(_, c)| match c.employer {
            crate::EmployerKind::Clube(clube) => world
                .clubes
                .get(clube)
                .is_ok_and(|club| club.tecnico != coach_id),
            crate::EmployerKind::Selecao(nacao) => world
                .clubes
                .iter()
                .any(|(_, k)| k.selecao == Some(nacao) && k.tecnico != coach_id),
        })
        .map(|(id, _)| Command::EfetivarContrato { contrato: id })
        .collect();
    let r = &world.regras_carreira()?.ofertas;
    let abertas =
        |i: &InboxItem| i.tipo == InboxKind::Proposta && i.proposta.is_some_and(|p| !p.processada);
    let respondidas: Vec<(InboxItemId, &InboxItem)> = world
        .inbox
        .iter()
        .filter(|(_, i)| abertas(i) && matches!(i.estado, InboxStatus::Respondido(_)))
        .collect();
    if let Some((id, _)) = respondidas
        .iter()
        .find(|(_, i)| i.estado == InboxStatus::Respondido(OPCAO_ACEITAR))
    {
        comandos.push(Command::AceitarProposta { item: *id });
        return Ok(comandos);
    }
    for (n, (id, item)) in (0..).zip(&respondidas) {
        let Some(proposta) = item.proposta else {
            continue;
        };
        if let (InboxStatus::Respondido(OPCAO_NEGOCIAR), Some(pedido)) =
            (item.estado, proposta.pedido)
            && let Contraoferta::Contra(termos) = contraproposta(
                r,
                &proposta,
                &pedido,
                world.tecnicos.get(coach_id)?.reputacao,
            )
        {
            let contra = Proposta {
                termos,
                rodada: proposta.rodada.saturating_add(1),
                pedido: None,
                processada: false,
                multa_troca: proposta
                    .multa_troca
                    .map(|m| Money(m.0 - bps(m.0, r.desconto_multa_bps))),
                ..proposta
            };
            comandos.push(criar(n, item_de(world, r, contra)?));
        }
        comandos.push(Command::EncerrarProposta { item: *id });
    }
    let sem_contrato = !world
        .contratos
        .iter()
        .any(|(_, c)| c.coach_id == coach_id && c.end_date > world.data);
    // demitido depois da ultima leva: o mercado reabre sem esperar
    let demitido_em = world
        .contratos
        .iter()
        .filter(|(_, c)| c.coach_id == coach_id && c.end_date <= world.data)
        .map(|(_, c)| c.end_date)
        .max();
    let ainda_aberta = world.inbox.iter().any(|(_, i)| {
        abertas(i) && matches!(i.estado, InboxStatus::Pendente | InboxStatus::Respondido(_))
    });
    let ultima = world
        .inbox
        .iter()
        .filter(|(_, i)| i.tipo == InboxKind::Proposta)
        .map(|(_, i)| i.criado_em)
        .max();
    let devida = match ultima {
        None => true,
        Some(d) => {
            d.add_days(i32::from(r.nova_leva_dias))? <= world.data
                || demitido_em.is_some_and(|f| d < f)
        }
    };
    if world.modo == ModoJogo::Carreira && sem_contrato && !ainda_aberta && devida {
        comandos.extend(nova_leva(world, seed, coach_id, r)?);
    }
    comandos.extend(propostas_a_empregado(world, seed, coach_id, r)?);
    comandos.extend(super::painel::comandos_confianca_recente(world));
    comandos.extend(super::metas::comandos_metas(world));
    comandos.extend(super::confidence::comandos_confianca(world)?);
    renumerar_itens(&mut comandos);
    Ok(comandos)
}

/// Cada produtor acima numera seus itens da caixa de entrada a partir de 0;
/// juntos no mesmo lote, o `TmpRef` repetiria (vaga aberta e alerta da
/// diretoria no mesmo dia). Nenhum comando da carreira referencia esses
/// `TmpRef`, e o ID nasce pela ordem do lote: renumerar nao muda o mundo.
pub(super) fn renumerar_itens(comandos: &mut [Command]) {
    let itens = comandos.iter_mut().filter_map(|c| match c {
        Command::Create {
            tmp,
            entity: NewEntity::Inbox(_),
        } => Some(tmp),
        _ => None,
    });
    for (n, tmp) in (0..).zip(itens) {
        *tmp = TmpRef(n);
    }
}

/// O contrato de clube vigente do tecnico.
pub(super) fn contrato_clube(
    world: &World,
    coach: CoachId,
) -> Option<(ContractId, Contract, ClubId)> {
    world.contratos.iter().find_map(|(id, c)| match c.employer {
        EmployerKind::Clube(clube) if c.coach_id == coach && c.ativo(world.data) => {
            Some((id, *c, clube))
        }
        _ => None,
    })
}

pub(super) fn proposta_aberta(world: &World, clube: ClubId) -> bool {
    world.inbox.iter().any(|(_, i)| {
        i.proposta
            .is_some_and(|p| !p.processada && p.clube == clube)
            && matches!(i.estado, InboxStatus::Pendente | InboxStatus::Respondido(_))
    })
}

/// Clubes que acabaram de demitir o tecnico procuram um substituto: o usuario
/// empregado e compativel recebe a proposta, com a multa a pagar ao clube atual.
fn propostas_a_empregado(
    world: &World,
    seed: u64,
    coach_id: CoachId,
    r: &OfertasRules,
) -> Result<Vec<Command>, CoreError> {
    if world.modo != ModoJogo::Carreira {
        return Ok(Vec::new());
    }
    let Some((_, atual, clube_atual)) = contrato_clube(world, coach_id) else {
        return Ok(Vec::new());
    };
    let coach = world.tecnicos.get(coach_id)?;
    let Some(ficha) = coach.ficha.as_ref() else {
        return Ok(Vec::new());
    };
    let selecao = world.contratos.iter().any(|(_, c)| {
        c.coach_id == coach_id
            && c.ativo(world.data)
            && matches!(c.employer, EmployerKind::Selecao(_))
    });
    let multa = atual.multa_proporcional(atual.club_buyout, world.data, r.multa_teto_bps);
    let mut vagas: Vec<(ClubId, Date)> = world
        .contratos
        .iter()
        .filter(|(_, c)| {
            // demitido hoje ou ontem (a `Career` le o mundo antes do dia fechar)
            c.coach_id != coach_id
                && c.severance_due.0 > 0
                && c.end_date <= world.data
                && c.end_date.days() >= world.data.days().saturating_sub(1)
        })
        .filter_map(|(_, c)| match c.employer {
            EmployerKind::Clube(clube) if clube != clube_atual => Some((clube, c.end_date)),
            _ => None,
        })
        .collect();
    vagas.sort();
    vagas.dedup();
    let mut comandos = Vec::new();
    for (clube, vaga_desde) in vagas {
        let divisao = divisao_do_clube(world, world.clubes.get(clube)?, r);
        let Some(f) = faixa(r, divisao) else {
            continue;
        };
        let compativel = divisao <= ficha.pretensoes.divisao_minima
            && coach.reputacao.saturating_add(r.empregado_folga_reputacao) >= f.reputacao;
        // uma proposta desta vaga (aberta, recusada ou expirada) nao se repete
        let ja_ofertada = world.inbox.iter().any(|(_, i)| {
            i.proposta.is_some_and(|p| p.clube == clube) && i.criado_em >= vaga_desde
        });
        // item 10 da 4.3: clube de outro pais pede o curso do exterior
        let licenca = super::patrimonio::licenca_basta(world, coach_id, divisao)
            && super::cursos::habilitado(world, coach_id, EmployerKind::Clube(clube));
        if !compativel || !licenca || ja_ofertada || proposta_aberta(world, clube) {
            continue;
        }
        let faixa_d = u32::from(r.duracao_max.saturating_sub(r.duracao_min)) + 1;
        let duracao = r.duracao_min
            + u8::try_from(
                SeedTree::stream(
                    seed,
                    SystemTag::Carreira,
                    PROPOSITO_DURACAO,
                    world.data,
                    clube.0,
                    None,
                )
                .below(faixa_d)?,
            )
            .unwrap_or(0);
        let termos = termos_de(
            r,
            divisao,
            salario_de(r, f, coach.reputacao),
            duracao,
            Money(f.orcamento_transferencias),
        );
        // exclusividade com selecao ativa: sem tratativa
        if selecao && termos.exclusividade {
            continue;
        }
        let proposta = Proposta {
            clube,
            divisao,
            meta_posicao: f.meta_posicao,
            termos,
            rodada: 0,
            pedido: None,
            processada: false,
            multa_troca: Some(multa),
        };
        comandos.push(criar(
            u32::try_from(comandos.len()).unwrap_or(u32::MAX),
            item_de(world, r, proposta)?,
        ));
    }
    Ok(comandos)
}

/// O contrato do tecnico acumula com `employer`? Um clube e uma selecao no
/// maximo; contrato de clube exclusivo veda a selecao. `ignorar` e o contrato
/// que a troca ou renovacao vai substituir.
pub fn validar_vinculo(
    world: &World,
    coach: CoachId,
    employer: EmployerKind,
    exclusivo: bool,
    ignorar: Option<ContractId>,
) -> Result<(), CoreError> {
    for (id, c) in world.contratos.iter() {
        if c.coach_id != coach || c.end_date <= world.data || Some(id) == ignorar {
            continue;
        }
        match (c.employer, employer) {
            (EmployerKind::Clube(_), EmployerKind::Clube(_))
            | (EmployerKind::Selecao(_), EmployerKind::Selecao(_)) => {
                return Err(CoreError::VinculoDuplicado);
            }
            (EmployerKind::Clube(_), EmployerKind::Selecao(_)) if c.exclusive_to_club => {
                return Err(CoreError::ExclusividadeAtiva);
            }
            (EmployerKind::Selecao(_), EmployerKind::Clube(_)) if exclusivo => {
                return Err(CoreError::ExclusividadeAtiva);
            }
            _ => {}
        }
    }
    Ok(())
}

/// Multa que o tecnico paga ao pedir demissao: zero com clausula de saida.
pub fn multa_de_demissao(c: &Contract, hoje: Date, r: &OfertasRules) -> Money {
    if c.exit_clause {
        Money(0)
    } else {
        c.multa_proporcional(c.coach_buyout, hoje, r.multa_teto_bps)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResignResult {
    NeedsConfirmation {
        penalty: Money,
        waived_by_exit_clause: bool,
    },
    Resigned {
        penalty_charged: Money,
    },
}

/// O que o pedido de demissao faz hoje: sem confirmacao so informa a multa.
pub fn resignation(
    world: &World,
    coach: CoachId,
    confirmed: bool,
) -> Result<ResignResult, CoreError> {
    let (_, c, _) = contrato_clube(world, coach).ok_or(CoreError::AcaoInvalida {
        motivo: "sem contrato de clube",
    })?;
    let penalty = multa_de_demissao(&c, world.data, &world.regras_carreira()?.ofertas);
    if confirmed {
        // a multa sai do patrimonio: sem saldo, o pedido e recusado
        super::patrimonio::exigir_saldo(world, penalty)?;
    }
    Ok(if confirmed {
        ResignResult::Resigned {
            penalty_charged: penalty,
        }
    } else {
        ResignResult::NeedsConfirmation {
            penalty,
            waived_by_exit_clause: c.exit_clause,
        }
    })
}

/// Pedido de demissao: exige confirmacao (o erro traz o valor da multa); ao
/// confirmar, pede a rescisao, que `apply` grava junto com a multa.
pub fn request_resignation(
    world: &World,
    coach: CoachId,
    confirmed: bool,
) -> Result<Vec<Command>, CoreError> {
    match resignation(world, coach, confirmed)? {
        ResignResult::NeedsConfirmation { penalty, .. } => {
            Err(CoreError::ConfirmacaoNecessaria { multa: penalty })
        }
        ResignResult::Resigned { .. } => {
            let (contrato, ..) = contrato_clube(world, coach).ok_or(CoreError::AcaoInvalida {
                motivo: "sem contrato de clube",
            })?;
            Ok(vec![Command::RescindirContrato { contrato }])
        }
    }
}

/// A diretoria responde ao pedido de renovacao ou aumento na caixa de entrada:
/// proposta com o salario pedido (aceite), com o teto que ela cede
/// (contraproposta) ou aviso de recusa. Sem contrato de clube, nada.
pub fn request_contract_renewal(world: &World, coach: CoachId, ask_salary: Money) -> Vec<Command> {
    // ponytail: sem regras de carreira nao ha como avaliar; fica sem resposta
    renovacao(world, coach, ask_salary).unwrap_or_default()
}

fn renovacao(world: &World, coach: CoachId, ask: Money) -> Result<Vec<Command>, CoreError> {
    let Some((_, atual, clube)) = contrato_clube(world, coach) else {
        return Ok(Vec::new());
    };
    let r = &world.regras_carreira()?.ofertas;
    let divisao = divisao_do_clube(world, world.clubes.get(clube)?, r);
    let f = faixa(r, divisao);
    let teto = |tol: u16| Money(atual.salary.0.saturating_add(bps(atual.salary.0, tol)));
    let quer = world
        .relatorios_temporada
        .get(&coach)
        .is_some_and(|x| x.renewal_willingness)
        && atual.board_confidence >= r.renovacao_confianca_min;
    let item = match f {
        Some(f)
            if quer && ask.0 > 0 && ask.0 <= f.orcamento_salarial && ask <= teto(r.ruptura_bps) =>
        {
            let proposta = Proposta {
                clube,
                divisao,
                meta_posicao: f.meta_posicao,
                termos: termos_de(
                    r,
                    divisao,
                    ask.min(teto(r.tolerancia_salario_bps)),
                    r.duracao_padrao,
                    atual.transfer_budget,
                ),
                rodada: 0,
                pedido: None,
                processada: false,
                multa_troca: None,
            };
            item_de(world, r, proposta)?
        }
        _ => InboxItem {
            id: InboxItemId(0),
            tipo: InboxKind::Contrato,
            criado_em: world.data,
            prazo: world.data.add_days(i32::from(r.prazo_dias))?,
            urgente: false,
            estado: InboxStatus::Pendente,
            opcoes: vec![InboxOption {
                id: super::confidence::OPCAO_CIENTE,
                padrao: true,
            }],
            proposta: None,
        },
    };
    Ok(vec![criar(0, item)])
}

/// Ja ha proposta de renovacao ou aumento aberta com o clube atual?
pub fn renovacao_aberta(world: &World, coach: CoachId) -> bool {
    contrato_clube(world, coach).is_some_and(|(_, _, clube)| proposta_aberta(world, clube))
}

/// Decisao de 16/12/2026 (secao 5.0 de `Docs/pendencias.md`, item 9): os
/// clubes com vaga real para o tecnico desempregado. Vaga real e clube sem
/// tecnico (as [`super::candidatura::vagas_abertas`] de clube) ou com o
/// tecnico ameacado: diretoria abaixo do `limiar_alerta` da confianca, ou ja
/// em alerta ou ultimato (`career/confidence.rs`). Os demais clubes so fazem
/// convite. A vaga so conta enquanto a IA espera para preenche-la (o maior
/// entre `candidatura.espera_dias` e `ia.espera_proposta_dias`, como em
/// `ai_coaches::preencher_vagas`): depois disso, ela a preenche no dia.
pub fn clubes_com_vaga_real(world: &World) -> BTreeSet<ClubId> {
    let Ok(regras) = world.regras_carreira() else {
        return BTreeSet::new();
    };
    let limiar = regras.confianca.limiar_alerta;
    let espera =
        i32::from(regras.candidatura.espera_dias).max(i32::from(regras.ia.espera_proposta_dias));
    let ameacados = world
        .contratos
        .iter()
        .filter_map(|(_, c)| match c.employer {
            EmployerKind::Clube(k)
                if c.ativo(world.data)
                    && (c.board_confidence < limiar
                        || c.pressure != BoardPressureState::Normal) =>
            {
                Some(k)
            }
            _ => None,
        });
    super::candidatura::vagas_abertas(world)
        .into_iter()
        .filter(|v| matches!(v.cargo, EmployerKind::Clube(_)))
        .filter(|v| v.desde.add_days(espera).is_ok_and(|d| world.data < d))
        .map(|v| v.clube)
        .chain(ameacados)
        .collect()
}

fn nova_leva(
    world: &World,
    seed: u64,
    coach_id: CoachId,
    r: &OfertasRules,
) -> Result<Vec<Command>, CoreError> {
    let coach = world.tecnicos.get(coach_id)?;
    let Some(ficha) = coach.ficha.as_ref() else {
        return Ok(Vec::new());
    };
    // historico: clube que ja fez proposta ao usuario vai para o fim da fila,
    // e uma nova leva (outra demissao, outra data) traz clubes novos enquanto
    // houver elegiveis
    let ja_ofertou: BTreeSet<ClubId> = world
        .inbox
        .iter()
        .filter_map(|(_, i)| i.proposta.map(|p| p.clube))
        .collect();
    let vagas_reais = clubes_com_vaga_real(world);
    let mut candidatos = Vec::new();
    for (id, clube) in world.clubes.iter() {
        if clube.selecao.is_some() || world.clubes_estrangeiros.contains(&id) {
            continue;
        }
        let ocupado_pelo_usuario = world
            .tecnicos
            .get(clube.tecnico)
            .is_ok_and(|c| c.controle == Controle::Usuario);
        let divisao = divisao_do_clube(world, clube, r);
        let sem_vaga = ficha.passado.is_none() && divisao < r.divisao_minima_sem_passado;
        let Some(f) = faixa(r, divisao) else {
            continue;
        };
        if ocupado_pelo_usuario
            || sem_vaga
            || !super::patrimonio::licenca_basta(world, coach_id, divisao)
            || !super::cursos::habilitado(world, coach_id, EmployerKind::Clube(id))
        {
            continue;
        }
        // o perfil do clube nao muda: a data do sorteio e a do inicio do jogo
        let perfil = SeedTree::stream(
            seed,
            SystemTag::Carreira,
            PROPOSITO_PERFIL,
            world.data_inicial,
            id.0,
            None,
        )
        .below(ESTILOS.len() as u32)?;
        let perfil = ESTILOS
            .get(perfil as usize)
            .copied()
            .unwrap_or(ficha.estilo);
        let origem = bonus_de_origem(world, r, ficha, clube);
        // o sorteio do dia: ruido do escore e desempate
        let mut sorteio = SeedTree::stream(
            seed,
            SystemTag::Carreira,
            PROPOSITO_DESEMPATE,
            world.data,
            id.0,
            None,
        );
        let ruido = i64::from(sorteio.below(u32::from(r.ruido_escore) + 1)?);
        let pontos = escore(r, coach.reputacao, ficha, perfil, divisao, f, origem) + ruido;
        candidatos.push((
            !vagas_reais.contains(&id),
            ja_ofertou.contains(&id),
            Reverse(pontos),
            sorteio.next_u32(),
            id,
            divisao,
            f,
        ));
    }
    // vagas reais primeiro; os convites (clube com tecnico empregado) so
    // completam a leva. Em cada grupo, o historico e depois o escore com ruido
    candidatos.sort_by_key(|&(c, h, p, d, id, ..)| (c, h, p, d, id));
    let faixa_n = u32::from(r.propostas_max.saturating_sub(r.propostas_min)) + 1;
    let n = u32::from(r.propostas_min)
        + SeedTree::stream(
            seed,
            SystemTag::Carreira,
            PROPOSITO_QUANTIDADE,
            world.data,
            coach_id.0,
            None,
        )
        .below(faixa_n)?;
    let estrangeiro = |id: ClubId| {
        world
            .clubes
            .get(id)
            .is_ok_and(|c| c.pais != ficha.nacionalidade)
    };
    let escolhidos = escolher_leva(
        &candidatos
            .iter()
            .map(|&(convite, _, _, _, id, ..)| (convite, estrangeiro(id)))
            .collect::<Vec<_>>(),
        n as usize,
        vagas_estrangeiras(r, coach.reputacao, n as usize),
    );
    let mut comandos = Vec::new();
    let leva = candidatos
        .into_iter()
        .zip(escolhidos)
        .filter_map(|(c, sim)| sim.then_some(c));
    for (tmp, (_, _, _, _, clube, divisao, f)) in (0..).zip(leva) {
        let faixa_d = u32::from(r.duracao_max.saturating_sub(r.duracao_min)) + 1;
        let duracao = r.duracao_min
            + u8::try_from(
                SeedTree::stream(
                    seed,
                    SystemTag::Carreira,
                    PROPOSITO_DURACAO,
                    world.data,
                    clube.0,
                    None,
                )
                .below(faixa_d)?,
            )
            .unwrap_or(0);
        let termos = termos_de(
            r,
            divisao,
            salario_de(r, f, coach.reputacao),
            duracao,
            Money(f.orcamento_transferencias),
        );
        let proposta = Proposta {
            clube,
            divisao,
            meta_posicao: f.meta_posicao,
            termos,
            rodada: 0,
            pedido: None,
            processada: false,
            multa_troca: None,
        };
        comandos.push(criar(tmp, item_de(world, r, proposta)?));
    }
    Ok(comandos)
}

/// Item 5 de 16/12/2026: quantas vagas da leva de `n` vao a clubes de outros
/// paises. Abaixo de `estrangeiro_reputacao_min`, nenhuma; dali em diante uma,
/// subindo em linha reta ate `estrangeiro_fracao_max_bps` da leva na
/// reputacao maxima (`10_000`). A licenca ja filtrou os candidatos.
pub fn vagas_estrangeiras(r: &OfertasRules, reputacao: u16, n: usize) -> usize {
    if reputacao < r.estrangeiro_reputacao_min || n == 0 {
        return 0;
    }
    let faixa = u64::from(10_000u16.saturating_sub(r.estrangeiro_reputacao_min)).max(1);
    let acima = u64::from(reputacao.saturating_sub(r.estrangeiro_reputacao_min)).min(faixa);
    let n64 = n as u64;
    let vagas = n64 * u64::from(r.estrangeiro_fracao_max_bps) * acima / faixa / 10_000;
    usize::try_from(vagas).unwrap_or(n).clamp(1, n)
}

/// Quais candidatos (ja na ordem da leva: `(convite, estrangeiro)`) entram
/// nas `n` vagas. Primeiro os `cota` estrangeiros mais bem colocados, mas um
/// convite estrangeiro so toma vaga que sobraria para convite: com vagas
/// reais bastantes, a leva continua so de vagas reais (decisao J2). Depois,
/// a ordem completa ate fechar `n`.
fn escolher_leva(candidatos: &[(bool, bool)], n: usize, cota: usize) -> Vec<bool> {
    let reais = candidatos.iter().filter(|(convite, _)| !convite).count();
    let mut vagas_de_convite = n.saturating_sub(reais);
    let mut escolhidos = vec![false; candidatos.len()];
    let mut cota = cota;
    for (sim, &(convite, de_fora)) in escolhidos.iter_mut().zip(candidatos) {
        if cota == 0 {
            break;
        }
        if de_fora && (!convite || vagas_de_convite > 0) {
            *sim = true;
            cota -= 1;
            if convite {
                vagas_de_convite -= 1;
            }
        }
    }
    let mut faltam = n.saturating_sub(escolhidos.iter().filter(|s| **s).count());
    for sim in escolhidos.iter_mut().filter(|s| !**s) {
        if faltam == 0 {
            break;
        }
        *sim = true;
        faltam -= 1;
    }
    escolhidos
}

/// O contrato do `coach` com o clube, a partir de hoje (`inicio`).
pub fn data_fim(inicio: Date, termos: &Termos) -> Result<Date, CoreError> {
    inicio.add_days(365 * i32::from(termos.duracao_anos))
}

#[cfg(test)]
#[path = "offers_tests.rs"]
pub(crate) mod tests;
