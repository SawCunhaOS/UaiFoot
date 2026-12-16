//! Estado persistente do save: o `World` autossuficiente e o [`SimState`].
//!
//! Nada aqui depende do pack depois da criacao.
//!
//! # Dono de cada campo mutavel (AD-2)
//!
//! So [`apply`](crate::apply()) escreve. Cada campo mutavel tem um unico
//! [`Dono`]; os campos ausentes da tabela sao imutaveis depois da criacao. A
//! versao inspecionavel e [`Campo::dono`].
//!
//! | Campo                      | Dono                                              |
//! |----------------------------|---------------------------------------------------|
//! | `data`                     | fechamento do dia                                 |
//! | `ids`                      | alocacao em `apply`                               |
//! | `comandos_do_usuario`      | etapa `ComandosDoUsuario` (o `send` so enfileira) |
//! | `opcoes`                   | etapa `ComandosDoUsuario`                         |
//! | `dias_desde_autosave`      | fechamento do dia (o autosave do engine zera)     |
//! | `jogadores` (criacao)      | etapa `Club`                                      |
//! | `jogadores[].estado.moral` | etapa `Club` (so delta)                           |
//! | `estadios` (criacao)       | etapa `Club`                                      |
//! | `estadios[].capacidade`    | etapa `Club` (so delta)                           |
//! | `partidas` (criacao)       | etapa `ComandosDoUsuario` (abertura das fases)    |
//! | `partidas[].resultado`     | etapa `MatchDay`                                  |
//! | `ligas` (abertura)         | etapa `ComandosDoUsuario`                         |
//! | `ligas[].registro`         | etapa `PostMatch`                                 |
//! | `chaves` (rodadas)         | etapa `ComandosDoUsuario`                         |
//! | `chaves[]` (vencedores)    | etapa `PostMatch`                                 |
//! | `pos_jogo`                 | etapa `MatchDay` (o `PostMatch` so a esvazia)     |
//! | `clubes[].escalacao`       | etapa `ComandosDoUsuario`                         |
//! | `clubes[].numeracao`       | etapa `ComandosDoUsuario`                         |
//! | `jogadores[].estado.condicao` | etapa `PostMatch` (delta saturado em `PostMatch`/`Club`) |
//! | `jogadores[].estado.forma` | etapa `Club`                                      |
//! | `jogadores[].estado.atuou_no_dia` | etapa `PostMatch`                          |
//! | `jogadores[].estado` disciplina (`amarelos`, `suspensao*`) | etapa `PostMatch` (desconto em `Club` quando `desde <= D`) |
//! | `jogadores[].estado` lesao (`lesao`, `lesao_desde`) | etapa `PostMatch` (desconto em `Club` quando `desde <= D`) |
//! | `partidas[].notas`         | etapa `PostMatch`                                 |
//! | `jogadores[].notas_temporada` e `craque_bicho_dobrado` | etapa `PostMatch`     |
//! | `inbox` (criacao e resposta do usuario) | etapa `ComandosDoUsuario`           |
//! | `convocacoes`              | etapa `ComandosDoUsuario`                         |
//! | `dia_aberto`               | etapa `MatchDay` (aberto e avancado pelo engine)  |
//! | `inbox` (expiracao pela politica padrao) | etapa `DayReport`                |
//! | `contratos`                | etapa `Career`                                    |
//! | `selecoes[].vaga` e `.resfriamento` | etapa `Career`                           |
//! | `clubes[].tecnico`         | etapa `Career`                                    |
//! | `inbox` (propostas)        | etapa `Career`                                    |
//! | `season`                   | etapa `Virada`                                    |
//! | `competicoes[].def` (participantes e vigencia) | etapa `Virada`                |
//! | `calendario.conmebol`      | etapa `Virada`                                    |
//! | `calendario.ranking_cbf` e `calendario.cbf.pontos` | etapa `Virada`           |
//! | `vagas_continentais` e `reputacao` | etapa `Virada`                            |
//! | `relatorios_temporada`     | etapa `Virada`                                    |
//! | `contratos[].board_confidence` (so `Set`) | etapa `Virada` (alem dos deltas da `Career`) |
//! | `historico` e a poda de `partidas`, `ligas` e `chaves` | etapa `Virada`        |
//! | `patrimonio`               | etapa `Career` (a multa da demissao sai com a rescisao) |
//! | `recordes`                 | etapa `PostMatch`                                 |
//! | `premiacoes` (anuais e Craques) | etapa `Virada`                               |
//! | `premiacoes` (tecnico do mes) | etapa `MonthStart`                             |
//! | `historico_carreira`       | etapa `Virada`                                    |
//! | `tecnicos[].ficha.atributos` e `.tatica` (evolucao) | etapa `Virada`          |
//! | `gestao.sequencia`         | etapa `PostMatch`                                 |
//! | `gestao.treinos`           | etapa `ComandosDoUsuario`                         |
//! | `gestao.treino_pontos`     | etapa `PostMatch` (o treino do dia)               |
//! | `mercado` (contratos, propostas, IA) | etapa `Market`                          |
//! | `mercado` (pedidos do usuario)       | etapa `ComandosDoUsuario`               |
//! | `gestao.config_estadio`    | etapa `ComandosDoUsuario`                         |
//! | `gestao.estadios`          | etapa `Club`                                      |
//! | `gestao.pedidos`           | etapa `ComandosDoUsuario`                         |
//! | `gestao.patrocinios`       | etapa `Club`                                      |

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use uaifoot_rules::{
    Calendario, CompetitionDef, EliminationDef, LawsDef, LeagueDef, PlayerRulesDef, RuleSet,
    StageDef,
};

