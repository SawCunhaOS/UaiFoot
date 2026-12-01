//! Carreira do tecnico.

pub mod offers;
pub mod profile;

pub use offers::{
    Career, Contraoferta, Negociacao, OPCAO_ACEITAR, OPCAO_NEGOCIAR, OPCAO_RECUSAR, Proposta,
    comandos_carreira, contraproposta, data_fim, divisao_do_clube, faixa, opcoes_da_proposta,
    salario_de, termos_de,
};
pub use profile::{reputacao_inicial, validar_ficha};
