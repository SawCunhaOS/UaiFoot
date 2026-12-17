//! Carreira do tecnico.

pub mod ai_coaches;
pub mod candidatura;
pub mod confidence;
pub mod cursos;
pub mod experiencia;
pub mod historico;
pub mod metas;
pub mod offers;
pub mod painel;
pub mod patrimonio;
pub mod premios;
pub mod profile;
pub mod ranking;
pub mod season_eval;

pub use ai_coaches::{generate_replacement_coach, run_ai_coach_carousel};
pub use candidatura::{VagaAberta, candidatura, vagas_abertas};
pub use confidence::{OPCAO_CIENTE, comandos_confianca};
pub use cursos::{
    AtributoTecnico, Auxiliar, CursoEmAndamento, CursoTecnico, CursosTecnico, EfeitoNoTime,
    PerfilAuxiliar, RecusaCurso, Requisito,
};
pub use experiencia::{Campanha, campanha, campanhas, comandos_evolucao};
pub use historico::TemporadaCarreira;
pub use metas::{
    AlvoMeta, EstadoMeta, Meta, MetaCompeticao, MetasTemporada, SituacaoCompeticao, SituacaoMeta,
    situacao_metas, situacao_na_competicao,
};
pub use offers::{
    Career, Contraoferta, Negociacao, OPCAO_ACEITAR, OPCAO_NEGOCIAR, OPCAO_RECUSAR, Proposta,
    ResignResult, clubes_com_vaga_real, comandos_carreira, contraproposta, data_fim,
    divisao_do_clube, faixa, multa_de_demissao, opcoes_da_proposta, remuneracao_anual,
    renovacao_aberta, request_contract_renewal, request_resignation, resignation, salario_de,
    termos_de, validar_vinculo,
};
pub use painel::{
    AmostraConfianca, CarreiraUsuario, ComandoCarreira, PedidoCarreira, confianca_ha_uma_semana,
};
pub use patrimonio::{
    CursoLicenca, Lancamento, OrigemLancamento, Patrimonio, TaxaPendente, comandos_patrimonio,
    curso_disponivel, despesas_na_fila, exigir_saldo, licenca_basta, licenca_efetiva,
    parcela_mensal,
};
pub use premios::{
    FORMACAO_SELECAO, Premiacoes, Premiado, Premio, TipoPremio, TituloJogador, premios_anuais,
    tecnico_do_mes,
};
pub use profile::{ATRIBUTO_MAX, ATRIBUTO_MIN, reputacao_inicial, validar_ficha};
pub use ranking::{
    CoachRanking, CoachRankingEntry, ranking_tecnicos, recompute_monthly_coach_ranking,
};
pub use season_eval::{
    BoardCommentCode, ClubGoal, Desempenho, SeasonReport, avaliar, comandos_do_contrato,
    confianca_inicial,
};