use crate::entities::{Club, Coach, Contract, Nation, Player, Referee, Stadium};
use crate::gestao::Gestao;
use crate::{
    Arena, CallupAssignment, Chave, ClubId, CoachId, CompetitionId, ContractId, Controle,
    CoreError, Date, Delegacoes, DiaAberto, FaseId, FixedSaveOptions, Fixture, GameEvent,
    InboxItem, InboxItemId, InboxKind, InboxStatus, Liga, MatchId, ModoJogo, NameTable, NationId,
    Patrimonio, PlayerId, Premiacoes, RefereeId, SaveOptions, SeasonArchive, SeasonReport, Slug,
    StadiumId, Stage, Sumula, TemporadaCarreira, UserCommand, VagasContinentais,
};

/// Uma competicao embutida no mundo. `def` referencia regras e clubes pelo
/// `id` textual ([`Club::origem`]).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Competition {
    pub origem: Option<Slug>,
    pub def: CompetitionDef,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub data: Date,
    pub nomes: NameTable,
    /// Por `id` textual de [`RuleSet`].
    pub regras: BTreeMap<String, RuleSet>,
    /// Familiaridade, pesos por posicao, faixas de potencial e catalogo de
    /// caracteristicas, validos para o mundo inteiro.
    pub regras_jogadores: PlayerRulesDef,
    /// Todas as definicoes, de todas as faixas de temporada.
    pub competicoes: Arena<CompetitionId, Competition>,
    pub calendario: Calendario,
    pub selecoes: Arena<NationId, Nation>,
    pub estadios: Arena<StadiumId, Stadium>,
    pub clubes: Arena<ClubId, Club>,
    pub jogadores: Arena<PlayerId, Player>,
    pub tecnicos: Arena<CoachId, Coach>,
    pub arbitros: Arena<RefereeId, Referee>,
    /// Partidas marcadas, jogadas ou nao.
    pub partidas: Arena<MatchId, Fixture>,
    /// Classificacao e artilharia da temporada corrente de cada fase de liga.
    pub ligas: BTreeMap<FaseId, Liga>,
    /// Chave da temporada corrente de cada fase eliminatoria.
    pub chaves: BTreeMap<FaseId, Chave>,
    pub ids: IdCounters,
    /// Decisoes pendentes e resolvidas do usuario.
    pub inbox: Arena<InboxItemId, InboxItem>,
    /// Sumulas do dia a espera do `PostMatch`; vazia entre dois dias.
    pub pos_jogo: Vec<Sumula>,
    /// Fila na ordem de envio, esvaziada na etapa `ComandosDoUsuario`.
    pub comandos_do_usuario: Vec<UserCommand>,
    /// Opcoes ajustaveis do save. Ficam no mundo para que so
    /// [`apply`](crate::apply()) as escreva.
    pub opcoes: SaveOptions,
    /// Dias fechados desde o ultimo autosave.
    pub dias_desde_autosave: u32,
    /// A temporada em curso; a [`Stage::Virada`] a encerra.
    pub season: u16,
    /// Os classificados continentais apurados na ultima virada.
    pub vagas_continentais: VagasContinentais,
    /// Reputacao acumulada de cada clube que ja teve vaga continental.
    // ponytail: nada a le ainda; vira atributo do clube quando alguem precisar
    pub reputacao: BTreeMap<ClubId, u32>,
    /// As temporadas encerradas: completas as ultimas, resumidas as demais.
    pub historico: SeasonArchive,
    /// Eventos `Interrompe` e `Feed` da temporada em curso, em ordem de
    /// `(date, seq)`.
    pub eventos: Vec<GameEvent>,
    /// Os da temporada anterior; mais antigos saem na `ViradaDeTemporada`.
    pub eventos_anterior: Vec<GameEvent>,
    /// Contratos dos tecnicos; so `apply` os cria.
    pub contratos: Arena<ContractId, Contract>,
    /// Modo do save, copiado de `FixedSaveOptions` na criacao.
    pub modo: ModoJogo,
    /// A data do dia 0.
    pub data_inicial: Date,
    /// O ultimo relatorio de fim de temporada de cada tecnico empregado.
    pub relatorios_temporada: BTreeMap<CoachId, SeasonReport>,
    /// Clube delegado ao auxiliar e partida escolhida; so `apply` grava.
    pub delegacoes: Delegacoes,
    /// Convocacoes das selecoes; so `apply` grava. As vencidas saem na
    /// proxima convocacao.
    pub convocacoes: Vec<CallupAssignment>,
    /// As partidas do dia em andamento ao vivo; so existe entre o `PreMatch` e o
    /// fim de todas, e nunca vai para um save.
    pub dia_aberto: Option<Box<DiaAberto>>,
    /// Patrimonio pessoal do tecnico do usuario (FR-57); so `apply` grava.
    #[serde(default)]
    pub patrimonio: Patrimonio,
    /// Recordes historicos de clubes e competicoes (FR-46); a compactacao
    /// da virada nao os poda.
    #[serde(default)]
    pub recordes: crate::RecordsBook,
    /// Os clubes gerados para as continentais (Story 13.1): fora das ligas, do
    /// mercado de tecnicos e das ofertas. Imutavel depois da criacao.
    #[serde(default)]
    pub clubes_estrangeiros: BTreeSet<ClubId>,
    /// Historico permanente de premios e os Craques (Story 14.3); so `apply`
    /// grava.
    #[serde(default)]
    pub premiacoes: Premiacoes,
    /// Historico de carreira do tecnico do usuario, uma linha por temporada
    /// (Story 14.4); nunca podado.
    #[serde(default)]
    pub historico_carreira: Vec<TemporadaCarreira>,
    /// Épico 10: treino, base, finanças e orçamento dos clubes.
    #[serde(default)]
    pub gestao: Gestao,
    /// Épico 11: contratos de atletas, propostas e o mercado.
    #[serde(default)]
    pub mercado: crate::mercado::Mercado,
    /// Story 18.1: paises ativos e grupos desligados no Novo jogo. Imutavel
    /// depois da criacao.
    #[serde(default)]
    pub recorte: crate::Recorte,
}

