//! Propostas ativas e contrato do tecnico do usuario.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use uaifoot_core::rules::{StageDef, ZoneKind};
use uaifoot_core::{
    BoardCommentCode, ClubGoal, ClubId, CoachId, Contract, CoreError, Date, EmployerKind,
    EventKind, EventPriority, GameEventKind, InboxItemId, InboxStatus, Lancamento, ModoJogo, Money,
    OpcaoAjustavel, OrigemLancamento, PlayerId, ResignResult, SeasonSummary, Setor, SimState,
    Termos, UserCommand, World, divisao_do_clube, forca_efetiva_posicao, renovacao_aberta,
    resignation,
};

use uaifoot_core::career::offers::{
    MotivoExclusividade, RespostaExclusividade, checar_pedido_exclusividade,
    proximo_pedido_exclusividade, sem_exclusividade_na_proposta,
};

use crate::EngineError;
use crate::dto::{ModoJogoDto, MoneyCents, format_date};
use crate::views::competitions::{chave_premio, nome_premiado};
use crate::views::home::{HomeClubDto, club_dto};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PropostaView {
    pub item: InboxItemId,
    pub clube: ClubId,
    pub divisao: u8,
    pub meta_posicao: u8,
    pub termos: Termos,
    /// `0` na oferta original; cada contraproposta soma um.
    pub rodada: u8,
    pub prazo: Date,
    /// A diretoria ainda aceita um pedido de ajuste.
    pub negociavel: bool,
    /// Item 6 de 16/12/2026: com exclusividade, se a diretoria a tiraria na
    /// contraproposta (`Ok`) ou o motivo da recusa; `None` sem a clausula.
    pub sem_exclusividade: Option<Result<(), MotivoExclusividade>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CarreiraView {
    /// Propostas pendentes, em ordem de ID.
    pub propostas: Vec<PropostaView>,
    /// O contrato do tecnico do usuario, firmado ou aguardando a posse.
    pub contrato: Option<Contract>,
    /// O que o tecnico pagaria ao pedir demissao hoje (zero com clausula de
    /// saida); `None` sem contrato de clube vigente.
    pub multa_saida: Option<Money>,
    /// O contrato de clube vigente veda acumular selecao.
    pub exclusividade_ativa: bool,
    /// Item 6: o pedido de liberacao da exclusividade pode entrar na fila.
    pub exclusividade_pode_pedir: bool,
    /// Item 6: a ultima resposta da diretoria a um pedido de liberacao do
    /// contrato vigente (com o motivo da recusa).
    pub exclusividade_resposta: Option<RespostaExclusividade>,
    /// Item 6: depois de uma recusa, o primeiro dia de um novo pedido.
    pub exclusividade_proximo_pedido: Option<Date>,
    pub pode_pedir_demissao: bool,
    pub pode_pedir_renovacao: bool,
    /// K3/V9: pontos de atributo livres.
    pub pontos_livres: u16,
    /// K3/V9: pontos ganhos desde o inicio do save.
    pub pontos_ganhos: u16,
    /// K3/V9: o teto de cada atributo; o "+" para nele.
    pub teto_atributo: u8,
}

/// K3/V9: confere o pedido do Aplicar da tela de Carreira, com os "+"
/// acumulados na ordem de [`uaifoot_core::AtributosTecnico::todos`] (a
/// lideranca no fim, item 11 da 4.3): recusa o
/// que passa do saldo livre ou do teto. O Desfazer e da tela, antes de mandar.
pub fn pedido_distribuir_pontos(
    world: &World,
    pontos: [u8; 7],
) -> Result<uaifoot_core::PedidoCarreira, CoreError> {
    uaifoot_core::career::painel::validar(world, &pontos, &[])?;
    Ok(uaifoot_core::PedidoCarreira { pontos })
}

/// Projecao pura do `World`; sem RNG nem mutacao.
pub fn carreira_view(world: &World) -> CarreiraView {
    let coach = world.tecnico_do_usuario();
    let propostas = world
        .inbox
        .iter()
        .filter(|(_, i)| i.estado == InboxStatus::Pendente)
        .filter_map(|(id, i)| {
            let p = i.proposta?;
            Some(PropostaView {
                item: id,
                clube: p.clube,
                divisao: p.divisao,
                meta_posicao: p.meta_posicao,
                termos: p.termos,
                rodada: p.rodada,
                prazo: i.prazo,
                negociavel: i
                    .opcoes
                    .iter()
                    .any(|o| o.id == uaifoot_core::OPCAO_NEGOCIAR),
                sem_exclusividade: p.termos.exclusividade.then(|| {
                    let rep = coach
                        .and_then(|c| world.tecnicos.get(c).ok())
                        .map_or(0, |t| t.reputacao);
                    world.regras_carreira().map_or(Ok(()), |r| {
                        sem_exclusividade_na_proposta(&r.ofertas, p.divisao, rep)
                    })
                }),
            })
        })
        .collect();
    let contrato = world
        .contratos
        .iter()
        .filter(|(_, c)| Some(c.coach_id) == coach && c.end_date > world.data)
        .map(|(_, c)| *c)
        // o vigente; sem ele, o que comeca mais cedo
        .min_by_key(|c| (!c.ativo(world.data), c.start_date));
    let multa_saida = coach.and_then(|c| match resignation(world, c, false) {
        Ok(ResignResult::NeedsConfirmation { penalty, .. }) => Some(penalty),
        _ => None,
    });
    let vigente = contrato.filter(|c| {
        c.ativo(world.data) && matches!(c.employer, uaifoot_core::EmployerKind::Clube(_))
    });
    let vigente_id = vigente.map(|c| c.id);
    CarreiraView {
        propostas,
        contrato,
        multa_saida,
        exclusividade_ativa: vigente.is_some_and(|c| c.exclusive_to_club),
        exclusividade_pode_pedir: coach
            .is_some_and(|c| checar_pedido_exclusividade(world, c).is_ok()),
        exclusividade_resposta: world
            .patrimonio
            .carreira
            .exclusividade
            .filter(|r| Some(r.contrato) == vigente_id),
        exclusividade_proximo_pedido: vigente_id
            .and_then(|id| proximo_pedido_exclusividade(world, id).ok().flatten())
            .filter(|d| *d > world.data),
        pode_pedir_demissao: multa_saida.is_some(),
        pode_pedir_renovacao: multa_saida.is_some()
            && coach.is_some_and(|c| !renovacao_aberta(world, c)),
        pontos_livres: world.patrimonio.carreira.pontos_livres,
        pontos_ganhos: world.patrimonio.carreira.pontos_ganhos,
        teto_atributo: world.regras_carreira().map_or(20, |r| r.evolucao.teto),
    }
}

/// Um premio do historico permanente (Story 14.3).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PremioView {
    pub temporada: u16,
    /// `1..=12` no tecnico do mes; `0` nos anuais.
    pub mes: u8,
    /// `tecnicoDoMes`, `tecnicoDoAno`, `tecnicoRevelacao`, `melhorClube`,
    /// `melhorPais`, `melhorDaPosicao`, `bolaDeOuro`, `artilheiro`,
    /// `craqueDoCampeonato` ou `selecaoDoAno`.
    pub tipo: &'static str,
    /// A posicao do `melhorDaPosicao` e a da vaga na `selecaoDoAno`.
    pub posicao: Option<uaifoot_core::rules::Position>,
    /// Item 17 da 4.3: a vaga (`0..11`) na formacao da `selecaoDoAno`.
    pub vaga: Option<u8>,
    /// A competicao do `artilheiro`, do `craqueDoCampeonato` e da
    /// `selecaoDoAno` de um campeonato.
    pub competicao: Option<String>,
    pub vencedor: String,
    pub vinculo: Option<String>,
    pub metrica: i64,
    /// Do tecnico do usuario: entra na galeria de trofeus.
    pub do_usuario: bool,
}

/// Item 20 da 4.3 (17/12/2026): de que premios a tela precisa. A tela de
/// premios escolhe o pais e depois a competicao e so entao pede os dela;
/// nunca monta a lista de todas de uma vez.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EscopoPremios {
    /// Todos: so para listas ja curtas pelo `quem` (a galeria de um tecnico).
    Todos,
    /// Os que nao sao de uma competicao: tecnicos, clubes, Bola de Ouro,
    /// melhores por posicao e a selecao do ano geral.
    Gerais,
    /// Os das competicoes nacionais do pais (artilheiro, craque e selecao).
    Pais(uaifoot_core::NationId),
    /// Os de uma competicao.
    Competicao(uaifoot_core::CompetitionId),
}

/// Item 20: o filtro de [`premios_view`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FiltroPremios {
    /// Por entidade, vencedor ou vinculo.
    pub quem: Option<uaifoot_core::Premiado>,
    pub temporada: Option<u16>,
    pub escopo: EscopoPremios,
}

/// Item 20: o pais de uma competicao nacional, pelo primeiro inscrito do pack;
/// `None` nas continentais e nas de selecoes.
pub fn pais_da_competicao(
    world: &World,
    comp: uaifoot_core::CompetitionId,
) -> Option<uaifoot_core::NationId> {
    let def = &world.competicoes.get(comp).ok()?.def;
    if def.continental() {
        return None;
    }
    let primeiro = def.participantes.first()?;
    world
        .clubes
        .iter()
        .find(|(_, c)| c.origem.as_ref().is_some_and(|s| s.as_str() == primeiro))
        .filter(|(_, c)| c.selecao.is_none())
        .map(|(_, c)| c.pais)
}

/// Item 20: as competicoes do `pais` com premio na `temporada`, em ordem de id,
/// para o seletor da tela (o nome vem junto).
pub fn competicoes_premiadas_view(
    world: &World,
    temporada: u16,
    pais: uaifoot_core::NationId,
) -> Vec<(uaifoot_core::CompetitionId, String)> {
    let comps: BTreeSet<uaifoot_core::CompetitionId> = world
        .premiacoes
        .do_ano(temporada)
        .filter_map(|p| p.tipo.competicao())
        .collect();
    comps
        .into_iter()
        .filter(|&c| pais_da_competicao(world, c) == Some(pais))
        .map(|c| {
            let nome = world
                .competicoes
                .get(c)
                .map_or_else(|_| format!("#{}", c.0), |k| k.def.nome.clone());
            (c, nome)
        })
        .collect()
}

