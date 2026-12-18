//! Contrato de escrita unica (AD-2): sistemas leem `&World` e devolvem
//! [`Command`]; so [`apply`](crate::apply()) escreve.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use uaifoot_rules::TabelaContinental;

use crate::{
    Attributes, Atuacao, BoardPressureState, CallupAssignment, ClubId, Coach, CoachId,
    ComandoAoVivo, CompetitionId, ContractId, CoreError, Date, Delegacoes, DiaAberto, EmployerKind,
    EntityId, Escalacao, EventPriority, FaseId, Ficha, Fixture, FullSeasonHistory, GameEvent,
    GameEventKind, InboxItem, InboxItemId, InboxOptionId, LeagueRecord, MatchId, MatchResult,
    Money, NationId, Negociacao, OpcaoAjustavel, OrigemLancamento, Player, PlayerId,
    PlayerMatchRating, Premio, SeasonReport, Stadium, StadiumId, SystemTag, TaxaPendente,
    TemporadaCarreira, Termos, TmpRef, VacancyReason, VagasContinentais, World,
};

/// Etapas-barreira do dia, na ordem de execucao.
///
/// O `postcard` grava o indice da variante (carimbo do log de replay): so
/// acrescente no fim; qualquer outra mudanca exige incrementar o
/// `FORMAT_VERSION` do save.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum Stage {
    ComandosDoUsuario,
    MatchDay,
    PostMatch,
    Market,
    Club,
    Career,
    Aggregate,
    DayReport,
    MonthStart,
    Virada,
}

/// Entrada do usuario, enfileirada pelo engine e consumida na primeira etapa.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum UserCommand {
    /// Sem efeito alem do evento `ComandoRecebido`.
    Registrar { codigo: u32 },
    /// Muda uma opcao ajustavel do save.
    DefinirOpcao(OpcaoAjustavel),
    /// Grava a tatica do clube, usada a partir do proximo jogo.
    DefinirEscalacao { clube: ClubId, escalacao: Escalacao },
    /// Da a camisa `numero` a um jogador do clube, permutando com o dono dela.
    DefinirNumero {
        clube: ClubId,
        jogador: PlayerId,
        numero: u8,
    },
    /// Responde um item pendente da caixa de entrada com uma das suas opcoes.
    ///
    /// Em uma proposta, `Negociar` exige `negociacao` e as demais opcoes a
    /// recusam.
    Responder {
        id: InboxItemId,
        opcao: InboxOptionId,
        negociacao: Option<Negociacao>,
    },
    /// Modo livre, no dia 0: assume o clube com o contrato padrao do pack.
    EscolherClube { clube: ClubId },
    /// Pede renovacao ou aumento ao clube atual; a diretoria responde na caixa
    /// de entrada.
    PedirRenovacaoOuAumento { salario: Money },
    /// Pede demissao. Sem `confirmado` o pedido e recusado com o valor da
    /// multa (`ConfirmacaoNecessaria`).
    PedirDemissao { confirmado: bool },
    /// Escolhe a partida que joga ao vivo num choque de agenda (hoje ou
    /// amanha); a outra fica com o auxiliar. Variante nova vai no fim.
    EscolherPartida(MatchId),
    /// Convoca a lista para a proxima data FIFA; tamanho, duplicidade,
    /// nacionalidade, goleiros e lesao sao conferidos ao entrar na fila.
    Convocar(Vec<PlayerId>),
    /// Intervencao na partida aberta, aplicada no minuto atual; nunca entra na
    /// fila.
    AoVivo(ComandoAoVivo),
    /// Story 14.2: inscreve o tecnico no curso da proxima licenca, pago do
    /// patrimonio. Variante nova vai no fim.
    InscreverCurso,
    /// FR-53: candidata o tecnico ao cargo vago; a resposta chega na Caixa de
    /// entrada.
    Candidatar(EmployerKind),
    /// Épico 10: pedido à gestão do clube (treino, base, finanças).
    Clube(crate::gestao::PedidoClube),
    /// Épico 11: pedido ao mercado de jogadores.
    Mercado(crate::mercado::PedidoMercado),
    /// K3: distribui os pontos livres do tecnico do usuario (o Aplicar da tela
    /// de Carreira).
    Carreira(crate::career::painel::PedidoCarreira),
    /// Item 6 de 16/12/2026: pede a diretoria que tire a exclusividade do
    /// contrato de clube; a resposta chega no dia seguinte, na caixa de
    /// entrada.
    PedirFimExclusividade,
    /// Itens 9 e 10 da 4.3: inscreve o tecnico no curso, pago do patrimonio;
    /// `Curso(Licenca)` vale o mesmo que `InscreverCurso`. Recusa com
    /// `CoreError::CursoRecusado`.
    Curso(crate::career::cursos::CursoTecnico),
    /// Item 12 da 4.3: contrata (ou troca) o auxiliar, pago do patrimonio.
    /// Variante nova vai no fim.
    EscolherAuxiliar(crate::career::cursos::PerfilAuxiliar),
}