impl World {
    /// Itens urgentes pendentes, dentro do prazo, que ainda barram o avanco: os que nenhuma
    /// resposta da fila do usuario ja cobre. Em ordem de ID.
    pub fn inbox_bloqueante(&self) -> Vec<InboxItemId> {
        self.inbox
            .iter()
            .filter(|(id, item)| {
                item.urgente
                    && item.prazo > self.data
                    && item.estado == InboxStatus::Pendente
                    && !self.comandos_do_usuario.iter().any(|c| match c {
                        UserCommand::Responder { id: r, .. } => r == id,
                        UserCommand::Convocar(_) => item.tipo == InboxKind::Convocacao,
                        _ => false,
                    })
            })
            .map(|(id, _)| id)
            .collect()
    }

    /// O tecnico do usuario, se ja foi criado.
    pub fn tecnico_do_usuario(&self) -> Option<CoachId> {
        self.tecnicos
            .iter()
            .find(|(_, c)| c.controle == Controle::Usuario)
            .map(|(id, _)| id)
    }

    /// As regras de carreira do pack: as do [`RuleSet`] de menor `id`.
    // ponytail: o mundo nao guarda qual conjunto o tecnico usou; vira campo se
    // um pack tiver dois conjuntos com carreira diferente
    pub fn regras_carreira(&self) -> Result<&uaifoot_rules::RegrasCarreira, CoreError> {
        self.regras
            .values()
            .next()
            .map(|r| &r.carreira)
            .ok_or_else(|| CoreError::UnknownRuleSet(String::new()))
    }