/// Os premios, do mais recente, pelo [`FiltroPremios`].
pub fn premios_view(world: &World, filtro: &FiltroPremios) -> Vec<PremioView> {
    use uaifoot_core::{Premiado, TipoPremio};
    let usuario = world.tecnico_do_usuario().map(Premiado::Tecnico);
    // o pais de cada competicao, calculado uma vez por competicao
    let mut paises: BTreeMap<uaifoot_core::CompetitionId, Option<uaifoot_core::NationId>> =
        BTreeMap::new();
    let mut no_escopo = |t: TipoPremio| match (filtro.escopo, t.competicao()) {
        (EscopoPremios::Todos, _) => true,
        (EscopoPremios::Gerais, c) => c.is_none(),
        (EscopoPremios::Competicao(alvo), c) => c == Some(alvo),
        (EscopoPremios::Pais(_), None) => false,
        (EscopoPremios::Pais(n), Some(c)) => {
            *paises
                .entry(c)
                .or_insert_with(|| pais_da_competicao(world, c))
                == Some(n)
        }
    };
    world
        .premiacoes
        .historico
        .iter()
        .rev()
        .filter(|p| filtro.temporada.is_none_or(|t| p.temporada == t))
        .filter(|p| {
            filtro
                .quem
                .is_none_or(|q| p.vencedor == q || p.vinculo == Some(q))
        })
        .filter(|p| no_escopo(p.tipo))
        .map(|p| {
            let vaga = match p.tipo {
                TipoPremio::SelecaoDoAno { vaga, .. } => Some(vaga),
                _ => None,
            };
            PremioView {
                temporada: p.temporada,
                mes: p.mes,
                tipo: chave_premio(p.tipo),
                posicao: match p.tipo {
                    TipoPremio::MelhorDaPosicao(pos) => Some(pos),
                    TipoPremio::SelecaoDoAno { vaga, .. } => uaifoot_core::FORMACAO_SELECAO
                        .get(usize::from(vaga))
                        .copied(),
                    _ => None,
                },
                vaga,
                competicao: p
                    .tipo
                    .competicao()
                    .and_then(|c| world.competicoes.get(c).ok().map(|x| x.def.nome.clone())),
                vencedor: nome_premiado(world, p.vencedor),
                vinculo: p.vinculo.map(|v| nome_premiado(world, v)),
                metrica: p.metrica,
                do_usuario: Some(p.vencedor) == usuario,
            }
        })
        .collect()
}

/// Item 15 da 4.3: os titulos de um jogador, do mais recente: `(temporada,
/// competicao, clube)`.
pub fn titulos_do_jogador_view(
    world: &World,
    jogador: uaifoot_core::PlayerId,
) -> Vec<(u16, String, String)> {
    world
        .premiacoes
        .titulos_do_jogador(jogador)
        .iter()
        .rev()
        .map(|t| {
            let comp = world
                .competicoes
                .get(t.competicao)
                .map_or_else(|_| format!("#{}", t.competicao.0), |k| k.def.nome.clone());
            (
                t.temporada,
                comp,
                nome_premiado(world, uaifoot_core::Premiado::Clube(t.clube)),
            )
        })
        .collect()
}

/// Uma temporada do historico de carreira (Story 14.4).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TemporadaCarreiraView {
    pub temporada: u16,
    /// Clubes e selecoes da temporada.
    pub vinculos: Vec<String>,
    pub jogos: u16,
    pub vitorias: u16,
    pub empates: u16,
    pub derrotas: u16,
    pub aproveitamento_bps: u16,
    /// Centesimos; `0` sem notas.
    pub nota_media: u16,
    pub titulos: Vec<String>,
    /// `0` sem ranking.
    pub posicao_ranking: u32,
    /// Os premios do tecnico no ano.
    pub premios: Vec<PremioView>,
}

/// Uma decada da carreira, da mais recente.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DecadaView {
    /// O primeiro ano (`2020`).
    pub inicio: u16,
    pub temporadas: Vec<TemporadaCarreiraView>,
    pub jogos: u32,
    pub titulos: usize,
    pub aproveitamento_bps: u16,
}

/// O historico de carreira por decadas e os recordes (Story 14.4).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct HistoricoCarreiraView {
    pub decadas: Vec<DecadaView>,
    /// `(recorde, valor)`, em ordem fixa; vazio sem temporada encerrada.
    pub recordes: Vec<(&'static str, String)>,
}

fn aproveitamento(v: u32, e: u32, j: u32) -> u16 {
    if j == 0 {
        return 0;
    }
    u16::try_from((v * 3 + e) * 10_000 / (j * 3)).unwrap_or(10_000)
}

/// Projecao pura do historico de carreira do tecnico do usuario.
pub fn historico_carreira_view(world: &World) -> HistoricoCarreiraView {
    let Some(coach) = world.tecnico_do_usuario() else {
        return HistoricoCarreiraView::default();
    };
    let premios = premios_view(
        world,
        &FiltroPremios {
            quem: Some(uaifoot_core::Premiado::Tecnico(coach)),
            temporada: None,
            escopo: EscopoPremios::Todos,
        },
    );
    let temporadas: Vec<TemporadaCarreiraView> = world
        .historico_carreira
        .iter()
        .rev()
        .map(|t| TemporadaCarreiraView {
            temporada: t.temporada,
            vinculos: t
                .vinculos
                .iter()
                .map(|e| match *e {
                    EmployerKind::Clube(k) => {
                        nome_premiado(world, uaifoot_core::Premiado::Clube(k))
                    }
                    EmployerKind::Selecao(n) => {
                        nome_premiado(world, uaifoot_core::Premiado::Pais(n))
                    }
                })
                .collect(),
            jogos: t.jogos,
            vitorias: t.vitorias,
            empates: t.empates,
            derrotas: t.derrotas,
            aproveitamento_bps: t.aproveitamento_bps(),
            nota_media: t.nota_media,
            titulos: t
                .titulos
                .iter()
                .map(|&c| {
                    world
                        .competicoes
                        .get(c)
                        .map_or_else(|_| format!("#{}", c.0), |x| x.def.nome.clone())
                })
                .collect(),
            posicao_ranking: t.posicao_ranking,
            premios: premios
                .iter()
                .filter(|p| p.temporada == t.temporada)
                .cloned()
                .collect(),
        })
        .collect();
    let mut recordes = Vec::new();
    if let Some(m) = temporadas
        .iter()
        .filter(|t| t.jogos > 0)
        .max_by_key(|t| (t.aproveitamento_bps, t.temporada))
    {
        recordes.push((
            "melhorAproveitamento",
            format!("{}% em {}", m.aproveitamento_bps / 100, m.temporada),
        ));
    }
    if let Some(m) = temporadas
        .iter()
        .filter(|t| t.posicao_ranking > 0)
        .min_by_key(|t| (t.posicao_ranking, std::cmp::Reverse(t.temporada)))
    {
        recordes.push((
            "melhorRanking",
            format!("{}º em {}", m.posicao_ranking, m.temporada),
        ));
    }
    if let Some(m) = temporadas
        .iter()
        .filter(|t| !t.titulos.is_empty())
        .max_by_key(|t| (t.titulos.len(), t.temporada))
    {
        recordes.push((
            "maisTitulosNumAno",
            format!("{} em {}", m.titulos.len(), m.temporada),
        ));
    }
    if !temporadas.is_empty() {
        let jogos: u32 = temporadas.iter().map(|t| u32::from(t.jogos)).sum();
        let titulos: usize = temporadas.iter().map(|t| t.titulos.len()).sum();
        recordes.push(("jogos", jogos.to_string()));
        recordes.push(("titulos", titulos.to_string()));
        recordes.push(("premios", premios.len().to_string()));
    }
    let mut decadas: Vec<DecadaView> = Vec::new();
    for t in temporadas {
        let inicio = t.temporada / 10 * 10;
        if decadas.last().is_none_or(|d| d.inicio != inicio) {
            decadas.push(DecadaView {
                inicio,
                temporadas: Vec::new(),
                jogos: 0,
                titulos: 0,
                aproveitamento_bps: 0,
            });
        }
        if let Some(d) = decadas.last_mut() {
            d.temporadas.push(t);
        }
    }
    for d in &mut decadas {
        let soma = |f: fn(&TemporadaCarreiraView) -> u16| -> u32 {
            d.temporadas.iter().map(|t| u32::from(f(t))).sum()
        };
        d.jogos = soma(|t| t.jogos);
        d.aproveitamento_bps = aproveitamento(soma(|t| t.vitorias), soma(|t| t.empates), d.jogos);
        d.titulos = d.temporadas.iter().map(|t| t.titulos.len()).sum();
    }
    HistoricoCarreiraView { decadas, recordes }
}

/// Uma linha do extrato do tecnico; `amount` positivo e credito.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WealthEntryDto {
    /// `AAAA-MM-DD`.
    pub date: String,
    /// `salarioClube`, `salarioSelecao`, `bonusMeta`, `multaRescisoria`,
    /// `cursoLicenca` ou `taxaLicenca`.
    pub kind: String,
    /// O clube (ou a selecao) do lancamento; nos de licenca, o nivel
    /// (`0` = C a `3` = Pro).
    pub entity_id: u32,
    pub amount: MoneyCents,
}

/// O extrato de uma temporada.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WealthSeasonDto {
    pub season: u16,
    pub credits: MoneyCents,
    pub debits: MoneyCents,
    /// Em ordem de lancamento.
    pub entries: Vec<WealthEntryDto>,
}

/// Patrimonio pessoal do tecnico do usuario (FR-57), sem o caixa do clube.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoachWealthDto {
    pub balance: MoneyCents,
    /// Da temporada mais recente para a mais antiga.
    pub seasons: Vec<WealthSeasonDto>,
}

fn lancamento_dto(l: &Lancamento) -> WealthEntryDto {
    let (kind, entity_id) = match l.origem {
        OrigemLancamento::SalarioClube(c) => ("salarioClube", c.0),
        OrigemLancamento::SalarioSelecao(n) => ("salarioSelecao", n.0),
        OrigemLancamento::BonusMeta { clube, .. } => ("bonusMeta", clube.0),
        OrigemLancamento::MultaRescisoria(c) => ("multaRescisoria", c.0),
        OrigemLancamento::CursoLicenca(l) => ("cursoLicenca", u32::from(l.nivel())),
        OrigemLancamento::TaxaLicenca { licenca, .. } => {
            ("taxaLicenca", u32::from(licenca.nivel()))
        }
        // itens 10 e 12 da 4.3: o id e o da variante (a tela da o nome)
        OrigemLancamento::Curso(c) => ("curso", crate::views::cursos::codigo_curso(c)),
        OrigemLancamento::Auxiliar(p) => ("auxiliar", p as u32),
    };
    WealthEntryDto {
        date: format_date(l.data),
        kind: kind.to_owned(),
        entity_id,
        amount: MoneyCents(l.valor.0),
    }
}

/// Saldo e extrato por temporada do patrimonio.
pub fn wealth_view(world: &World) -> CoachWealthDto {
    let p = &world.patrimonio;
    let mut temporadas: Vec<u16> = p.extrato.iter().map(|l| l.temporada).collect();
    temporadas.sort_unstable_by(|a, b| b.cmp(a));
    temporadas.dedup();
    let seasons = temporadas
        .into_iter()
        .map(|season| {
            let linhas: Vec<&Lancamento> = p.extrato_da_temporada(season).collect();
            let soma = |credito: bool| {
                MoneyCents(
                    linhas
                        .iter()
                        .filter(|l| (l.valor.0 > 0) == credito)
                        .fold(0i64, |acc, l| acc.saturating_add(l.valor.0)),
                )
            };
            WealthSeasonDto {
                season,
                credits: soma(true),
                debits: soma(false),
                entries: linhas.into_iter().map(lancamento_dto).collect(),
            }
        })
        .collect();
    CoachWealthDto {
        balance: MoneyCents(p.saldo.0),
        seasons,
    }
}

