//! Erro unico do crate.

use thiserror::Error;

/// Motivo de [`CoreError::InvalidCompetition`] para uma partida de um clube
/// contra ele mesmo: o mesmo texto no `apply` (fixture nova) e na liga
/// (registro e apuracao), para o host nao confundir com clube fora da fase.
pub const CONTRA_SI_MESMO: &str = "o clube nao joga contra si mesmo";

/// Falhas recuperaveis do core.
#[derive(Clone, Debug, Eq, PartialEq, Error)]
pub enum CoreError {
    #[error(transparent)]
    Calendar(#[from] crate::CalendarError),
    #[error(transparent)]
    Rollover(#[from] RolloverError),
    #[error(transparent)]
    Ficha(#[from] FichaError),
    #[error("competicao invalida: {motivo}")]
    InvalidCompetition { motivo: &'static str },
    #[error("competitions.invalid_bracket: {motivo}")]
    InvalidBracket { motivo: &'static str },
    #[error("data invalida: {year:04}-{month:02}-{day:02}")]
    InvalidDate { year: i32, month: u8, day: u8 },
    #[error("data fora da faixa 0001-01-01..=9999-12-31")]
    DateOutOfRange,
    #[error("intervalo de sorteio invalido")]
    InvalidRange,
    #[error("slug invalido: {0:?}")]
    InvalidSlug(String),
    #[error("{kind} {id} nao encontrado")]
    NotFound { kind: &'static str, id: u32 },
    #[error("{kind} {id} ja existe")]
    DuplicateId { kind: &'static str, id: u32 },
    #[error("tabela de nomes cheia")]
    NameTableFull,
    #[error("sem nomes na tabela para gerar tecnico")]
    NameTableVazia,
    #[error(
        "TmpRef {tmp} nao resolvido: o lote nao criou antes uma entidade do tipo esperado com esse numero"
    )]
    TmpRefNaoResolvido { tmp: u32 },
    #[error("TmpRef {tmp} criado duas vezes no mesmo lote")]
    TmpRefDuplicado { tmp: u32 },
    #[error("AdvanceDate nao pode vir de uma etapa: so o fechamento do dia avanca a data")]
    AvancoDeDataEmEtapa,
    #[error("ZerarDiasDesdeAutosave nao pode vir de uma etapa: so o autosave zera o contador")]
    ZeragemDeAutosaveEmEtapa,
    #[error("opcao fixa do save nao muda depois da criacao")]
    ImmutableOption,
    #[error("valor de opcao invalido")]
    InvalidOptionValue,
    #[error("VAR indisponivel na competicao {competicao}")]
    VarUnavailableForCompetition { competicao: u32 },
    #[error("nenhum arbitro elegivel para a competicao {competicao}")]
    NoEligibleReferee { competicao: u32 },
    #[error("jogador {jogador} nao pode ser escalado: de outro clube, lesionado ou suspenso")]
    PlayerIneligible { jogador: u32 },
    #[error("camisa {numero} ja usada no clube {clube}")]
    DuplicateShirtNumber { clube: u32, numero: u8 },
    #[error("numero de camisa fora de 1..=99: {numero}")]
    InvalidShirtNumber { numero: u8 },
    #[error("celula fora da grade tatica: coluna {col}, linha {row}")]
    InvalidGridCell { col: u8, row: u8 },
    #[error("escalacao invalida do clube {clube}: {motivo}")]
    InvalidLineup { clube: u32, motivo: &'static str },
    #[error("configuracao de desempate invalida: agregado sem modo de desempate")]
    InvalidTiebreakConfig,
    #[error("substituicao ilegal: {motivo}")]
    IllegalSubstitution { motivo: &'static str },
    #[error("substituicao.limite_atingido: sem trocas ou paradas disponiveis")]
    SubLimitReached,
    #[error("conjunto de regras inexistente: {0:?}")]
    UnknownRuleSet(String),
    #[error("a partida {partida} ja tem resultado")]
    PartidaJaRealizada { partida: u32 },
    #[error("a partida ainda nao foi encerrada")]
    MatchNotFinished,
    #[error("inbox.resposta_invalida: item {item}")]
    InboxRespostaInvalida { item: u32 },
    #[error("comando.partida_invalida: partida {partida}")]
    InvalidMatchChoice { partida: u32 },
    #[error("inbox.item_invalido: {motivo}")]
    InboxItemInvalido { motivo: &'static str },
    #[error("carreira.escolha_clube_invalida: {motivo}")]
    EscolhaClubeInvalida { motivo: &'static str },
    #[error("carreira.negociacao_invalida: {motivo}")]
    NegociacaoInvalida { motivo: &'static str },
    #[error("carreira.proposta_invalida: {motivo}")]
    PropostaInvalida { motivo: &'static str },
    #[error("carreira.acao_invalida: {motivo}")]
    AcaoInvalida { motivo: &'static str },
    #[error("carreira.exclusividade_ativa: contrato exclusivo veda acumular selecao")]
    ExclusividadeAtiva,
    #[error("carreira.vinculo_duplicado: ja ha contrato ativo desse tipo")]
    VinculoDuplicado,
    #[error("carreira.confirmacao_necessaria: multa de {multa:?}")]
    ConfirmacaoNecessaria { multa: crate::Money },
    #[error("convocacao.lista_invalida: {motivo}")]
    InvalidCallup { motivo: &'static str },
    #[error("contador de {kind} esgotado")]
    IdsEsgotados { kind: &'static str },
    /// O patrimonio do tecnico nao cobre a despesa; `falta` e o que faltou.
    #[error("carreira.saldo_insuficiente: faltam {falta:?}")]
    SaldoInsuficiente { falta: crate::Money },
    /// Item 9 da 4.3: a inscricao num curso (ou a contratacao do auxiliar)
    /// foi recusada, com o motivo para a tela.
    #[error("carreira.curso_recusado: {0:?}")]
    CursoRecusado(crate::career::cursos::RecusaCurso),
}

/// Por que a virada de temporada foi recusada; o mundo nao muda.
#[derive(Clone, Debug, Eq, PartialEq, Error)]
pub enum RolloverError {
    #[error("rollover.competition_not_finished: {competicao:?}")]
    CompetitionNotFinished { competicao: String },
    /// Uma vaga da temporada seguinte nao tem de onde sair.
    #[error("rollover.unresolved_entry: {competicao:?}: {motivo}")]
    UnresolvedEntry { competicao: String, motivo: String },
}

/// Por que a ficha do tecnico foi recusada; nenhum estado muda.
#[derive(Clone, Debug, Eq, PartialEq, Error)]
pub enum FichaError {
    #[error("ficha.nome_vazio")]
    NomeVazio,
    #[error("ficha.idade_invalida: {idade}")]
    IdadeInvalida { idade: u8 },
    #[error("ficha.selecao_inexistente: {selecao}")]
    SelecaoInexistente { selecao: u32 },
    #[error("ficha.pontos_invalidos: soma {soma}")]
    PontosInvalidos { soma: u32 },
    #[error("ficha.atributo_fora_da_escala: {atributo} = {valor}")]
    AtributoForaDaEscala { atributo: &'static str, valor: u8 },
}