    /// Os multiplicadores do preset de dificuldade: os do [`RuleSet`] de menor
    /// `id` (o `new_game` grava o mesmo em todos).
    pub fn dificuldade(&self) -> uaifoot_rules::Dificuldade {
        self.regras
            .values()
            .next()
            .map(|r| r.dificuldade)
            .unwrap_or_default()
    }

    /// [`queda_condicao`](crate::queda_condicao) com a fadiga do preset.
    pub fn queda_condicao(&self, minutos: u8, resistencia: u8) -> u8 {
        let queda = i64::from(crate::queda_condicao(minutos, resistencia));
        uaifoot_rules::escala_bps(queda, self.dificuldade().fadiga_bps).clamp(0, 255) as u8
    }

    /// Dias fora com o multiplicador do preset; lesao incapacitante fica com
    /// ao menos um dia.
    pub fn dias_de_lesao(&self, dias: u16) -> u16 {
        if dias == 0 {
            return 0;
        }
        uaifoot_rules::escala_bps(i64::from(dias), self.dificuldade().lesao_bps)
            .clamp(1, i64::from(u16::MAX)) as u16
    }

    /// `a` e `b` sao rivais declarados no pack, em qualquer sentido (FR-44).
    pub fn rivais(&self, a: ClubId, b: ClubId) -> bool {
        let declara = |x: ClubId, y| self.clubes.get(x).is_ok_and(|c| c.rivais.contains(&y));
        declara(a, b) || declara(b, a)
    }

    /// Jogo com peso de classico: marcado assim ou entre rivais.
    pub fn classico(&self, f: &Fixture) -> bool {
        f.tipo == crate::TipoPartida::Classico || self.rivais(f.mandante, f.visitante)
    }

    /// As regras de classico do conjunto da partida; o padrao se ele faltar.
    pub fn regras_classico(&self, f: &Fixture) -> uaifoot_rules::ClassicoRules {
        self.conjunto(&f.regras)
            .map(|r| r.clubes.classico.clone())
            .unwrap_or_default()
    }