/// Uma proposta de clube pronta para a comparacao lado a lado.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClubOfferDto {
    pub item_id: u32,
    pub club: HomeClubDto,
    /// `1` = elite.
    pub division: u8,
    /// Colocacao final que a diretoria espera.
    pub goal_position: u8,
    /// Salario anual.
    pub salary: MoneyCents,
    pub duration_years: u8,
    pub club_buyout: MoneyCents,
    pub coach_buyout: MoneyCents,
    pub goal_bonus: MoneyCents,
    pub transfer_budget: MoneyCents,
    /// O contrato veda a selecao.
    pub exclusive: bool,
    /// `0` na oferta original; cada contraproposta soma um.
    pub round: u8,
    /// `AAAA-MM-DD`.
    pub deadline: String,
    pub negotiable: bool,
    /// V11 (E25): o salario anual medio dos tecnicos empregados em clubes da
    /// mesma divisao; `None` sem nenhum.
    pub division_avg_salary: Option<MoneyCents>,
    /// Decisao de 16/12/2026 (item 9): `true` se o clube tem vaga real hoje
    /// (sem tecnico ou com o tecnico ameacado); `false` e convite de clube
    /// com tecnico empregado. Lido na hora, por
    /// `career::clubes_com_vaga_real`, sem campo no save.
    pub real_vacancy: bool,
}

/// V11 (E25): o salario anual medio dos contratos de clube vigentes, por
/// divisao do clube.
pub fn media_salarial_por_divisao(world: &World) -> BTreeMap<u8, Money> {
    let Ok(regras) = world.regras_carreira() else {
        return BTreeMap::new();
    };
    let mut somas: BTreeMap<u8, (i64, i64)> = BTreeMap::new();
    for (_, c) in world.contratos.iter().filter(|(_, c)| c.ativo(world.data)) {
        let EmployerKind::Clube(k) = c.employer else {
            continue;
        };
        let Ok(clube) = world.clubes.get(k) else {
            continue;
        };
        let s = somas
            .entry(divisao_do_clube(world, clube, &regras.ofertas))
            .or_default();
        *s = (s.0.saturating_add(c.salary.0), s.1 + 1);
    }
    somas
        .into_iter()
        .map(|(d, (soma, n))| (d, Money(soma / n.max(1))))
        .collect()
}

/// Um clube do catalogo do modo livre.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FreeModeClubDto {
    pub club: HomeClubDto,
    pub division: u8,
    /// UF do clube, quando o pack informa.
    pub state: Option<String>,
}

/// View da tela Propostas: comparacao (carreira) ou catalogo (modo livre).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OffersView {
    /// `None` sem sessao.
    pub mode: Option<ModoJogoDto>,
    pub current_date: Option<String>,
    /// O tecnico ja tem contrato de clube (vigente ou aguardando a posse).
    pub has_club: bool,
    /// Propostas pendentes, sem as que ja tem resposta na fila.
    pub offers: Vec<ClubOfferDto>,
    /// Carreira sem clube e sem proposta: espera a proxima leva.
    pub awaiting_next_batch: bool,
    /// Carreira: ha resposta aceita ou negociada na fila, so falta o dia rodar.
    pub pending_response: bool,
    /// Modo livre no dia 0 e sem contrato; vazio fora disso.
    pub free_clubs: Vec<FreeModeClubDto>,
    /// Divisoes presentes em `free_clubs`, crescentes.
    pub divisions: Vec<u8>,
    /// UFs presentes em `free_clubs`, em ordem alfabetica.
    pub states: Vec<String>,
}

/// O tecnico do usuario ja tem contrato de clube (vigente ou aguardando a posse).
fn tem_clube(world: &World) -> bool {
    let coach = world.tecnico_do_usuario();
    world.contratos.iter().any(|(_, c)| {
        Some(c.coach_id) == coach
            && c.end_date > world.data
            && matches!(c.employer, EmployerKind::Clube(_))
    })
}

/// Respostas ainda na fila: a proposta ja saiu da mesa, so falta o dia rodar.
fn respondidas(world: &World) -> Vec<InboxItemId> {
    world
        .comandos_do_usuario
        .iter()
        .filter_map(|c| match c {
            UserCommand::Responder { id, .. } => Some(*id),
            _ => None,
        })
        .collect()
}

/// Ha resposta aceita ou negociada na fila.
fn resposta_pendente(world: &World) -> bool {
    world.comandos_do_usuario.iter().any(|c| {
        matches!(c, UserCommand::Responder { opcao, .. } if *opcao != uaifoot_core::OPCAO_RECUSAR)
    })
}

/// O mesmo que `!v.has_club && !v.pending_response && !v.offers.is_empty()`
/// sobre [`offers_view`], sem montar a view (medias, vagas e DTOs de clube
/// custam centenas de ms no pack full): desempregado, com proposta pendente
/// na mesa e nada respondido ainda.
pub fn tem_proposta_a_escolher(world: &World) -> bool {
    if tem_clube(world) || resposta_pendente(world) {
        return false;
    }
    let respondidas = respondidas(world);
    world.inbox.iter().any(|(id, i)| {
        i.estado == InboxStatus::Pendente && i.proposta.is_some() && !respondidas.contains(&id)
    })
}

/// Projecao pura da tela Propostas; sem RNG nem mutacao.
pub fn offers_view(state: Option<&SimState>) -> Result<OffersView, CoreError> {
    let Some(sim) = state else {
        return Ok(OffersView {
            mode: None,
            current_date: None,
            has_club: false,
            offers: Vec::new(),
            awaiting_next_batch: false,
            pending_response: false,
            free_clubs: Vec::new(),
            divisions: Vec::new(),
            states: Vec::new(),
        });
    };
    let world = &sim.world;
    let coach = world.tecnico_do_usuario();
    let has_club = tem_clube(world);
    let respondidas = respondidas(world);
    let pending_response = resposta_pendente(world);
    let cents = |m: Money| MoneyCents(m.0);
    let medias = media_salarial_por_divisao(world);
    let vagas_reais = uaifoot_core::career::clubes_com_vaga_real(world);
    let offers: Vec<ClubOfferDto> = carreira_view(world)
        .propostas
        .into_iter()
        .filter(|p| !respondidas.contains(&p.item))
        .map(|p| ClubOfferDto {
            item_id: p.item.0,
            club: club_dto(sim, p.clube),
            division: p.divisao,
            goal_position: p.meta_posicao,
            salary: cents(p.termos.salario),
            duration_years: p.termos.duracao_anos,
            club_buyout: cents(p.termos.multa_clube),
            coach_buyout: cents(p.termos.multa_tecnico),
            goal_bonus: cents(p.termos.bonus_meta),
            transfer_budget: cents(p.termos.orcamento),
            exclusive: p.termos.exclusividade,
            round: p.rodada,
            deadline: format_date(p.prazo),
            negotiable: p.negociavel,
            division_avg_salary: medias.get(&p.divisao).copied().map(cents),
            real_vacancy: vagas_reais.contains(&p.clube),
        })
        .collect();
    let livre = world.modo == ModoJogo::Livre;
    let sem_contrato = coach.is_some_and(|c| world.contratos.iter().all(|(_, k)| k.coach_id != c));
    let escolha_aberta = livre
        && sem_contrato
        && world.data == world.data_inicial
        && !world
            .comandos_do_usuario
            .iter()
            .any(|c| matches!(c, UserCommand::EscolherClube { .. }));
    let mut free_clubs = Vec::new();
    if escolha_aberta {
        let regras = world.regras_carreira()?;
        let elegivel = |id, c: &uaifoot_core::Club| {
            c.selecao.is_none() && !world.clubes_estrangeiros.contains(&id)
        };
        for (id, c) in world.clubes.iter().filter(|&(id, c)| elegivel(id, c)) {
            free_clubs.push(FreeModeClubDto {
                club: club_dto(sim, id),
                division: divisao_do_clube(world, c, &regras.ofertas),
                state: c.estado.clone(),
            });
        }
    }
    let mut divisions: Vec<u8> = free_clubs.iter().map(|f| f.division).collect();
    divisions.sort_unstable();
    divisions.dedup();
    let mut states: Vec<String> = free_clubs.iter().filter_map(|f| f.state.clone()).collect();
    states.sort();
    states.dedup();
    Ok(OffersView {
        mode: Some(if livre {
            ModoJogoDto::Livre
        } else {
            ModoJogoDto::Carreira
        }),
        current_date: Some(format_date(world.data)),
        has_club,
        awaiting_next_batch: !livre
            && coach.is_some()
            && !has_club
            && offers.is_empty()
            && !pending_response,
        pending_response,
        offers,
        free_clubs,
        divisions,
        states,
    })
}

/// `ViewRequest::RelatorioTemporada`: o ultimo relatorio de fim de temporada,
/// pronto para a UI (a nota sai em inteiro e decimo, sem ponto flutuante).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SeasonReportView {
    pub season_year: u16,
    pub club_id: ClubId,
    pub grade_tenths: u8,
    /// `grade_tenths / 10`.
    pub grade_whole: u8,
    /// `grade_tenths % 10`.
    pub grade_decimal: u8,
    pub goal_achieved: bool,
    pub comments: Vec<BoardCommentCode>,
    pub next_season_goal: ClubGoal,
    pub renewal_willingness: bool,
}

/// `None` antes da primeira `Virada` do tecnico; `coach` inexistente e erro.
pub fn relatorio_temporada_view(
    world: &World,
    coach: CoachId,
) -> Result<Option<SeasonReportView>, EngineError> {
    world.tecnicos.get(coach)?;
    Ok(world
        .relatorios_temporada
        .get(&coach)
        .map(|r| SeasonReportView {
            season_year: r.season_year,
            club_id: r.club_id,
            grade_tenths: r.grade_tenths,
            grade_whole: r.grade_tenths / 10,
            grade_decimal: r.grade_tenths % 10,
            goal_achieved: r.goal_achieved,
            comments: r.comments.clone(),
            next_season_goal: r.next_season_goal,
            renewal_willingness: r.renewal_willingness,
        }))
}

/// Opcao de VAR por competicao na projecao de configuracoes do save.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VarCompetitionOptionView {
    pub competition_id: u32,
    pub name: String,
    pub enabled: bool,
    pub var_available: bool,
}

/// Opcoes fixas do save atual (somente leitura apos `new_game`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FixedSaveOptionsView {
    pub pack_id: String,
    pub seed: u64,
    pub modo: ModoJogo,
    pub selecao_alvo: Option<String>,
}

/// Opcoes ajustaveis do save atual (alteradas apenas por `UserCommand::DefinirOpcao`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SaveOptionsView {
    pub var_por_competicao: Vec<VarCompetitionOptionView>,
    pub caos: u8,
    pub interrupcoes: Vec<EventKind>,
    /// Prioridades sobrescritas pelo jogador (o resto usa o padrao).
    pub prioridades: Vec<(EventKind, EventPriority)>,
    pub autosave_dias: u16,
}

/// Projecao pura das opcoes fixas e ajustaveis do save atual.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SettingsView {
    pub has_session: bool,
    pub fixed: Option<FixedSaveOptionsView>,
    pub adjustable: Option<SaveOptionsView>,
}