/// Entidade existente ou criada antes no mesmo lote pelo mesmo [`SystemTag`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Ref<Id> {
    Id(Id),
    Tmp(TmpRef),
}

impl<Id: EntityId> Ref<Id> {
    fn raw(self) -> u32 {
        match self {
            Self::Id(id) => id.raw(),
            Self::Tmp(tmp) => tmp.0,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NewEntity {
    Player(Player),
    Stadium(Stadium),
    /// Partida marcada; nasce com o `MatchId` no mesmo comando.
    Fixture(Fixture),
    /// Item da caixa de entrada; `id`, `criado_em` e `estado` nascem em `apply`.
    Inbox(InboxItem),
    /// Tecnico da IA gerado; o `CoachId` nasce em `apply`.
    Coach(Coach),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Command {
    /// Cria uma entidade; o ID real so e alocado na aplicacao.
    Create { tmp: TmpRef, entity: NewEntity },
    /// Soma a moral, saturada em `0..=100`.
    DeltaMoral { jogador: Ref<PlayerId>, delta: i64 },
    /// Soma a condicao fisica, saturada em `0..=100`.
    DeltaCondicao { jogador: Ref<PlayerId>, delta: i64 },
    /// Perf item M: os ajustes do dia de um lote de atletas (o elenco de um
    /// clube no treino, os da partida na recuperacao pos-jogo, uma faixa de
    /// IDs na recuperacao diaria) num comando so, em vez de um por atleta e
    /// por campo. As entradas valem na ordem; um atleta pode repetir.
    AjustarJogadores(Vec<(PlayerId, AjusteJogador)>),
    /// Soma a capacidade, presa em `0..=u32::MAX`.
    DeltaCapacidade { estadio: Ref<StadiumId>, delta: i64 },
    /// Grava uma opcao ajustavel; opcao fixa ou valor invalido e erro.
    DefinirOpcao(OpcaoAjustavel),
    /// Poe um comando do usuario no fim da fila; um `DefinirOpcao` invalido e
    /// recusado aqui, sem entrar nela.
    Enqueue(UserCommand),
    /// Retira os `quantidade` comandos mais antigos da fila.
    Dequeue { quantidade: usize },
    Emit {
        priority: EventPriority,
        kind: GameEventKind,
    },
    /// Fecha o dia no historico de eventos: guarda os de prioridade `Interrompe`
    /// ou `Feed` e, na `ViradaDeTemporada`, passa a temporada corrente a anterior
    /// (descartando a mais antiga).
    GravarEventos(Vec<GameEvent>),
    /// Cria o tecnico do usuario a partir da ficha, com a reputacao do
    /// `RuleSet` `regras`; ficha invalida e erro e nada muda.
    CriarTecnico { regras: String, ficha: Box<Ficha> },
    /// Fecha o dia: avanca a data e o contador do autosave em 1.
    AdvanceDate,
    /// O estado vai ser gravado como autosave.
    ZerarDiasDesdeAutosave,
    /// Grava o placar de uma partida ainda sem resultado e deixa a sumula para
    /// o `PostMatch`.
    RegistrarResultado {
        partida: MatchId,
        resultado: MatchResult,
        atuacoes: Vec<Atuacao>,
    },
    /// Soma jogos de suspensao, que valem a partir de `desde`.
    Suspender {
        jogador: Ref<PlayerId>,
        jogos: u8,
        desde: Date,
    },
    /// Grava os amarelos acumulados.
    DefinirAmarelos {
        jogador: Ref<PlayerId>,
        amarelos: u8,
    },
    /// Lesao de `dias` dias a partir de `desde`; nunca encurta uma maior.
    Lesionar {
        jogador: Ref<PlayerId>,
        dias: u16,
        desde: Date,
    },
    /// Desconta `dias` de lesao ativa; ao zerar limpa `lesao_desde`.
    DecrementarLesao { jogador: Ref<PlayerId>, dias: u16 },
    /// Desconta `jogos` de suspensao ativa; ao zerar limpa `suspensao_desde`.
    DecrementarSuspensao { jogador: Ref<PlayerId>, jogos: u8 },
    /// Atualiza a forma recente do atleta (`0..=100`).
    AtualizarForma { jogador: Ref<PlayerId>, forma: u8 },
    /// Registra que o atleta atuou em partida na `data` informada.
    RegistrarAtuacaoDia { jogador: Ref<PlayerId>, data: Date },
    /// Descarta as sumulas ja processadas.
    EncerrarPosJogo,
    /// Grava a tatica do clube; inelegivel ou escalacao invalida e erro.
    DefinirEscalacao { clube: ClubId, escalacao: Escalacao },
    /// Grava um numero de camisa; se ja tem dono, os dois permutam.
    DefinirNumero {
        clube: ClubId,
        jogador: PlayerId,
        numero: u8,
    },
    /// Grava as notas e extratos pos-jogo de uma partida encerrada.
    RegistrarNotasPartida {
        partida: MatchId,
        notas: Vec<PlayerMatchRating>,
    },
    /// Acumula a nota da partida na media sazonal e marca o flag de craque.
    RegistrarNotaJogador {
        jogador: Ref<PlayerId>,
        half_stars: Option<u8>,
        craque: bool,
    },
    /// Abre (ou reabre, numa nova temporada) a classificacao de uma fase de liga.
    AbrirFase {
        fase: FaseId,
        temporada: u16,
        clubes: Vec<ClubId>,
        /// Os grupos de uma fase de grupos; vazio numa liga.
        grupos: Vec<Vec<ClubId>>,
    },
    /// Soma a classificacao e a artilharia de um jogo encerrado da fase.
    RegistrarJogoLiga {
        fase: FaseId,
        partida: MatchId,
        jogo: LeagueRecord,
    },
    /// Grava a proxima rodada de uma fase eliminatoria (a primeira abre a chave
    /// da temporada). `confrontos` traz, em ordem de chave, as partidas (ida e,
    /// se houver, volta) ja criadas.
    AbrirRodada {
        fase: FaseId,
        temporada: u16,
        /// Os clubes da fase em ordem de campanha, o melhor primeiro.
        clubes: Vec<ClubId>,
        confrontos: Vec<Vec<Ref<MatchId>>>,
    },
    /// Grava o vencedor do confronto decidido por `partida`.
    AvancarVencedor {
        fase: FaseId,
        partida: MatchId,
        vencedor: ClubId,
    },
    // os comandos da virada: a ordem das variantes (a da chave de ordenacao) e
    // a das sub-etapas
    /// Os classificados continentais: passam a ser os barrados do calendario e
    /// ganham a reputacao da regra.
    SetContinentalSlots(VagasContinentais),
    /// O Ranking CBF recalculado, do melhor para o pior, cada clube com os
    /// pontos brutos da janela (a temporada mais recente primeiro).
    SetCbfRanking(Vec<(ClubId, Vec<u32>)>),
    /// Story 20.1: as tabelas finais das ligas que viram, por `id` logico, que
    /// passam a dar as vagas da confederacao.
    SetTabelasContinentais(BTreeMap<String, TabelaContinental>),
    /// Os participantes da competicao na temporada que comeca.
    SetSeasonParticipants {
        competicao: CompetitionId,
        participantes: Vec<ClubId>,
    },
    /// Poe a definicao em vigor na `temporada`, estendendo a vigencia se o
    /// formato se repete.
    ActivateCompetitionDef {
        competicao: CompetitionId,
        temporada: u16,
    },
    /// Passa o mundo a temporada seguinte.
    AdvanceSeason { temporada: u16 },
    /// Guarda a temporada encerrada (a de `summary.year`) no historico.
    ArquivarTemporada(Box<FullSeasonHistory>),
    /// Frente C1: a competicao acabou hoje; o resumo fica no historico ate a
    /// virada arquivar a temporada.
    EncerrarCompeticao {
        temporada: u16,
        competicao: CompetitionId,
        resumo: Box<crate::CompetitionSummary>,
    },
    /// Frente C1: o lider do `grupo` da fase ja nao pode ser alcancado.
    MarcarLiderGarantido {
        temporada: u16,
        fase: crate::FaseId,
        grupo: u16,
    },
    /// Reduz uma temporada arquivada ao resumo e poda as partidas, ligas e
    /// chaves ate ela.
    CompactarTemporada { temporada: u16 },
    /// O usuario respondeu o item; opcao fora das do item ou item ja resolvido
    /// e erro.
    ResponderInbox {
        id: InboxItemId,
        opcao: InboxOptionId,
        negociacao: Option<Negociacao>,
    },
    /// O prazo venceu: o item passa a expirado com a opcao da politica padrao.
    ExpirarInbox {
        id: InboxItemId,
        opcao: InboxOptionId,
    },
    /// Modo livre no dia 0: o usuario assume o clube de imediato, com o
    /// contrato padrao do pack.
    EscolherClube { clube: ClubId },
    /// Firma o contrato da proposta aceita (posse em D+1) e expira as demais.
    AceitarProposta { item: InboxItemId },
    /// Marca a proposta como tratada pela `Career`.
    EncerrarProposta { item: InboxItemId },
    /// A posse chegou: o tecnico passa a ser o do clube do contrato.
    EfetivarContrato { contrato: ContractId },
    /// Soma a confianca da diretoria, saturada em `0..=100`.
    DeltaBoardConfidence { contrato: ContractId, delta: i64 },
    /// Soma a confianca da torcida, saturada em `0..=100`.
    DeltaFanConfidence { contrato: ContractId, delta: i64 },
    /// Grava o estado de pressao (alerta ou volta ao normal).
    SetBoardPressure {
        contrato: ContractId,
        estado: BoardPressureState,
    },
    /// Poe a diretoria em ultimato, com a meta das regras.
    TriggerBoardUltimatum { contrato: ContractId },
    /// Demite o tecnico: encerra o contrato hoje e registra a multa devida.
    SackCoach { contrato: ContractId },
    /// Soma ao fator de publico do clube, preso em `-10_000..=0`.
    DeltaPublico { clube: ClubId, delta: i64 },
    /// Redefine a confianca da diretoria para o novo ciclo; so a `Virada`
    /// emite (a nota anual a calcula).
    DefinirConfiancaDiretoria { contrato: ContractId, valor: u8 },
    /// Guarda o relatorio da temporada que acabou, o ultimo de cada tecnico.
    RegistrarRelatorioTemporada {
        coach: CoachId,
        relatorio: SeasonReport,
    },
    /// Pedido de demissao confirmado: encerra o contrato hoje e registra a
    /// multa do tecnico (zero com clausula de saida).
    RescindirContrato { contrato: ContractId },
    /// A IA firma o contrato de clube do tecnico, com posse hoje, e o poe no
    /// comando do clube. Tecnico empregado ou clube com contrato e erro.
    ContratarTecnicoIa {
        tecnico: Ref<CoachId>,
        clube: ClubId,
        termos: Termos,
    },
    /// Ranking mensal: guarda pontuacao e posicao do tecnico (a anterior vira
    /// `posicao_anterior`) e as vitorias ponderadas da temporada, se houver.
    RegistrarRankingTecnico {
        coach: CoachId,
        temporada: u16,
        vitorias_ponderadas: Option<i64>,
        pontos: i64,
        posicao: u32,
    },
    /// Soma a reputacao do tecnico, presa em `0..=10_000`.
    DeltaReputacaoTecnico { coach: CoachId, delta: i32 },
    /// Soma ao salario de mercado do tecnico, saturado em `0..=i64::MAX`.
    DeltaSalarioMercado { coach: CoachId, delta: i64 },
    /// O cargo da selecao vagou; ja vago ou nacao sem selecao e erro.
    AbrirVagaSelecao {
        nacao: NationId,
        motivo: VacancyReason,
    },
    /// A IA firma o contrato de selecao do tecnico, com posse hoje, poe-no no
    /// comando e fecha a vaga. Tecnico empregado em selecao ou cargo ocupado e
    /// erro.
    ContratarTecnicoSelecao {
        tecnico: Ref<CoachId>,
        nacao: NationId,
        termos: Termos,
    },
    /// O usuario recusou o convite: a selecao fica em resfriamento ate `ate`.
    RegistrarResfriamento {
        nacao: NationId,
        ate: Date,
        penalty_bps: u16,
    },
    /// Grava as delegacoes ao auxiliar e as partidas escolhidas pelo usuario.
    DefinirDelegacoes(Delegacoes),
    /// Grava a convocacao: os convocados desfalcam os clubes de `from` a
    /// `until` e passam a ser o elenco da selecao. Lista invalida e erro.
    RegistrarConvocacao(CallupAssignment),
    /// Abre, avanca ou (`None`) encerra o dia de jogo ao vivo.
    GravarDiaAberto(Option<Box<DiaAberto>>),
    /// Aplica a intervencao do usuario na partida aberta.
    Intervir { seed: u64, comando: ComandoAoVivo },
    /// Story 10.1: os atributos do atleta depois da evolucao anual.
    EvoluirJogador {
        jogador: PlayerId,
        atributos: Box<Attributes>,
    },
    /// Story 10.2: tira o atleta de clubes e convocacoes para sempre.
    AposentarJogador { jogador: PlayerId },
    /// Story 10.2: cria o jovem que repoe um aposentado; `clube` `None` =
    /// no exterior ou, fora dele, agente livre do mercado. O nome e internado
    /// na aplicacao.
    CriarRegen {
        clube: Option<ClubId>,
        profissional: bool,
        nome: String,
        jogador: Box<Player>,
    },
    /// Sobe um junior ao elenco profissional.
    PromoverJunior { clube: ClubId, jogador: PlayerId },
    /// Lanca no patrimonio do tecnico do usuario; debito que o saldo nao
    /// cobre e `SaldoInsuficiente`.
    LancarPatrimonio {
        origem: OrigemLancamento,
        valor: Money,
    },
    /// Taxa anual sem saldo: a licenca fica suspensa ate o pagamento.
    SuspenderLicenca(TaxaPendente),
    /// Debita o curso da proxima licenca e o inicia; sem saldo e erro.
    IniciarCurso,
    /// O curso acabou: sobe a licenca, os atributos e a reputacao.
    ConcluirCurso,
    /// Grava os recordes historicos ja atualizados pelo `PostMatch`.
    DefinirRecordes(Box<crate::RecordsBook>),
    /// Story 13.5: um titulo continental no ranking do tecnico campeao.
    CreditarTitulo { coach: CoachId, temporada: u16 },
    /// Story 14.1: pontos de atributo da temporada, cada um no atributo mais
    /// baixo abaixo do teto.
    EvoluirTecnico { coach: CoachId, pontos: u16 },
    /// Story 14.3: grava o premio no historico permanente.
    RegistrarPremio(Premio),
    /// Story 14.3: o titulo permanente de Craque.
    ConcederCraque { jogador: PlayerId },
    /// Story 14.4: o resumo da temporada no historico de carreira.
    RegistrarTemporadaCarreira(Box<TemporadaCarreira>),
    /// Épico 10: escrita nos campos de gestão do mundo.
    Gestao(crate::gestao::ComandoGestao),
    /// Épico 11: escrita nos campos do mercado.
    Mercado(crate::mercado::ComandoMercado),
    /// Auditoria 16/12: escrita na carreira do usuario (K3 a K6).
    Carreira(crate::ComandoCarreira),
}

/// Os ajustes de um atleta num [`Command::AjustarJogadores`]; zero (ou
/// `None`) e sem efeito. Cada campo e independente dos outros, entao a ordem
/// entre eles nao importa.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AjusteJogador {
    /// Soma a moral, saturada em `0..=100` (como [`Command::DeltaMoral`]).
    pub moral: i64,
    /// Soma a condicao, saturada em `0..=100` (como [`Command::DeltaCondicao`]).
    pub condicao: i64,
    /// Pontos de treino da temporada, por grupo (como o `Treinar` da gestao).
    pub pontos: [u16; 3],
    /// Dias descontados da lesao ativa (como [`Command::DecrementarLesao`]).
    pub lesao: u16,
    /// Jogos descontados da suspensao ativa (como
    /// [`Command::DecrementarSuspensao`]).
    pub suspensao: u8,
    /// A nova forma recente (como [`Command::AtualizarForma`]).
    pub forma: Option<u8>,
}

impl AjusteJogador {
    /// Sem nenhum efeito: nao precisa entrar no lote.
    pub fn vazio(&self) -> bool {
        *self == Self::default()
    }
}

/// Tipo do comando na ordenacao. `Create` vem primeiro para que as
/// referencias do mesmo lote ja encontrem a entidade.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum CommandKindTag {
    Create,
    CriarTecnico,
    DeltaMoral,
    DeltaCondicao,
    // logo depois dos deltas avulsos: o lote vem do ultimo emissor que mexe
    // nesses campos em cada etapa, entao o resultado e o do caminho avulso
    AjustarJogadores,
    DeltaCapacidade,
    DefinirOpcao,
    Enqueue,
    Dequeue,
    Emit,
    GravarEventos,
    AdvanceDate,
    ZerarDiasDesdeAutosave,
    RegistrarResultado,
    Suspender,
    DefinirAmarelos,
    Lesionar,
    DecrementarLesao,
    DecrementarSuspensao,
    AtualizarForma,
    RegistrarAtuacaoDia,
    EncerrarPosJogo,
    DefinirEscalacao,
    DefinirNumero,
    RegistrarNotasPartida,
    RegistrarNotaJogador,
    AbrirFase,
    RegistrarJogoLiga,
    AbrirRodada,
    AvancarVencedor,
    SetContinentalSlots,
    SetCbfRanking,
    SetTabelasContinentais,
    SetSeasonParticipants,
    ActivateCompetitionDef,
    AdvanceSeason,
    ArquivarTemporada,
    EncerrarCompeticao,
    MarcarLiderGarantido,
    CompactarTemporada,
    ResponderInbox,
    ExpirarInbox,
    EscolherClube,
    AceitarProposta,
    EncerrarProposta,
    EfetivarContrato,
    DeltaBoardConfidence,
    DeltaFanConfidence,
    SetBoardPressure,
    TriggerBoardUltimatum,
    SackCoach,
    DeltaPublico,
    DefinirConfiancaDiretoria,
    RegistrarRelatorioTemporada,
    RescindirContrato,
    ContratarTecnicoIa,
    RegistrarRankingTecnico,
    DeltaReputacaoTecnico,
    DeltaSalarioMercado,
    AbrirVagaSelecao,
    ContratarTecnicoSelecao,
    RegistrarResfriamento,
    DefinirDelegacoes,
    RegistrarConvocacao,
    GravarDiaAberto,
    Intervir,
    EvoluirJogador,
    AposentarJogador,
    CriarRegen,
    PromoverJunior,
    LancarPatrimonio,
    SuspenderLicenca,
    IniciarCurso,
    ConcluirCurso,
    DefinirRecordes,
    CreditarTitulo,
    EvoluirTecnico,
    RegistrarPremio,
    ConcederCraque,
    RegistrarTemporadaCarreira,
    Gestao,
    Mercado,
    Carreira,
}

impl Command {
    pub fn kind(&self) -> CommandKindTag {
        match self {
            Self::Create { .. } => CommandKindTag::Create,
            Self::CriarTecnico { .. } => CommandKindTag::CriarTecnico,
            Self::DeltaMoral { .. } => CommandKindTag::DeltaMoral,
            Self::DeltaCondicao { .. } => CommandKindTag::DeltaCondicao,
            Self::AjustarJogadores(_) => CommandKindTag::AjustarJogadores,
            Self::DeltaCapacidade { .. } => CommandKindTag::DeltaCapacidade,
            Self::DefinirOpcao(_) => CommandKindTag::DefinirOpcao,
            Self::Enqueue(_) => CommandKindTag::Enqueue,
            Self::Dequeue { .. } => CommandKindTag::Dequeue,
            Self::Emit { .. } => CommandKindTag::Emit,
            Self::GravarEventos(_) => CommandKindTag::GravarEventos,
            Self::AdvanceDate => CommandKindTag::AdvanceDate,
            Self::ZerarDiasDesdeAutosave => CommandKindTag::ZerarDiasDesdeAutosave,
            Self::RegistrarResultado { .. } => CommandKindTag::RegistrarResultado,
            Self::Suspender { .. } => CommandKindTag::Suspender,
            Self::DefinirAmarelos { .. } => CommandKindTag::DefinirAmarelos,
            Self::Lesionar { .. } => CommandKindTag::Lesionar,
            Self::DecrementarLesao { .. } => CommandKindTag::DecrementarLesao,
            Self::DecrementarSuspensao { .. } => CommandKindTag::DecrementarSuspensao,
            Self::AtualizarForma { .. } => CommandKindTag::AtualizarForma,
            Self::RegistrarAtuacaoDia { .. } => CommandKindTag::RegistrarAtuacaoDia,
            Self::EncerrarPosJogo => CommandKindTag::EncerrarPosJogo,
            Self::DefinirEscalacao { .. } => CommandKindTag::DefinirEscalacao,
            Self::DefinirNumero { .. } => CommandKindTag::DefinirNumero,
            Self::RegistrarNotasPartida { .. } => CommandKindTag::RegistrarNotasPartida,
            Self::RegistrarNotaJogador { .. } => CommandKindTag::RegistrarNotaJogador,
            Self::AbrirFase { .. } => CommandKindTag::AbrirFase,
            Self::RegistrarJogoLiga { .. } => CommandKindTag::RegistrarJogoLiga,
            Self::AbrirRodada { .. } => CommandKindTag::AbrirRodada,
            Self::AvancarVencedor { .. } => CommandKindTag::AvancarVencedor,
            Self::SetSeasonParticipants { .. } => CommandKindTag::SetSeasonParticipants,
            Self::SetContinentalSlots(_) => CommandKindTag::SetContinentalSlots,
            Self::SetCbfRanking(_) => CommandKindTag::SetCbfRanking,
            Self::SetTabelasContinentais(_) => CommandKindTag::SetTabelasContinentais,
            Self::ActivateCompetitionDef { .. } => CommandKindTag::ActivateCompetitionDef,
            Self::AdvanceSeason { .. } => CommandKindTag::AdvanceSeason,
            Self::ArquivarTemporada(_) => CommandKindTag::ArquivarTemporada,
            Self::EncerrarCompeticao { .. } => CommandKindTag::EncerrarCompeticao,
            Self::MarcarLiderGarantido { .. } => CommandKindTag::MarcarLiderGarantido,
            Self::CompactarTemporada { .. } => CommandKindTag::CompactarTemporada,
            Self::ResponderInbox { .. } => CommandKindTag::ResponderInbox,
            Self::ExpirarInbox { .. } => CommandKindTag::ExpirarInbox,
            Self::EscolherClube { .. } => CommandKindTag::EscolherClube,
            Self::AceitarProposta { .. } => CommandKindTag::AceitarProposta,
            Self::EncerrarProposta { .. } => CommandKindTag::EncerrarProposta,
            Self::EfetivarContrato { .. } => CommandKindTag::EfetivarContrato,
            Self::DeltaBoardConfidence { .. } => CommandKindTag::DeltaBoardConfidence,
            Self::DeltaFanConfidence { .. } => CommandKindTag::DeltaFanConfidence,
            Self::SetBoardPressure { .. } => CommandKindTag::SetBoardPressure,
            Self::TriggerBoardUltimatum { .. } => CommandKindTag::TriggerBoardUltimatum,
            Self::SackCoach { .. } => CommandKindTag::SackCoach,
            Self::DeltaPublico { .. } => CommandKindTag::DeltaPublico,
            Self::DefinirConfiancaDiretoria { .. } => CommandKindTag::DefinirConfiancaDiretoria,
            Self::RegistrarRelatorioTemporada { .. } => CommandKindTag::RegistrarRelatorioTemporada,
            Self::RescindirContrato { .. } => CommandKindTag::RescindirContrato,
            Self::ContratarTecnicoIa { .. } => CommandKindTag::ContratarTecnicoIa,
            Self::RegistrarRankingTecnico { .. } => CommandKindTag::RegistrarRankingTecnico,
            Self::DeltaReputacaoTecnico { .. } => CommandKindTag::DeltaReputacaoTecnico,
            Self::DeltaSalarioMercado { .. } => CommandKindTag::DeltaSalarioMercado,
            Self::AbrirVagaSelecao { .. } => CommandKindTag::AbrirVagaSelecao,
            Self::ContratarTecnicoSelecao { .. } => CommandKindTag::ContratarTecnicoSelecao,
            Self::RegistrarResfriamento { .. } => CommandKindTag::RegistrarResfriamento,
            Self::DefinirDelegacoes(_) => CommandKindTag::DefinirDelegacoes,
            Self::RegistrarConvocacao(_) => CommandKindTag::RegistrarConvocacao,
            Self::GravarDiaAberto(_) => CommandKindTag::GravarDiaAberto,
            Self::Intervir { .. } => CommandKindTag::Intervir,
            Self::EvoluirJogador { .. } => CommandKindTag::EvoluirJogador,
            Self::AposentarJogador { .. } => CommandKindTag::AposentarJogador,
            Self::CriarRegen { .. } => CommandKindTag::CriarRegen,
            Self::PromoverJunior { .. } => CommandKindTag::PromoverJunior,
            Self::LancarPatrimonio { .. } => CommandKindTag::LancarPatrimonio,
            Self::SuspenderLicenca(_) => CommandKindTag::SuspenderLicenca,
            Self::IniciarCurso => CommandKindTag::IniciarCurso,
            Self::ConcluirCurso => CommandKindTag::ConcluirCurso,
            Self::DefinirRecordes(_) => CommandKindTag::DefinirRecordes,
            Self::CreditarTitulo { .. } => CommandKindTag::CreditarTitulo,
            Self::EvoluirTecnico { .. } => CommandKindTag::EvoluirTecnico,
            Self::RegistrarPremio(_) => CommandKindTag::RegistrarPremio,
            Self::ConcederCraque { .. } => CommandKindTag::ConcederCraque,
            Self::RegistrarTemporadaCarreira(_) => CommandKindTag::RegistrarTemporadaCarreira,
            Self::Gestao(_) => CommandKindTag::Gestao,
            Self::Mercado(_) => CommandKindTag::Mercado,
            Self::Carreira(_) => CommandKindTag::Carreira,
        }
    }

    /// ID (ou numero do [`TmpRef`]) do alvo; `0` para comandos sem entidade.
    pub fn entity_raw_id(&self) -> u32 {
        match self {
            Self::Create { tmp, .. } => tmp.0,
            Self::DeltaMoral { jogador, .. }
            | Self::DeltaCondicao { jogador, .. }
            | Self::Suspender { jogador, .. }
            | Self::DefinirAmarelos { jogador, .. }
            | Self::Lesionar { jogador, .. }
            | Self::DecrementarLesao { jogador, .. }
            | Self::DecrementarSuspensao { jogador, .. }
            | Self::AtualizarForma { jogador, .. }
            | Self::RegistrarAtuacaoDia { jogador, .. }
            | Self::RegistrarNotaJogador { jogador, .. } => jogador.raw(),
            Self::DeltaCapacidade { estadio, .. } => estadio.raw(),
            Self::RegistrarResultado { partida, .. }
            | Self::RegistrarNotasPartida { partida, .. }
            | Self::RegistrarJogoLiga { partida, .. }
            | Self::AvancarVencedor { partida, .. } => partida.0,
            Self::AbrirFase { fase, .. } | Self::AbrirRodada { fase, .. } => fase.competicao.0,
            Self::SetSeasonParticipants { competicao, .. }
            | Self::ActivateCompetitionDef { competicao, .. }
            | Self::EncerrarCompeticao { competicao, .. } => competicao.0,
            Self::MarcarLiderGarantido { fase, .. } => fase.competicao.0,
            Self::CompactarTemporada { temporada } => u32::from(*temporada),
            Self::ResponderInbox { id, .. } | Self::ExpirarInbox { id, .. } => id.0,
            Self::AceitarProposta { item } | Self::EncerrarProposta { item } => item.0,
            Self::EfetivarContrato { contrato }
            | Self::DeltaBoardConfidence { contrato, .. }
            | Self::DeltaFanConfidence { contrato, .. }
            | Self::SetBoardPressure { contrato, .. }
            | Self::TriggerBoardUltimatum { contrato }
            | Self::SackCoach { contrato }
            | Self::RescindirContrato { contrato } => contrato.0,
            Self::DeltaPublico { clube, .. } | Self::ContratarTecnicoIa { clube, .. } => clube.0,
            Self::RegistrarRelatorioTemporada { coach, .. }
            | Self::RegistrarRankingTecnico { coach, .. }
            | Self::DeltaReputacaoTecnico { coach, .. }
            | Self::DeltaSalarioMercado { coach, .. }
            | Self::CreditarTitulo { coach, .. } => coach.0,
            | Self::EvoluirTecnico { coach, .. } => coach.0,
            Self::DefinirConfiancaDiretoria { contrato, .. } => contrato.0,
            Self::AbrirVagaSelecao { nacao, .. }
            | Self::ContratarTecnicoSelecao { nacao, .. }
            | Self::RegistrarResfriamento { nacao, .. } => nacao.0,
            Self::EscolherClube { clube } => clube.0,
            Self::EvoluirJogador { jogador, .. }
            | Self::AposentarJogador { jogador }
            | Self::PromoverJunior { jogador, .. }
            | Self::ConcederCraque { jogador } => jogador.0,
            Self::CriarRegen { clube, .. } => clube.map_or(0, |c| c.0),
            Self::RegistrarConvocacao(a) => a.nation.0,
            Self::Gestao(g) => g.entidade(),
            Self::Mercado(m) => m.entidade(),
            Self::Carreira(c) => c.entidade(),
            // sem entidade na chave: os lotes valem na ordem em que o sistema
            // os emitiu
            Self::DefinirOpcao(_)
            | Self::AjustarJogadores(_)
            | Self::DefinirDelegacoes(_)
            | Self::Enqueue(_)
            | Self::Dequeue { .. }
            | Self::Emit { .. }
            | Self::GravarEventos(_)
            | Self::CriarTecnico { .. }
            | Self::AdvanceDate
            | Self::ZerarDiasDesdeAutosave
            | Self::EncerrarPosJogo
            | Self::DefinirRecordes(_)
            // sem entidade na chave: a ordem da fila do usuario se mantem
            | Self::DefinirEscalacao { .. }
            | Self::DefinirNumero { .. }
            | Self::SetContinentalSlots(_)
            | Self::SetCbfRanking(_)
            | Self::SetTabelasContinentais(_)
            | Self::AdvanceSeason { .. }
            | Self::ArquivarTemporada(_)
            | Self::GravarDiaAberto(_)
            | Self::Intervir { .. }
            | Self::LancarPatrimonio { .. }
            | Self::SuspenderLicenca(_)
            | Self::IniciarCurso
            | Self::ConcluirCurso
            | Self::RegistrarPremio(_)
            | Self::RegistrarTemporadaCarreira(_) => 0,
        }
    }
}

/// Chave de ordenacao dos comandos de uma etapa; unica dentro dela.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct OrderKey {
    pub stage: Stage,
    pub kind: CommandKindTag,
    pub entity_raw_id: u32,
    pub emitter: SystemTag,
    pub local_idx: u32,
}

/// Um sistema da simulacao. Le o snapshot do inicio da etapa e so devolve
/// comandos; dois sistemas da mesma etapa precisam de `tag`s diferentes.
pub trait System: Sync {
    fn stage(&self) -> Stage;
    fn tag(&self) -> SystemTag;
    fn run(&self, world: &World) -> Vec<Command>;
    /// [`Self::run`] de um sistema que pode recusar o dia; o erro interrompe o
    /// ciclo.
    fn try_run(&self, world: &World) -> Result<Vec<Command>, CoreError> {
        Ok(self.run(world))
    }
}