    /// Publico no estadio do mandante (story 12.1); `seed` e a do save (o
    /// clima do jogo sai dela).
    pub fn publico(&self, seed: u64, f: &Fixture) -> u32 {
        crate::gestao::estadio::publico(self, seed, f).total()
    }

    /// Leis do Jogo da competicao: as do [`RuleSet`] que a sua definicao
    /// aponta. [`CoreError::NotFound`] se a competicao ou o conjunto faltar.
    pub fn leis(&self, comp: CompetitionId) -> Result<&LawsDef, CoreError> {
        let def = &self.competicoes.get(comp)?.def;
        self.leis_do_conjunto(&def.regras)
            .map_err(|_| CoreError::NotFound {
                kind: "RuleSet",
                // o conjunto so tem `id` textual: vai o da competicao que o aponta
                id: comp.0,
            })
    }

    /// A definicao de pontos corridos da `fase`: de liga ou de grupos.
    pub fn liga_def(&self, fase: FaseId) -> Result<&LeagueDef, CoreError> {
        self.fase_def(fase)?.liga().ok_or(CoreError::NotFound {
            kind: "Liga",
            id: u32::from(fase.fase),
        })
    }

    /// A definicao da `fase`, de qualquer tipo.
    pub fn fase_def(&self, fase: FaseId) -> Result<&StageDef, CoreError> {
        let def = &self.competicoes.get(fase.competicao)?.def;
        def.fases
            .get(usize::from(fase.fase))
            .ok_or(CoreError::NotFound {
                kind: "Fase",
                id: u32::from(fase.fase),
            })
    }

    /// A definicao e o numero de rodadas da `fase` eliminatoria.
    pub fn chave_def(&self, fase: FaseId) -> Result<(&EliminationDef, usize), CoreError> {
        self.fase_def(fase)?
            .eliminatoria()
            .ok_or(CoreError::InvalidBracket {
                motivo: "a fase nao e eliminatoria",
            })
    }

    /// Leis do [`RuleSet`] `id`, para partidas avulsas.
    pub fn leis_do_conjunto(&self, id: &str) -> Result<&LawsDef, CoreError> {
        Ok(&self.conjunto(id)?.leis)
    }

    /// O [`RuleSet`] `id`.
    pub fn conjunto(&self, id: &str) -> Result<&RuleSet, CoreError> {
        self.regras
            .get(id)
            .ok_or_else(|| CoreError::UnknownRuleSet(id.to_owned()))
    }
}

/// Quem emite as escritas de um campo.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Dono {
    /// A propria alocacao de IDs dentro de `apply`.
    Alocacao,
    /// O ciclo, depois da ultima etapa do dia.
    Fechamento,
    Etapa(Stage),
}