/// Projecao pura de `SettingsView` a partir do `SimState` (sem mutacao nem RNG).
/// Considera comandos `UserCommand::DefinirOpcao` ainda na fila para refletir
/// imediatamente a escolha do jogador antes do proximo avanco de dia.
pub fn settings_view(state: Option<&SimState>) -> SettingsView {
    let Some(sim) = state else {
        return SettingsView {
            has_session: false,
            fixed: None,
            adjustable: None,
        };
    };

    let world = &sim.world;
    let selecao_alvo = sim.opcoes_fixas.selecao_alvo.map(|nation_id| {
        world
            .selecoes
            .get(nation_id)
            .ok()
            .and_then(|nation| world.nomes.get(nation.nome).ok())
            .map_or_else(|| format!("#{}", nation_id.0), str::to_owned)
    });

    let fixed = FixedSaveOptionsView {
        pack_id: sim.opcoes_fixas.pack_id.clone(),
        seed: sim.opcoes_fixas.seed,
        modo: sim.opcoes_fixas.modo,
        selecao_alvo,
    };

    let mut effective = world.opcoes.clone();
    for cmd in &world.comandos_do_usuario {
        if let UserCommand::DefinirOpcao(opcao) = cmd {
            match opcao {
                OpcaoAjustavel::VarCompeticao { comp, ativo } => {
                    effective.var_por_competicao.insert(*comp, *ativo);
                }
                OpcaoAjustavel::NivelCaos(caos) => {
                    effective.caos = *caos;
                }
                OpcaoAjustavel::Interrupcoes(lista) => {
                    effective.interrupcoes = lista.iter().copied().collect();
                }
                OpcaoAjustavel::Prioridade { tipo, prioridade } => {
                    effective.prioridades.insert(*tipo, *prioridade);
                }
                OpcaoAjustavel::AutosaveDias(dias) => {
                    effective.autosave_dias = *dias;
                }
                OpcaoAjustavel::Fixa(_) => {}
            }
        }
    }

    let var_por_competicao = world
        .competicoes
        .iter()
        .map(|(comp_id, comp)| {
            let var_available = comp.def.var_disponivel;
            let enabled = var_available
                && effective
                    .var_por_competicao
                    .get(&comp_id)
                    .copied()
                    .unwrap_or(true);
            VarCompetitionOptionView {
                competition_id: comp_id.0,
                name: comp.def.nome.clone(),
                enabled,
                var_available,
            }
        })
        .collect();

    let adjustable = SaveOptionsView {
        var_por_competicao,
        caos: effective.caos,
        interrupcoes: effective.interrupcoes.into_iter().collect(),
        prioridades: effective.prioridades.into_iter().collect(),
        autosave_dias: effective.autosave_dias,
    };

    SettingsView {
        has_session: true,
        fixed: Some(fixed),
        adjustable: Some(adjustable),
    }
}

/// Setor de campo de um atleta nos premios de fim de temporada.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PlayerSectorDto {
    Goleiro,
    Defesa,
    Meio,
    Ataque,
}

/// Avaliacao da diretoria emitida na `Virada` para o clube do usuario.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeasonBoardEvaluationDto {
    pub club: HomeClubDto,
    /// Nota em decimos (`0..=100`).
    pub grade_tenths: u8,
    /// Parte inteira (`0..=10`).
    pub grade_whole: u8,
    /// Parte decimal (`0..=9`).
    pub grade_decimal: u8,
    pub goal_achieved: bool,
    /// Chaves deterministicas para `pt-BR/career.json`.
    pub comment_keys: Vec<String>,
    pub next_season_goal_position: u8,
    pub renewal_willingness: bool,
    /// Semente deterministica para variacao coloquial em `textRng.ts`.
    pub seed: u32,
}

/// Resumo de uma competicao na `Virada`: campeao, acessos e rebaixamentos.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeasonCompetitionSummaryDto {
    pub competition_id: u32,
    pub name: String,
    pub champion: Option<HomeClubDto>,
    pub promoted: Vec<HomeClubDto>,
    pub relegated: Vec<HomeClubDto>,
}

/// Atleta premiado (craque ou membro da selecao do campeonato).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeasonAwardPlayerDto {
    pub player_id: u32,
    pub name: String,
    pub club: HomeClubDto,
    pub sector: PlayerSectorDto,
    /// Media da temporada em centesimos (`825` = `8,25`), quando avaliado.
    pub rating_hundredths: Option<u16>,
    pub goals: u16,
}

/// View da tela de fim de temporada (`fim-temporada/`), projetada apos a `Virada`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeasonEndView {
    /// `false` quando nao ha sessao ou nenhuma temporada foi encerrada ainda.
    pub has_season_end: bool,
    pub season_year: Option<u16>,
    pub next_season_year: Option<u16>,
    /// `None` quando o tecnico estava desempregado na `Virada`.
    pub board_evaluation: Option<SeasonBoardEvaluationDto>,
    pub competitions: Vec<SeasonCompetitionSummaryDto>,
    pub best_player: Option<SeasonAwardPlayerDto>,
    pub team_of_the_season: Vec<SeasonAwardPlayerDto>,
}

/// View da tela de demissao (`demissao/`), projetada a partir do evento `TecnicoDemitido`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DismissalView {
    /// `false` quando nao ha demissao ativa pendente para o tecnico do usuario.
    pub active: bool,
    pub club_id: Option<u32>,
    pub club: Option<HomeClubDto>,
    /// `AAAA-MM-DD`.
    pub date: Option<String>,
    /// Multa rescisoria em centavos (`Money(i64)`), sem calculo na UI.
    pub severance_cents: MoneyCents,
    /// Reputacao do tecnico antes da demissao (`0..=100`).
    pub reputation_before: u8,
    /// Reputacao do tecnico apos a demissao (`0..=100`).
    pub reputation_after: u8,
    /// Variacao de reputacao (`reputation_after - reputation_before`).
    pub reputation_delta: i16,
    /// Chave deterministica do motivo para `pt-BR/career.json`.
    pub reason_key: String,
    /// Semente deterministica para variacao coloquial em `textRng.ts`.
    pub seed: u32,
    /// Os jogos do tecnico no contrato demitido (tela 30: "24 · 8V 4E 12D"),
    /// so com as partidas que a virada ainda nao podou.
    #[serde(default)]
    pub games: u16,
    #[serde(default)]
    pub wins: u16,
    #[serde(default)]
    pub draws: u16,
    #[serde(default)]
    pub losses: u16,
}

fn board_comment_key(code: BoardCommentCode) -> String {
    match code {
        BoardCommentCode::Campeao => "campeao",
        BoardCommentCode::MetaCumprida => "metaCumprida",
        BoardCommentCode::MetaNaoCumprida => "metaNaoCumprida",
        BoardCommentCode::SuperouExpectativa => "superouExpectativa",
        BoardCommentCode::DentroDoEsperado => "dentroDoEsperado",
        BoardCommentCode::AbaixoDoEsperado => "abaixoDoEsperado",
        BoardCommentCode::TemporadaExcelente => "temporadaExcelente",
        BoardCommentCode::TemporadaInsatisfatoria => "temporadaInsatisfatoria",
        BoardCommentCode::FinancasSaudaveis => "financasSaudaveis",
        BoardCommentCode::FinancasEmCrise => "financasEmCrise",
        BoardCommentCode::BaseRevelada => "baseRevelada",
    }
    .to_owned()
}

fn latest_closed_season(world: &World) -> Option<(u16, &SeasonSummary)> {
    let recent = world
        .historico
        .recent_seasons
        .iter()
        .next_back()
        .map(|(&y, h)| (y, &h.summary));
    let archived = world
        .historico
        .archived_seasons
        .iter()
        .next_back()
        .map(|(&y, s)| (y, s));
    match (recent, archived) {
        (Some(r), Some(a)) => Some(if r.0 >= a.0 { r } else { a }),
        (Some(r), None) => Some(r),
        (None, Some(a)) => Some(a),
        (None, None) => None,
    }
}

pub(crate) fn sector_dto(setor: Option<Setor>) -> PlayerSectorDto {
    match setor {
        Some(Setor::Goleiro) => PlayerSectorDto::Goleiro,
        Some(Setor::Defesa) => PlayerSectorDto::Defesa,
        Some(Setor::Meio) => PlayerSectorDto::Meio,
        Some(Setor::Ataque) | None => PlayerSectorDto::Ataque,
    }
}

fn season_awards(
    sim: &SimState,
    summary: &SeasonSummary,
) -> (Option<SeasonAwardPlayerDto>, Vec<SeasonAwardPlayerDto>) {
    let world = &sim.world;
    let mut goals_by_player: BTreeMap<PlayerId, u16> = BTreeMap::new();
    let mut participating_clubs: BTreeSet<ClubId> = BTreeSet::new();
    for comp in summary.competitions.values() {
        for &c in &comp.classificacao {
            participating_clubs.insert(c);
        }
        for &c in comp.clubes.keys() {
            participating_clubs.insert(c);
        }
        for art in &comp.artilharia {
            let entry = goals_by_player.entry(art.jogador).or_insert(0);
            *entry = entry.saturating_add(u16::try_from(art.gols).unwrap_or(u16::MAX));
        }
    }
    if participating_clubs.is_empty() {
        for (cid, club) in world.clubes.iter() {
            if club.selecao.is_none() {
                participating_clubs.insert(cid);
            }
        }
    }

    struct Candidate {
        player_id: PlayerId,
        club_id: ClubId,
        name: String,
        sector: PlayerSectorDto,
        rating_hundredths: Option<u16>,
        matches: u16,
        goals: u16,
        strength: u16,
    }

    let mut candidates = Vec::new();
    for &club_id in &participating_clubs {
        let Ok(club) = world.clubes.get(club_id) else {
            continue;
        };
        for &pid in &club.profissionais {
            let Ok(player) = world.jogadores.get(pid) else {
                continue;
            };
            let name = world
                .nomes
                .get(player.nome)
                .map_or_else(|_| format!("#{}", pid.0), str::to_owned);
            let rating_hundredths = player.notas_temporada.media_centesimos(1);
            let goals = goals_by_player.get(&pid).copied().unwrap_or(0);
            let strength = player
                .posicoes
                .keys()
                .map(|&pos| forca_efetiva_posicao(player, pos, &world.regras_jogadores))
                .max()
                .unwrap_or(0);
            candidates.push(Candidate {
                player_id: pid,
                club_id,
                name,
                sector: sector_dto(player.setor()),
                rating_hundredths,
                matches: player.notas_temporada.jogos_avaliados,
                goals,
                strength,
            });
        }
    }

    if candidates.is_empty() {
        return (None, Vec::new());
    }

    candidates.sort_by_key(|c| {
        (
            Reverse(c.rating_hundredths.is_some()),
            Reverse(c.rating_hundredths.unwrap_or(0)),
            Reverse(c.goals),
            Reverse(c.matches),
            Reverse(c.strength),
            c.player_id.0,
        )
    });

    let to_dto = |c: &Candidate| SeasonAwardPlayerDto {
        player_id: c.player_id.0,
        name: c.name.clone(),
        club: club_dto(sim, c.club_id),
        sector: c.sector,
        rating_hundredths: c.rating_hundredths,
        goals: c.goals,
    };

    let best_player = candidates.first().map(to_dto);

    // Selecao do campeonato: 1 goleiro, 4 defensores, 3 meio-campistas, 3 atacantes.
    let quotas = [
        (PlayerSectorDto::Goleiro, 1usize),
        (PlayerSectorDto::Defesa, 4usize),
        (PlayerSectorDto::Meio, 3usize),
        (PlayerSectorDto::Ataque, 3usize),
    ];
    let mut selected_ids = BTreeSet::new();
    let mut team = Vec::with_capacity(11);
    for (sector, quota) in quotas {
        for c in candidates.iter().filter(|c| c.sector == sector).take(quota) {
            if selected_ids.insert(c.player_id) {
                team.push(to_dto(c));
            }
        }
    }
    // Completa ate 11 com os melhores restantes se algum setor tiver menos atletas.
    for c in &candidates {
        if team.len() >= 11 {
            break;
        }
        if selected_ids.insert(c.player_id) {
            team.push(to_dto(c));
        }
    }

    (best_player, team)
}