/// Os campos mutaveis do [`World`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Campo {
    Data,
    Ids,
    ComandosDoUsuario,
    Opcoes,
    DiasDesdeAutosave,
    Jogadores,
    JogadorMoral,
    Estadios,
    EstadioCapacidade,
    PartidaResultado,
    PosJogo,
    JogadorCondicao,
    JogadorDisciplina,
    JogadorLesao,
    ClubeEscalacao,
    ClubeNumeracao,
    PartidaNotas,
    JogadorNotas,
    JogadorForma,
    JogadorAtuacaoDia,
    Partidas,
    Ligas,
    LigaRegistro,
    Chaves,
    ChaveVencedor,
    Temporada,
    CompeticaoVirada,
    Conmebol,
    VagasContinentais,
    Reputacao,
    RankingCbf,
    /// O historico, incluindo a poda de partidas, ligas e chaves antigas.
    Historico,
    /// Criacao de itens e resposta do usuario.
    Inbox,
    /// Resolucao dos itens vencidos pela politica padrao.
    InboxExpiracao,
    /// O historico de eventos, gravado ao fechar o dia.
    Eventos,
    /// Contratos dos tecnicos.
    Contratos,
    /// O tecnico do clube.
    ClubeTecnico,
    /// Criacao, processamento e expiracao das propostas.
    InboxProposta,
    /// O ultimo relatorio de fim de temporada de cada tecnico.
    RelatorioTemporada,
    /// Vaga e resfriamento do cargo de cada selecao.
    SelecaoCargo,
    /// Convocacoes das selecoes.
    Convocacoes,
    /// As partidas do dia em andamento ao vivo.
    DiaAberto,
    /// Saldo e extrato do tecnico do usuario.
    Patrimonio,
    /// Recordes historicos de clubes e competicoes.
    Recordes,
    /// Premios anuais e Craques (Story 14.3).
    Premiacoes,
    /// O premio de tecnico do mes no historico de premios.
    PremioDoMes,
    /// O historico de carreira do tecnico do usuario.
    HistoricoCarreira,
    /// Story 10.3: jogos seguidos de cada atleta.
    GestaoSequencia,
    /// Story 10.4: planos de treino dos clubes.
    GestaoTreinos,
    /// Story 10.4: pontos de treino da temporada.
    GestaoTreinoPontos,
    /// Story 10.7: caixa e contas dos clubes.
    GestaoFinancas,
    /// FR-52: pedidos de empréstimo do dia.
    GestaoPedidosEmprestimo,
    /// Épico 11: contratos, propostas, satisfação e o resto do mercado.
    Mercado,
    /// Épico 11: os pedidos do usuário ao mercado (observados, listados,
    /// propostas novas).
    MercadoPedidos,
    /// Story 8-4: os atletas observados pelo usuário.
    GestaoObservados,
    /// Story 12.1: preços e escolhas do estádio.
    GestaoConfigEstadio,
    /// Épico 12: setores, obras e gramado.
    GestaoEstadios,
    /// Épico 12: pedidos do dia que mexem no caixa.
    GestaoPedidos,
    /// Story 12.4: contratos e propostas de patrocínio.
    GestaoPatrocinios,
    /// FR-60: os torneios amistosos (criados pelo pedido do usuario; final e
    /// campeao na etapa `Club`).
    GestaoTorneios,
}

impl Campo {
    pub const ALL: [Self; 60] = [
        Self::Data,
        Self::Ids,
        Self::ComandosDoUsuario,
        Self::Opcoes,
        Self::DiasDesdeAutosave,
        Self::Jogadores,
        Self::JogadorMoral,
        Self::Estadios,
        Self::EstadioCapacidade,
        Self::PartidaResultado,
        Self::PosJogo,
        Self::JogadorCondicao,
        Self::JogadorDisciplina,
        Self::JogadorLesao,
        Self::ClubeEscalacao,
        Self::ClubeNumeracao,
        Self::PartidaNotas,
        Self::JogadorNotas,
        Self::JogadorForma,
        Self::JogadorAtuacaoDia,
        Self::Partidas,
        Self::Ligas,
        Self::LigaRegistro,
        Self::Chaves,
        Self::ChaveVencedor,
        Self::Temporada,
        Self::CompeticaoVirada,
        Self::Conmebol,
        Self::VagasContinentais,
        Self::Reputacao,
        Self::RankingCbf,
        Self::Historico,
        Self::Inbox,
        Self::InboxExpiracao,
        Self::Eventos,
        Self::Contratos,
        Self::ClubeTecnico,
        Self::InboxProposta,
        Self::RelatorioTemporada,
        Self::SelecaoCargo,
        Self::Convocacoes,
        Self::DiaAberto,
        Self::Patrimonio,
        Self::Recordes,
        Self::Premiacoes,
        Self::PremioDoMes,
        Self::HistoricoCarreira,
        Self::GestaoSequencia,
        Self::GestaoTreinos,
        Self::GestaoTreinoPontos,
        Self::GestaoFinancas,
        Self::GestaoPedidosEmprestimo,
        Self::Mercado,
        Self::MercadoPedidos,
        Self::GestaoObservados,
        Self::GestaoConfigEstadio,
        Self::GestaoEstadios,
        Self::GestaoPedidos,
        Self::GestaoPatrocinios,
        Self::GestaoTorneios,
    ];