/// Projecao pura da tela de fim de temporada (`fim-temporada/`); sem RNG nem mutacao.
pub fn season_end_view(state: Option<&SimState>) -> SeasonEndView {
    let Some(sim) = state else {
        return SeasonEndView {
            has_season_end: false,
            season_year: None,
            next_season_year: None,
            board_evaluation: None,
            competitions: Vec::new(),
            best_player: None,
            team_of_the_season: Vec::new(),
        };
    };
    let world = &sim.world;
    let Some((season_year, summary)) = latest_closed_season(world) else {
        return SeasonEndView {
            has_season_end: false,
            season_year: None,
            next_season_year: None,
            board_evaluation: None,
            competitions: Vec::new(),
            best_player: None,
            team_of_the_season: Vec::new(),
        };
    };

    let board_evaluation = world
        .tecnico_do_usuario()
        .and_then(|coach| world.relatorios_temporada.get(&coach))
        .filter(|r| r.season_year == season_year)
        .map(|r| SeasonBoardEvaluationDto {
            club: club_dto(sim, r.club_id),
            grade_tenths: r.grade_tenths,
            grade_whole: r.grade_tenths / 10,
            grade_decimal: r.grade_tenths % 10,
            goal_achieved: r.goal_achieved,
            comment_keys: r.comments.iter().copied().map(board_comment_key).collect(),
            next_season_goal_position: r.next_season_goal.posicao,
            renewal_willingness: r.renewal_willingness,
            seed: u32::from(season_year)
                .wrapping_mul(31)
                .wrapping_add(r.club_id.0),
        });

    let mut competitions = Vec::with_capacity(summary.competitions.len());
    for (&comp_id, comp_summary) in &summary.competitions {
        let comp = world.competicoes.get(comp_id).ok();
        let name = comp.map_or_else(|| format!("#{}", comp_id.0), |c| c.def.nome.clone());
        let champion = comp_summary.campeao.map(|cid| club_dto(sim, cid));

        let mut promoted_ids = Vec::new();
        let mut relegated_ids = Vec::new();
        if let Some(comp) = comp {
            for (&stage_idx, groups) in &comp_summary.tabelas {
                let league_def = match comp.def.fases.get(usize::from(stage_idx)) {
                    Some(StageDef::League(l)) => l,
                    Some(StageDef::Groups(g)) => &g.liga,
                    _ => continue,
                };
                for table in groups {
                    for (idx, row) in table.iter().enumerate() {
                        let pos = u16::try_from(idx + 1).unwrap_or(u16::MAX);
                        for zone in &league_def.zonas {
                            if (zone.from_pos..=zone.to_pos).contains(&pos) {
                                match zone.kind {
                                    ZoneKind::Promotion if !promoted_ids.contains(&row.clube) => {
                                        promoted_ids.push(row.clube);
                                    }
                                    ZoneKind::Relegation if !relegated_ids.contains(&row.clube) => {
                                        relegated_ids.push(row.clube);
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                }
            }
        }

        competitions.push(SeasonCompetitionSummaryDto {
            competition_id: comp_id.0,
            name,
            champion,
            promoted: promoted_ids.into_iter().map(|c| club_dto(sim, c)).collect(),
            relegated: relegated_ids
                .into_iter()
                .map(|c| club_dto(sim, c))
                .collect(),
        });
    }

    let (best_player, team_of_the_season) = season_awards(sim, summary);

    SeasonEndView {
        has_season_end: true,
        season_year: Some(season_year),
        next_season_year: season_year.checked_add(1),
        board_evaluation,
        competitions,
        best_player,
        team_of_the_season,
    }
}

/// Projecao pura da tela de demissao (`demissao/`); sem RNG nem mutacao.
pub fn dismissal_view(state: Option<&SimState>) -> DismissalView {
    let empty = DismissalView {
        active: false,
        club_id: None,
        club: None,
        date: None,
        severance_cents: MoneyCents(0),
        reputation_before: 0,
        reputation_after: 0,
        reputation_delta: 0,
        reason_key: String::new(),
        seed: 0,
        games: 0,
        wins: 0,
        draws: 0,
        losses: 0,
    };
    let Some(sim) = state else {
        return empty;
    };
    let world = &sim.world;
    let Some(coach_id) = world.tecnico_do_usuario() else {
        return empty;
    };
    let Ok(coach) = world.tecnicos.get(coach_id) else {
        return empty;
    };

    // Se ja existe contrato de clube vigente ou futuro, nao ha demissao pendente.
    let has_club_contract = world.contratos.iter().any(|(_, c)| {
        c.coach_id == coach_id
            && c.end_date > world.data
            && matches!(c.employer, EmployerKind::Clube(_))
    });
    if has_club_contract {
        return empty;
    }

    // Busca o evento mais recente de demissao de clube do tecnico do usuario (ignora selecoes).
    let dismissal = world
        .eventos
        .iter()
        .rev()
        .chain(world.eventos_anterior.iter().rev())
        .find_map(|ev| match ev.kind {
            GameEventKind::TecnicoDemitido {
                clube,
                tecnico,
                multa,
            } if tecnico == coach_id
                && !world
                    .clubes
                    .get(clube)
                    .ok()
                    .is_some_and(|c| c.selecao.is_some()) =>
            {
                Some((ev.date, ev.seq, clube, multa))
            }
            _ => None,
        });

    let Some((date, seq, clube, multa)) = dismissal else {
        return empty;
    };

    // Se houve contrato de clube posterior (mesmo ja encerrado), a demissao e antiga.
    let has_newer_club_tenure = world.contratos.iter().any(|(_, c)| {
        c.coach_id == coach_id
            && matches!(c.employer, EmployerKind::Clube(_))
            && c.start_date >= date
    });
    if has_newer_club_tenure {
        return empty;
    }

    // Limita a busca de ultimato a janela do contrato demitido, quando encontrado.
    let dismissed_contract_start = world
        .contratos
        .iter()
        .filter(|(_, c)| {
            c.coach_id == coach_id
                && c.employer == EmployerKind::Clube(clube)
                && c.start_date <= date
                && c.end_date == date
        })
        .map(|(_, c)| c.start_date)
        .max();

    let had_ultimatum = world
        .eventos
        .iter()
        .chain(world.eventos_anterior.iter())
        .any(|ev| {
            ev.date <= date
                && dismissed_contract_start.is_none_or(|start| ev.date >= start)
                && matches!(ev.kind, GameEventKind::UltimatoDado { clube: c, .. } if c == clube)
        });
    let reason_key = if had_ultimatum {
        "ultimatoFalhou".to_owned()
    } else {
        "baixaConfianca".to_owned()
    };

    // Reporta a reputacao real do `World` sem fabricar penalidade inexistente no core.
    let reputation = ((u32::from(coach.reputacao) + 50) / 100).min(100) as u8;

    // os jogos do contrato demitido (sem o inicio dele, o do ano da demissao)
    let desde =
        dismissed_contract_start.unwrap_or_else(|| Date::new(date.year(), 1, 1).unwrap_or(date));
    let campanha = uaifoot_core::career::campanhas(world, |d| desde <= d && d <= date)
        .remove(&coach_id)
        .unwrap_or_default();

    DismissalView {
        active: true,
        club_id: Some(clube.0),
        club: Some(club_dto(sim, clube)),
        date: Some(format_date(date)),
        severance_cents: MoneyCents(multa.0),
        reputation_before: reputation,
        reputation_after: reputation,
        reputation_delta: 0,
        reason_key,
        seed: seq.wrapping_mul(31).wrapping_add(clube.0),
        games: campanha.jogos,
        wins: campanha.vitorias,
        draws: campanha.empates,
        losses: campanha.derrotas,
    }
}

#[cfg(test)]
mod tests {
    use uaifoot_core::{
        BoardPressureState, Coach, Command, ContractId, Controle, InboxItem, InboxKind,
        InboxOption, InboxOptionId, NewEntity, Proposta, TmpRef, apply,
    };

    use super::*;
    use crate::tests::sample_game;

    /// Item 20 da 4.3: o pais filtra so as competicoes dele; os gerais ficam
    /// de fora do filtro por competicao, e vice-versa.
    #[test]
    fn premios_por_pais_e_competicao_nao_trazem_os_outros() -> Result<(), Box<dyn std::error::Error>>
    {
        use uaifoot_core::{Premiado, Premio, TipoPremio};
        let mut w = sample_game()?.sim_state().world.clone();
        // a nacional `a` e `b`, sem pais (o pack de teste so tem um)
        let (a, pais_a) = w
            .competicoes
            .iter()
            .find_map(|(c, _)| pais_da_competicao(&w, c).map(|n| (c, n)))
            .ok_or("sem competicao nacional")?;
        let b = uaifoot_core::CompetitionId(u32::MAX);
        let outro_pais = uaifoot_core::NationId(pais_a.0 + 1);
        let premio = |tipo| Premio {
            temporada: w.season,
            mes: 0,
            tipo,
            vencedor: Premiado::Clube(ClubId(0)),
            vinculo: None,
            metrica: 1,
        };
        let historico = vec![
            premio(TipoPremio::MelhorClube),
            premio(TipoPremio::CraqueDoCampeonato(a)),
            premio(TipoPremio::Artilheiro(b)),
        ];
        w.premiacoes.historico = historico;
        let tipos = |escopo| {
            premios_view(
                &w,
                &FiltroPremios {
                    quem: None,
                    temporada: Some(w.season),
                    escopo,
                },
            )
            .into_iter()
            .map(|p| p.tipo)
            .collect::<Vec<_>>()
        };
        assert_eq!(tipos(EscopoPremios::Gerais), vec!["melhorClube"]);
        assert_eq!(
            tipos(EscopoPremios::Pais(pais_a)),
            vec!["craqueDoCampeonato"]
        );
        assert!(tipos(EscopoPremios::Pais(outro_pais)).is_empty());
        assert_eq!(tipos(EscopoPremios::Competicao(b)), vec!["artilheiro"]);
        assert_eq!(tipos(EscopoPremios::Todos).len(), 3);
        let seletor = competicoes_premiadas_view(&w, w.season, pais_a);
        assert_eq!(seletor.iter().map(|(c, _)| *c).collect::<Vec<_>>(), vec![a]);
        Ok(())
    }

    fn contrato(id: u32, coach: CoachId, clube: u32, inicio: Date, fim: Date) -> Contract {
        Contract {
            id: ContractId(id),
            coach_id: coach,
            employer: uaifoot_core::EmployerKind::Clube(ClubId(clube)),
            start_date: inicio,
            end_date: fim,
            salary: Money(4_000),
            club_buyout: Money(2_000),
            coach_buyout: Money(1_000),
            goal_bonus: Money(0),
            transfer_budget: Money(0),
            autonomy: 50,
            exclusive_to_club: false,
            board_confidence: 60,
            fan_confidence: 60,
            pressure: BoardPressureState::Normal,
            severance_due: Money(0),
            exit_clause: false,
            buyout_charged: Money(0),
        }
    }

    #[test]
    fn view_usa_o_contrato_vigente_depois_da_troca() -> Result<(), Box<dyn std::error::Error>> {
        let mut w = sample_game()?.sim_state().world.clone();
        let mut coach: Coach = w
            .tecnicos
            .iter()
            .next()
            .map(|(_, c)| c.clone())
            .ok_or("sem tecnico")?;
        coach.controle = Controle::Usuario;
        let id = CoachId(w.ids.coach);
        w.tecnicos.insert(id, coach)?;
        w.ids.coach += 1;
        let hoje = w.data;
        // o velho acabou e era exclusivo; o novo vale hoje
        let mut velho = contrato(0, id, 0, hoje.add_days(-400)?, hoje);
        velho.exclusive_to_club = true;
        w.contratos.insert(ContractId(0), velho)?;
        w.contratos
            .insert(ContractId(1), contrato(1, id, 1, hoje, hoje.add_days(730)?))?;
        w.ids.contract = 2;

        let v = carreira_view(&w);
        assert_eq!(v.contrato.map(|c| c.id), Some(ContractId(1)));
        assert_eq!(v.multa_saida, Some(Money(1_000)));
        assert!(!v.exclusividade_ativa);
        assert!(v.pode_pedir_demissao && v.pode_pedir_renovacao);

        // proposta de renovacao aberta: o botao de renovar fecha
        let proposta = Proposta {
            clube: ClubId(1),
            divisao: 4,
            meta_posicao: 4,
            termos: uaifoot_core::termos_de(
                &uaifoot_core::rules::OfertasRules::default(),
                4,
                Money(4_000),
                2,
                Money(0),
            ),
            rodada: 0,
            pedido: None,
            processada: false,
            multa_troca: None,
        };
        let item = InboxItem {
            id: InboxItemId(0),
            tipo: InboxKind::Proposta,
            criado_em: hoje,
            prazo: hoje.add_days(7)?,
            urgente: false,
            estado: InboxStatus::Pendente,
            opcoes: vec![InboxOption {
                id: InboxOptionId(2),
                padrao: true,
            }],
            proposta: Some(proposta),
        };
        apply(
            &mut w,
            Command::Create {
                tmp: TmpRef(0),
                entity: NewEntity::Inbox(item),
            },
        )?;
        let v = carreira_view(&w);
        assert!(v.pode_pedir_demissao && !v.pode_pedir_renovacao);
        Ok(())
    }

    #[test]
    fn historico_de_carreira_por_decadas_com_recordes() -> Result<(), CoreError> {
        let mut w = sample_game()
            .map_err(|_| CoreError::InvalidRange)?
            .sim_state()
            .world
            .clone();
        if w.tecnico_do_usuario().is_none() {
            let id = w.tecnicos.iter().next().map(|(id, _)| id);
            let id = id.ok_or(CoreError::InvalidRange)?;
            w.tecnicos.get_mut(id)?.controle = uaifoot_core::Controle::Usuario;
        }
        for (temporada, v, posicao) in [(2027, 10, 8), (2029, 20, 3), (2031, 5, 0)] {
            w.historico_carreira.push(uaifoot_core::TemporadaCarreira {
                temporada,
                jogos: 30,
                vitorias: v,
                empates: 0,
                derrotas: 30 - v,
                posicao_ranking: posicao,
                ..Default::default()
            });
        }
        let h = historico_carreira_view(&w);
        let decadas: Vec<(u16, usize, u32)> = h
            .decadas
            .iter()
            .map(|d| (d.inicio, d.temporadas.len(), d.jogos))
            .collect();
        assert_eq!(decadas, [(2030, 1, 30), (2020, 2, 60)]);
        assert_eq!(h.decadas[1].temporadas[0].temporada, 2029);
        assert_eq!(h.decadas[1].aproveitamento_bps, 5_000);
        assert_eq!(
            h.recordes[0],
            ("melhorAproveitamento", "66% em 2029".to_owned())
        );
        assert_eq!(h.recordes[1], ("melhorRanking", "3º em 2029".to_owned()));
        Ok(())
    }

    #[test]
    fn patrimonio_por_temporada_do_mais_recente() -> Result<(), CoreError> {
        let mut w = sample_game()
            .map_err(|_| CoreError::InvalidRange)?
            .sim_state()
            .world
            .clone();
        let lancar = |w: &mut World, valor| {
            apply(
                w,
                Command::LancarPatrimonio {
                    origem: OrigemLancamento::SalarioClube(ClubId(1)),
                    valor: Money(valor),
                },
            )
        };
        lancar(&mut w, 1_000)?;
        w.season += 1;
        lancar(&mut w, 500)?;
        apply(
            &mut w,
            Command::LancarPatrimonio {
                origem: OrigemLancamento::MultaRescisoria(ClubId(1)),
                valor: Money(-300),
            },
        )?;
        let v = wealth_view(&w);
        assert_eq!(v.balance, MoneyCents(1_200));
        let resumo: Vec<_> = v
            .seasons
            .iter()
            .map(|t| (t.season, t.credits, t.debits, t.entries.len()))
            .collect();
        assert_eq!(
            resumo,
            [
                (w.season, MoneyCents(500), MoneyCents(-300), 2),
                (w.season - 1, MoneyCents(1_000), MoneyCents(0), 1),
            ]
        );
        assert_eq!(v.seasons[0].entries[1].kind, "multaRescisoria");
        Ok(())
    }

    fn jogo(
        modo: crate::dto::ModoJogoDto,
    ) -> Result<crate::GameSession, Box<dyn std::error::Error>> {
        use crate::dto::{ModoJogoDto, NewGameRequest};
        use crate::novo_jogo::{AtributosTecnicoDto, CoachDraftDto, new_game_from_request};
        let (pack, _) = crate::build_pack(&crate::tests::sample_files()?)?;
        let coach = (modo == ModoJogoDto::Carreira).then(|| CoachDraftDto {
            nome: "Tite Junior".to_owned(),
            atributos: AtributosTecnicoDto {
                tatica: 5,
                leitura_de_jogo: 5,
                motivacao: 5,
                gestao_de_elenco: 5,
                desenvolvimento: 5,
                negociacao: 5,
            },
        });
        Ok(new_game_from_request(
            &pack,
            &NewGameRequest {
                pack_id: "mini".to_owned(),
                seed: 7,
                modo,
                coach,
                options: None,
            },
        )?)
    }

    #[test]
    fn media_salarial_da_divisao_so_conta_contratos_de_clube_vigentes()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut w = sample_game()?.sim_state().world.clone();
        let hoje = w.data;
        let fim = hoje.add_days(300)?;
        let antes = hoje.add_days(-300)?;
        let coach = w
            .tecnicos
            .iter()
            .next()
            .map(|(k, _)| k)
            .ok_or("sem tecnico")?;
        w.contratos = uaifoot_core::Arena::new();
        for (id, clube, salario, de, ate) in [
            (0, 0, 1_000, hoje, fim),
            (1, 1, 3_000, hoje, fim),
            // encerrado: fica de fora
            (2, 2, 99_000, antes, hoje.add_days(-1)?),
        ] {
            let mut c = contrato(id, coach, clube, de, ate);
            c.salary = Money(salario);
            w.contratos.insert(ContractId(id), c)?;
        }
        let regras = w.regras_carreira()?.ofertas.clone();
        let div = |k: u32| -> Result<u8, Box<dyn std::error::Error>> {
            Ok(divisao_do_clube(&w, w.clubes.get(ClubId(k))?, &regras))
        };
        let m = media_salarial_por_divisao(&w);
        if div(0)? == div(1)? {
            assert_eq!(m.get(&div(0)?), Some(&Money(2_000)));
        } else {
            assert_eq!(m.get(&div(0)?), Some(&Money(1_000)));
        }
        assert!(m.values().all(|v| v.0 < 99_000));
        Ok(())
    }

    #[test]
    fn pontos_livres_e_o_pedido_respeitam_o_saldo() -> Result<(), Box<dyn std::error::Error>> {
        let mut w = jogo(crate::dto::ModoJogoDto::Carreira)?
            .sim_state()
            .world
            .clone();
        apply(
            &mut w,
            Command::Carreira(uaifoot_core::ComandoCarreira::GanharPontos { pontos: 3 }),
        )?;
        assert!(pedido_distribuir_pontos(&w, [2, 2, 0, 0, 0, 0, 0]).is_err());
        let pedido = pedido_distribuir_pontos(&w, [2, 0, 0, 0, 0, 0, 0])?;
        let coach = w.tecnico_do_usuario().ok_or("sem tecnico")?;
        apply(
            &mut w,
            Command::Carreira(uaifoot_core::ComandoCarreira::DistribuirPontos {
                coach,
                pontos: pedido.pontos,
            }),
        )?;
        let v = carreira_view(&w);
        assert_eq!((v.pontos_livres, v.pontos_ganhos), (1, 3));
        Ok(())
    }

    #[test]
    fn carreira_espera_a_leva_mostra_as_ofertas_e_esconde_as_recusadas()
    -> Result<(), Box<dyn std::error::Error>> {
        use crate::dto::{ModoJogoDto, UserCommandDto, apply_user_command_dto};
        let mut s = jogo(ModoJogoDto::Carreira)?;
        let v = offers_view(Some(s.sim_state()))?;
        assert!(v.awaiting_next_batch && v.offers.is_empty() && v.free_clubs.is_empty());
        s.advance()?;
        let v = offers_view(Some(s.sim_state()))?;
        assert!((3..=5).contains(&v.offers.len()), "{}", v.offers.len());
        assert!(!v.awaiting_next_batch && !v.has_club);
        assert!(v.offers.iter().all(|o| o.negotiable && o.salary.0 > 0));
        for o in &v.offers {
            apply_user_command_dto(
                &mut s,
                UserCommandDto::RecusarProposta { item_id: o.item_id },
            )?;
        }
        let v = offers_view(Some(s.sim_state()))?;
        assert!(v.offers.is_empty() && v.awaiting_next_batch);
        Ok(())
    }

    #[test]
    fn tem_proposta_a_escolher_bate_com_a_offers_view() -> Result<(), Box<dyn std::error::Error>> {
        use crate::dto::{ModoJogoDto, UserCommandDto, apply_user_command_dto};
        let pela_view = |s: &crate::GameSession| -> Result<bool, CoreError> {
            let v = offers_view(Some(s.sim_state()))?;
            Ok(!v.has_club && !v.pending_response && !v.offers.is_empty())
        };
        let mut s = jogo(ModoJogoDto::Carreira)?;
        let mut vistos = Vec::new();
        // sem leva, com leva, com uma recusada, com uma aceita e com clube
        for passo in 0..5 {
            let rapida = tem_proposta_a_escolher(&s.sim_state().world);
            assert_eq!(rapida, pela_view(&s)?, "passo {passo}");
            vistos.push(rapida);
            let ofertas = offers_view(Some(s.sim_state()))?.offers;
            match (passo, ofertas.first()) {
                (1, Some(o)) => apply_user_command_dto(
                    &mut s,
                    UserCommandDto::RecusarProposta { item_id: o.item_id },
                )?,
                (2, Some(o)) => apply_user_command_dto(
                    &mut s,
                    UserCommandDto::AceitarProposta { item_id: o.item_id },
                )?,
                _ => {
                    s.advance()?;
                }
            }
        }
        assert!(
            vistos.contains(&true) && vistos.contains(&false),
            "{vistos:?}"
        );
        Ok(())
    }

    #[test]
    fn aceitar_leva_a_um_clube_apos_avancar() -> Result<(), Box<dyn std::error::Error>> {
        use crate::dto::{ModoJogoDto, UserCommandDto, apply_user_command_dto};
        let mut s = jogo(ModoJogoDto::Carreira)?;
        s.advance()?;
        let item_id = offers_view(Some(s.sim_state()))?
            .offers
            .first()
            .ok_or("sem oferta")?
            .item_id;
        apply_user_command_dto(&mut s, UserCommandDto::AceitarProposta { item_id })?;
        s.advance()?;
        assert!(offers_view(Some(s.sim_state()))?.has_club);
        Ok(())
    }

    #[test]
    fn livre_lista_clubes_no_dia_zero_e_escolher_firma_contrato()
    -> Result<(), Box<dyn std::error::Error>> {
        use crate::dto::{ModoJogoDto, UserCommandDto, apply_user_command_dto};
        let mut s = jogo(ModoJogoDto::Livre)?;
        let v = offers_view(Some(s.sim_state()))?;
        assert_eq!(v.mode, Some(ModoJogoDto::Livre));
        assert!(!v.free_clubs.is_empty() && !v.awaiting_next_batch && !v.divisions.is_empty());
        let club_id = v.free_clubs[0].club.id;
        apply_user_command_dto(&mut s, UserCommandDto::EscolherClube { club_id })?;
        assert!(offers_view(Some(s.sim_state()))?.free_clubs.is_empty());
        s.advance()?;
        assert!(offers_view(Some(s.sim_state()))?.has_club);
        assert_eq!(
            crate::views::home::home_view(Some(s.sim_state()))
                .club
                .map(|c| c.id),
            Some(club_id)
        );
        Ok(())
    }

    #[test]
    fn negociar_enfileira_o_pedido_esconde_a_oferta_e_responde_no_dia()
    -> Result<(), Box<dyn std::error::Error>> {
        use crate::dto::{ModoJogoDto, UserCommandDto, apply_user_command_dto};
        use uaifoot_core::{Money, Negociacao, OPCAO_NEGOCIAR};
        let mut s = jogo(ModoJogoDto::Carreira)?;
        s.advance()?;
        let o = offers_view(Some(s.sim_state()))?
            .offers
            .into_iter()
            .next()
            .ok_or("sem oferta")?;
        let (salario, orcamento) = (o.salary.0 + o.salary.0 / 20, o.transfer_budget.0);
        apply_user_command_dto(
            &mut s,
            UserCommandDto::NegociarProposta {
                item_id: o.item_id,
                salario: MoneyCents(salario),
                duracao_anos: o.duration_years,
                orcamento: MoneyCents(orcamento),
            },
        )?;
        let fila = &s.sim_state().world.comandos_do_usuario;
        assert!(fila.iter().any(|c| matches!(c,
        UserCommand::Responder { id, opcao, negociacao: Some(n) }
            if id.0 == o.item_id && *opcao == OPCAO_NEGOCIAR
                && *n == Negociacao {
                    salario: Money(salario),
                    duracao_anos: o.duration_years,
                    orcamento: Money(orcamento),
                    sem_exclusividade: false,
                })));
        let v = offers_view(Some(s.sim_state()))?;
        assert!(v.pending_response && !v.awaiting_next_batch);
        assert!(v.offers.iter().all(|x| x.item_id != o.item_id));
        s.advance()?;
        let v = offers_view(Some(s.sim_state()))?;
        assert!(v.offers.iter().all(|x| x.item_id != o.item_id));
        assert!(v.offers.iter().any(|x| x.round >= 1), "sem contraproposta");
        Ok(())
    }

    #[test]
    fn negociar_recusa_valores_invalidos() -> Result<(), Box<dyn std::error::Error>> {
        use crate::dto::{ModoJogoDto, UserCommandDto, apply_user_command_dto};
        let mut s = jogo(ModoJogoDto::Carreira)?;
        s.advance()?;
        let item_id = offers_view(Some(s.sim_state()))?.offers[0].item_id;
        for (salario, duracao_anos, orcamento) in
            [(0, 2, 10), (-1, 2, 10), (10, 0, 10), (10, 2, -1)]
        {
            let r = apply_user_command_dto(
                &mut s,
                UserCommandDto::NegociarProposta {
                    item_id,
                    salario: MoneyCents(salario),
                    duracao_anos,
                    orcamento: MoneyCents(orcamento),
                },
            );
            assert!(matches!(
                r,
                Err(crate::EngineError::Core(
                    uaifoot_core::CoreError::NegociacaoInvalida {
                        motivo: "valores fora da faixa"
                    }
                ))
            ));
        }
        assert!(s.sim_state().world.comandos_do_usuario.is_empty());
        Ok(())
    }

    #[test]
    fn comandos_de_proposta_com_alvo_errado_sao_recusados() -> Result<(), Box<dyn std::error::Error>>
    {
        use crate::dto::{ModoJogoDto, UserCommandDto, apply_user_command_dto};
        let mut s = jogo(ModoJogoDto::Carreira)?;
        s.advance()?;
        let v = offers_view(Some(s.sim_state()))?;
        // um id que nao e proposta de clube (nao existe) e escolher clube em carreira
        assert!(matches!(
            apply_user_command_dto(&mut s, UserCommandDto::AceitarProposta { item_id: 9_999 }),
            Err(crate::EngineError::Core(
                uaifoot_core::CoreError::InboxRespostaInvalida { item: 9_999 }
            ))
        ));
        assert!(matches!(
            apply_user_command_dto(&mut s, UserCommandDto::RecusarProposta { item_id: 9_999 }),
            Err(crate::EngineError::Core(
                uaifoot_core::CoreError::InboxRespostaInvalida { item: 9_999 }
            ))
        ));
        let club_id = v.offers[0].club.id;
        assert!(matches!(
            apply_user_command_dto(&mut s, UserCommandDto::EscolherClube { club_id }),
            Err(crate::EngineError::Core(
                uaifoot_core::CoreError::EscolhaClubeInvalida {
                    motivo: "so no modo livre"
                }
            ))
        ));
        assert!(s.sim_state().world.comandos_do_usuario.is_empty());
        Ok(())
    }

    #[test]
    fn regras_ausentes_propagam_erro_na_escolha_do_modo_livre()
    -> Result<(), Box<dyn std::error::Error>> {
        let s = jogo(crate::dto::ModoJogoDto::Livre)?;
        let mut st = s.sim_state().clone();
        st.world.regras.clear();
        assert!(matches!(
            offers_view(Some(&st)),
            Err(uaifoot_core::CoreError::UnknownRuleSet(_))
        ));
        Ok(())
    }
}

#[cfg(test)]
mod career_views {
    use std::collections::BTreeMap;

    use uaifoot_core::{
        BoardCommentCode, ClubGoal, ClubId, Coach, CoachId, CompetitionSummary, Controle, Date,
        EventPriority, FullSeasonHistory, GameEvent, GameEventKind, Money, SeasonReport,
        SeasonSummary,
    };

    use super::*;
    use crate::GameSession;
    use crate::dto::{ViewKey, serialize_view};
    use crate::tests::sample_game;

    fn add_user_coach(
        w: &mut World,
        reputacao: u16,
    ) -> Result<CoachId, Box<dyn std::error::Error>> {
        let mut coach: Coach = w
            .tecnicos
            .iter()
            .next()
            .map(|(_, c)| c.clone())
            .ok_or("sem tecnico")?;
        coach.controle = Controle::Usuario;
        coach.reputacao = reputacao;
        let id = CoachId(w.ids.coach);
        w.tecnicos.insert(id, coach)?;
        w.ids.coach += 1;
        Ok(id)
    }

    #[test]
    fn season_end_view_sem_temporada_encerrada_retorna_estado_vazio()
    -> Result<(), Box<dyn std::error::Error>> {
        let s = sample_game()?;
        let v = season_end_view(Some(s.sim_state()));
        assert!(!v.has_season_end);
        assert!(v.season_year.is_none());
        assert!(v.board_evaluation.is_none());
        assert!(v.competitions.is_empty());
        assert!(v.best_player.is_none());
        assert!(v.team_of_the_season.is_empty());

        let empty = season_end_view(None);
        assert!(!empty.has_season_end);
        Ok(())
    }

    #[test]
    fn season_end_view_com_clube_e_desempregado_serializam_corretamente()
    -> Result<(), Box<dyn std::error::Error>> {
        let s = sample_game()?;
        let mut st = s.sim_state().clone();
        let coach_id = add_user_coach(&mut st.world, 4_200)?;

        let comp_id = st
            .world
            .competicoes
            .iter()
            .next()
            .map(|(id, _)| id)
            .ok_or("sem competicao")?;
        let clubes: Vec<ClubId> = st
            .world
            .clubes
            .iter()
            .filter(|(_, c)| c.selecao.is_none())
            .map(|(id, _)| id)
            .take(4)
            .collect();
        let campeao = clubes[0];

        // Dá nota de temporada para um jogador do campeao para garantir craque deterministico.
        let craque_id = st.world.clubes.get(campeao)?.profissionais[0];
        st.world
            .jogadores
            .get_mut(craque_id)?
            .notas_temporada
            .registrar(Some(19));

        let mut competitions = BTreeMap::new();
        competitions.insert(
            comp_id,
            CompetitionSummary {
                campeao: Some(campeao),
                classificacao: clubes.clone(),
                tabelas: BTreeMap::new(),
                artilharia: Vec::new(),
                clubes: BTreeMap::new(),
            },
        );
        let summary = SeasonSummary {
            year: 2026,
            competitions,
        };
        st.world.historico.recent_seasons.insert(
            2026,
            FullSeasonHistory {
                summary,
                ligas: BTreeMap::new(),
                chaves: BTreeMap::new(),
            },
        );

        // 1) Virada desempregado: sem relatorio da diretoria para 2026.
        let v_unemployed = season_end_view(Some(&st));
        assert!(v_unemployed.has_season_end);
        assert_eq!(v_unemployed.season_year, Some(2026));
        assert_eq!(v_unemployed.next_season_year, Some(2027));
        assert!(v_unemployed.board_evaluation.is_none());
        assert_eq!(v_unemployed.competitions.len(), 1);
        assert_eq!(
            v_unemployed.competitions[0].champion.as_ref().map(|c| c.id),
            Some(campeao.0)
        );
        assert_eq!(
            v_unemployed.best_player.as_ref().map(|p| p.player_id),
            Some(craque_id.0)
        );
        assert_eq!(v_unemployed.team_of_the_season.len(), 11);

        // 2) Virada com clube ativo: inclui avaliacao da diretoria, nota, comentarios e meta.
        st.world.relatorios_temporada.insert(
            coach_id,
            SeasonReport {
                season_year: 2026,
                club_id: campeao,
                grade_tenths: 86,
                goal_achieved: true,
                comments: vec![
                    BoardCommentCode::Campeao,
                    BoardCommentCode::MetaCumprida,
                    BoardCommentCode::SuperouExpectativa,
                    BoardCommentCode::TemporadaExcelente,
                ],
                next_season_goal: ClubGoal { posicao: 1 },
                renewal_willingness: true,
            },
        );

        let session = GameSession::from_sim_state(st);
        let json = serialize_view(Some(&session), ViewKey::SeasonEnd)?;
        let parsed: SeasonEndView = serde_json::from_str(&json)?;
        let board = parsed.board_evaluation.as_ref().ok_or("sem avaliacao")?;
        assert_eq!(board.grade_tenths, 86);
        assert_eq!(board.grade_whole, 8);
        assert_eq!(board.grade_decimal, 6);
        assert!(board.goal_achieved);
        assert_eq!(board.next_season_goal_position, 1);
        assert_eq!(
            board.comment_keys,
            vec![
                "campeao",
                "metaCumprida",
                "superouExpectativa",
                "temporadaExcelente",
            ]
        );
        Ok(())
    }

    #[test]
    fn dismissal_view_serializa_multa_e_impacto_na_reputacao()
    -> Result<(), Box<dyn std::error::Error>> {
        let s = sample_game()?;
        let mut st = s.sim_state().clone();
        let coach_id = add_user_coach(&mut st.world, 5_000)?;
        let clube = ClubId(0);

        // Sem evento de demissao: inativa.
        assert!(!dismissal_view(Some(&st)).active);

        // Com evento TecnicoDemitido para o tecnico do usuario.
        let data = Date::new(2026, 12, 10)?;
        st.world.eventos.push(GameEvent {
            date: data,
            seq: 12,
            minute: None,
            priority: EventPriority::Interrompe,
            kind: GameEventKind::TecnicoDemitido {
                clube,
                tecnico: coach_id,
                multa: Money(25_000_000),
            },
        });

        let session = GameSession::from_sim_state(st);
        let json = serialize_view(Some(&session), ViewKey::Dismissal)?;
        let parsed: DismissalView = serde_json::from_str(&json)?;
        assert!(parsed.active);
        assert_eq!(parsed.club_id, Some(0));
        assert_eq!(parsed.severance_cents, MoneyCents(25_000_000));
        assert_eq!(parsed.reputation_before, 50);
        assert_eq!(parsed.reputation_after, 50);
        assert_eq!(parsed.reputation_delta, 0);
        assert_eq!(parsed.reason_key, "baixaConfianca");
        assert_eq!(parsed.date.as_deref(), Some("2026-12-10"));
        Ok(())
    }

    #[test]
    fn season_end_view_extrai_acessos_e_rebaixamentos_em_liga_e_grupos()
    -> Result<(), Box<dyn std::error::Error>> {
        use uaifoot_core::Linha;
        use uaifoot_core::rules::{
            CompetitionDef, EntrySource, GroupConstraint, GroupsDef, LeagueDef, Pairing, PointsDef,
            StageDef, Turnos, ZoneDef, ZoneKind,
        };

        let s = sample_game()?;
        let mut st = s.sim_state().clone();
        let clubes: Vec<ClubId> = st
            .world
            .clubes
            .iter()
            .filter(|(_, c)| c.selecao.is_none())
            .map(|(id, _)| id)
            .take(4)
            .collect();
        let linha = |clube, posicao| Linha {
            posicao,
            clube,
            jogos: 6,
            vitorias: 3,
            empates: 1,
            derrotas: 2,
            gols_pro: 8,
            gols_contra: 5,
            pontos: 10,
            amarelos: 0,
            vermelhos: 0,
        };
        let make_league = || LeagueDef {
            entrada: EntrySource::Fixed(4),
            turnos: Turnos::Unico,
            datas: Vec::new(),
            pontos: PointsDef::default(),
            desempates: Vec::new(),
            zonas: vec![
                ZoneDef {
                    from_pos: 1,
                    to_pos: 1,
                    kind: ZoneKind::Promotion,
                    label: "G1".to_owned(),
                },
                ZoneDef {
                    from_pos: 4,
                    to_pos: 4,
                    kind: ZoneKind::Relegation,
                    label: "Z1".to_owned(),
                },
            ],
            premios: Vec::new(),
            folga_prevista: false,
            zera_pontos: true,
        };

        let comp_ids: Vec<_> = st
            .world
            .competicoes
            .iter()
            .map(|(id, _)| id)
            .take(2)
            .collect();
        assert!(
            comp_ids.len() >= 2,
            "pack mini precisa de ao menos 2 competicoes"
        );
        let comp_league = comp_ids[0];
        let comp_groups = comp_ids[1];

        st.world.competicoes.get_mut(comp_league)?.def.fases =
            vec![StageDef::League(make_league())];
        st.world.competicoes.get_mut(comp_groups)?.def = CompetitionDef {
            fases: vec![StageDef::Groups(GroupsDef {
                grupos: 1,
                liga: make_league(),
                restricao: GroupConstraint::default(),
                pareamento: Pairing::default(),
                classificacao_geral: false,
            })],
            ..st.world.competicoes.get(comp_groups)?.def.clone()
        };

        let tabela = vec![vec![
            linha(clubes[0], 1),
            linha(clubes[1], 2),
            linha(clubes[2], 3),
            linha(clubes[3], 4),
        ]];
        let mut competitions = BTreeMap::new();
        for cid in [comp_league, comp_groups] {
            let mut tabelas = BTreeMap::new();
            tabelas.insert(0, tabela.clone());
            competitions.insert(
                cid,
                CompetitionSummary {
                    campeao: Some(clubes[0]),
                    classificacao: clubes.clone(),
                    tabelas,
                    artilharia: Vec::new(),
                    clubes: BTreeMap::new(),
                },
            );
        }
        st.world.historico.recent_seasons.insert(
            2026,
            FullSeasonHistory {
                summary: SeasonSummary {
                    year: 2026,
                    competitions,
                },
                ligas: BTreeMap::new(),
                chaves: BTreeMap::new(),
            },
        );

        let v = season_end_view(Some(&st));
        assert_eq!(v.competitions.len(), 2);
        for c in &v.competitions {
            assert_eq!(
                c.promoted.iter().map(|x| x.id).collect::<Vec<_>>(),
                vec![clubes[0].0]
            );
            assert_eq!(
                c.relegated.iter().map(|x| x.id).collect::<Vec<_>>(),
                vec![clubes[3].0]
            );
        }
        Ok(())
    }

    #[test]
    fn dismissal_view_escopo_de_ultimato_contratos_posteriores_e_selecao()
    -> Result<(), Box<dyn std::error::Error>> {
        use uaifoot_core::{BoardPressureState, ContractId, NationId};

        let s = sample_game()?;
        let mut st = s.sim_state().clone();
        let coach_id = add_user_coach(&mut st.world, 4_000)?;
        let clube = ClubId(0);
        let start = Date::new(2026, 6, 1)?;
        let dismiss_date = Date::new(2026, 10, 10)?;
        st.world.data = Date::new(2026, 10, 11)?;

        let make_contract =
            |id: u32, employer: EmployerKind, start_date: Date, end_date: Date| Contract {
                id: ContractId(id),
                coach_id,
                employer,
                start_date,
                end_date,
                salary: Money(10_000),
                club_buyout: Money(50_000),
                coach_buyout: Money(20_000),
                goal_bonus: Money(0),
                transfer_budget: Money(0),
                autonomy: 50,
                exclusive_to_club: false,
                board_confidence: 10,
                fan_confidence: 20,
                pressure: BoardPressureState::Normal,
                severance_due: Money(50_000),
                exit_clause: false,
                buyout_charged: Money(0),
            };

        // Contrato encerrado na demissao.
        st.world.contratos.insert(
            ContractId(10),
            make_contract(10, EmployerKind::Clube(clube), start, dismiss_date),
        )?;
        // Ultimato antigo (passagem anterior, antes de `start`) nao deve disparar `ultimatoFalhou`.
        st.world.eventos.push(GameEvent {
            date: Date::new(2026, 3, 1)?,
            seq: 1,
            minute: None,
            priority: EventPriority::Interrompe,
            kind: GameEventKind::UltimatoDado { clube, jogos: 3 },
        });
        st.world.eventos.push(GameEvent {
            date: dismiss_date,
            seq: 2,
            minute: None,
            priority: EventPriority::Interrompe,
            kind: GameEventKind::TecnicoDemitido {
                clube,
                tecnico: coach_id,
                multa: Money(50_000),
            },
        });
        assert_eq!(dismissal_view(Some(&st)).reason_key, "baixaConfianca");

        // Ultimato dentro da janela do contrato demitido -> `ultimatoFalhou`.
        st.world.eventos.push(GameEvent {
            date: Date::new(2026, 9, 20)?,
            seq: 3,
            minute: None,
            priority: EventPriority::Interrompe,
            kind: GameEventKind::UltimatoDado { clube, jogos: 3 },
        });
        let v_ult = dismissal_view(Some(&st));
        assert!(v_ult.active);
        assert_eq!(v_ult.reason_key, "ultimatoFalhou");

        // Tela 30: os jogos do contrato demitido, com V/E/D pelo lado do clube.
        let mut st_jogos = st.clone();
        let jogos: Vec<_> = st_jogos
            .world
            .partidas
            .iter()
            .filter(|(_, f)| f.mandante == clube || f.visitante == clube)
            .map(|(id, _)| id)
            .take(3)
            .collect();
        assert_eq!(jogos.len(), 3, "o clube precisa de três jogos no sample");
        // vitória, empate e derrota, e um quarto jogo fora do contrato
        for (i, id) in jogos.iter().enumerate() {
            let f = st_jogos.world.partidas.get_mut(*id)?;
            f.data = Date::new(2026, 7, 1 + i as u8)?;
            let (pro, contra) = [(2, 0), (1, 1), (0, 3)][i];
            let (m, v) = if f.mandante == clube {
                (pro, contra)
            } else {
                (contra, pro)
            };
            f.resultado = Some(uaifoot_core::MatchResult {
                gols_mandante: m,
                gols_visitante: v,
                acrescimos: [0; 2],
                penaltis: None,
                vencedor_desempate: None,
            });
        }
        let v = dismissal_view(Some(&st_jogos));
        assert_eq!((v.games, v.wins, v.draws, v.losses), (3, 1, 1, 1));

        // Contrato posterior (mesmo ja encerrado) suprime a demissao antiga.
        let mut st_newer = st.clone();
        st_newer.world.data = Date::new(2026, 12, 20)?;
        st_newer.world.contratos.insert(
            ContractId(11),
            make_contract(
                11,
                EmployerKind::Clube(ClubId(1)),
                Date::new(2026, 10, 15)?,
                Date::new(2026, 12, 1)?,
            ),
        )?;
        assert!(!dismissal_view(Some(&st_newer)).active);

        // Contrato ativo de clube tambem suprime a demissao.
        let mut st_active = st.clone();
        st_active.world.contratos.insert(
            ContractId(12),
            make_contract(
                12,
                EmployerKind::Clube(ClubId(1)),
                Date::new(2026, 10, 11)?,
                Date::new(2027, 12, 31)?,
            ),
        )?;
        assert!(!dismissal_view(Some(&st_active)).active);

        // Demissao de selecao (`selecao.is_some()`) e ignorada.
        let mut st_nat = sample_game()?.sim_state().clone();
        let nat_coach = add_user_coach(&mut st_nat.world, 4_000)?;
        st_nat.world.clubes.get_mut(ClubId(0))?.selecao = Some(NationId(0));
        st_nat.world.eventos.push(GameEvent {
            date: Date::new(2026, 12, 5)?,
            seq: 1,
            minute: None,
            priority: EventPriority::Interrompe,
            kind: GameEventKind::TecnicoDemitido {
                clube: ClubId(0),
                tecnico: nat_coach,
                multa: Money(0),
            },
        });
        assert!(!dismissal_view(Some(&st_nat)).active);
        Ok(())
    }
}