    /// O unico dono do campo; o `match` exaustivo impede campo sem dono.
    pub const fn dono(self) -> Dono {
        match self {
            Self::Data | Self::DiasDesdeAutosave | Self::Eventos => Dono::Fechamento,
            Self::Ids => Dono::Alocacao,
            Self::PartidaResultado | Self::PosJogo | Self::DiaAberto => {
                Dono::Etapa(Stage::MatchDay)
            }
            Self::JogadorCondicao
            | Self::JogadorDisciplina
            | Self::JogadorLesao
            | Self::PartidaNotas
            | Self::JogadorNotas
            | Self::JogadorAtuacaoDia
            | Self::LigaRegistro
            | Self::ChaveVencedor
            | Self::Recordes
            | Self::GestaoSequencia
            | Self::GestaoTreinoPontos => Dono::Etapa(Stage::PostMatch),
            Self::ComandosDoUsuario
            | Self::Opcoes
            | Self::ClubeEscalacao
            | Self::ClubeNumeracao
            | Self::Inbox
            | Self::Partidas
            | Self::Ligas
            | Self::Chaves
            | Self::Convocacoes
            | Self::GestaoTreinos
            | Self::GestaoPedidosEmprestimo
            | Self::MercadoPedidos
            | Self::GestaoObservados
            | Self::GestaoConfigEstadio
            | Self::GestaoPedidos => Dono::Etapa(Stage::ComandosDoUsuario),
            Self::Mercado => Dono::Etapa(Stage::Market),
            Self::Jogadores
            | Self::JogadorMoral
            | Self::JogadorForma
            | Self::Estadios
            | Self::EstadioCapacidade
            | Self::GestaoFinancas
            | Self::GestaoEstadios
            | Self::GestaoPatrocinios
            | Self::GestaoTorneios => Dono::Etapa(Stage::Club),
            Self::InboxExpiracao => Dono::Etapa(Stage::DayReport),
            Self::Contratos
            | Self::ClubeTecnico
            | Self::InboxProposta
            | Self::SelecaoCargo
            | Self::Patrimonio => Dono::Etapa(Stage::Career),
            Self::Temporada
            | Self::CompeticaoVirada
            | Self::Conmebol
            | Self::VagasContinentais
            | Self::Reputacao
            | Self::RankingCbf
            | Self::RelatorioTemporada
            | Self::Historico
            | Self::Premiacoes
            | Self::HistoricoCarreira => Dono::Etapa(Stage::Virada),
            Self::PremioDoMes => Dono::Etapa(Stage::MonthStart),
        }
    }
}

/// Proximo ID livre de cada tipo. So cresce: IDs nunca sao reutilizados.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct IdCounters {
    pub player: u32,
    pub club: u32,
    pub coach: u32,
    pub competition: u32,
    pub match_: u32,
    pub nation: u32,
    pub referee: u32,
    pub stadium: u32,
    pub contract: u32,
    pub inbox_item: u32,
}

/// Tudo que influencia a simulacao (AD-9), e so isso: e o corpo do `.uaifoot`.
/// Indices derivados (o da [`NameTable`]) nao sao serializados; a leitura os
/// reconstroi em ordem de ID.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SimState {
    pub world: World,
    /// Fora do [`World`]: nenhum comando as alcanca.
    pub opcoes_fixas: FixedSaveOptions,
    /// Formatos de save (`FORMAT_VERSION`) por que esta carreira passou antes
    /// do atual, em ordem; vazio se foi criada no formato atual. Cada passo de
    /// migracao acrescenta a versao de origem (story 18.4). Fora do [`World`]
    /// como as opcoes fixas: so a migracao o muda.
    pub formatos_anteriores: Vec<u32>,
}
