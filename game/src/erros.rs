//! As mensagens de erro que chegam ao jogador (bug 12 de 16/12: "muitos
//! erros aparecem sem tratamento e sem mensagem clara"). Todo erro do motor
//! vira uma frase no idioma do jogo, com o que fazer; o texto tecnico do
//! `Display` (`carreira.saldo_insuficiente: faltam Money(…)`) fica so no log.
//!
//! Os `match` de [`core`] e [`motor`] nao tem `_`: uma variante nova de
//! `CoreError` ou `EngineError` nao compila sem a sua mensagem, e o teste do
//! catalogo (`i18n.rs`) cobra a traducao de cada uma nos tres idiomas.

use std::any::Any;
use std::cell::RefCell;
use std::fmt::Display;

use bevy::prelude::*;
use uaifoot_core::{CoreError, FichaError, RolloverError};
use uaifoot_engine::{EngineError, MotivoSaveIlegivel};

use crate::ui::{self, Fonts};
use crate::{Action, Screen};

/// O erro em portugues claro (ou no idioma escolhido). `EngineError` e
/// `CoreError` ganham a mensagem propria; o resto (texto de disco, de pack,
/// as frases que o host ja escreve) passa como esta.
pub fn mensagem<E: Display + 'static>(e: E) -> String {
    let any: &dyn Any = &e;
    let m = if let Some(m) = any.downcast_ref::<EngineError>() {
        motor(m)
    } else if let Some(c) = any.downcast_ref::<CoreError>() {
        core(c)
    } else {
        return e.to_string();
    };
    debug!("erro do motor: {e}");
    m
}

/// O nome da variante (`IdsEsgotados`), para o jogador citar no relatorio.
fn codigo(e: &dyn std::fmt::Debug) -> String {
    let d = format!("{e:?}");
    d.split([' ', '{', '('])
        .next()
        .unwrap_or_default()
        .to_owned()
}

/// Erro que so um bug do motor produz: nada mudou e o caminho e o relatorio.
fn interno(e: &dyn std::fmt::Debug) -> String {
    trf!(
        "Erro interno do motor ({}). Nada mudou: salve, reabra o jogo e, se repetir, envie o relatório de erro.",
        codigo(e)
    )
}

fn motor(e: &EngineError) -> String {
    use EngineError as E;
    match e {
        E::Core(c) => core(c),
        E::NotFound(x) => trf!("Jogador não encontrado: {}. Volte e abra de novo.", x),
        E::ClubNotFound(x) => trf!("Clube não encontrado: {}. Volte e abra de novo.", x),
        E::Pack(p) => trf!(
            "O pack foi recusado ({}). Reinstale o pack ou escolha outro.",
            p
        ),
        E::Save(_) => match e.motivo_save() {
            Some(MotivoSaveIlegivel::FormatoMaisNovo { .. }) => {
                tr!("Esse save é de uma versão mais nova do UaiFoot. Atualize o jogo.").into()
            }
            Some(MotivoSaveIlegivel::FormatoAntigo { .. }) => {
                tr!("Esse save é de uma versão antiga que não abre mais. Comece um novo jogo.")
                    .into()
            }
            Some(MotivoSaveIlegivel::NaoESave) => {
                tr!("Esse arquivo não é um save do UaiFoot.").into()
            }
            _ => tr!("O save está danificado. Abra a cópia de segurança (.bak) em Saves.").into(),
        },
        E::ReplayForaDeOrdem { .. } | E::ReplayEntrada { .. } | E::ReplayDivergente => {
            tr!("O save não reproduziu igual. Abra a cópia de segurança (.bak) em Saves.").into()
        }
        E::DesfazerPeloSave(_) => {
            tr!("O desfazer falhou e o jogo voltou ao último save. Confira e refaça o que faltou.")
                .into()
        }
        E::Bloqueado(_) => tr!("Há itens urgentes na Caixa. Responda-os para avançar.").into(),
        E::InvalidState(x) => trf!("Isso não vale agora: {}.", x),
        E::MatchInProgress => tr!("Há uma partida aberta. Termine o jogo antes.").into(),
        E::NoOpenMatch => tr!("Não há partida aberta.").into(),
        E::InvalidLineup(m) => trf!("Escalação inválida para o apito: {}. Ajuste a Tática.", m),
        E::TaticaInvalida(x) => trf!("Tática inválida: {}. Confira o arquivo.", x),
        E::CalibrationInvalid(_) => interno(e),
    }
}

fn core(e: &CoreError) -> String {
    use CoreError as C;
    match e {
        C::Calendar(_) => tr!(
            "O calendário da temporada não fechou: uma rodada ficou sem data. Salve e envie o relatório de erro."
        )
        .into(),
        C::Rollover(RolloverError::CompetitionNotFinished { competicao }) => trf!(
            "A temporada não pode virar: {} ainda não acabou. Avance os dias até o fim dela.",
            competicao
        ),
        C::Rollover(RolloverError::UnresolvedEntry { competicao, .. }) => trf!(
            "A próxima temporada não fechou as vagas de {}. Salve e envie o relatório de erro.",
            competicao
        ),
        C::Ficha(FichaError::NomeVazio) => tr!("Dê um nome ao técnico.").into(),
        C::Ficha(FichaError::IdadeInvalida { idade }) => {
            trf!("A idade {} está fora da faixa aceita. Escolha outra.", idade)
        }
        C::Ficha(FichaError::SelecaoInexistente { .. }) => {
            tr!("A seleção escolhida não existe neste pack. Escolha outra.").into()
        }
        C::Ficha(FichaError::PontosInvalidos { soma }) => trf!(
            "Os atributos somam {} pontos. Distribua exatamente os pontos pedidos.",
            soma
        ),
        C::Ficha(FichaError::AtributoForaDaEscala { atributo, .. }) => {
            trf!("O atributo {} está fora da escala. Ajuste o valor.", atributo)
        }
        C::InvalidCompetition { motivo } | C::InvalidBracket { motivo } => {
            trf!("Competição inválida no pack: {}. Confira o pack.", motivo)
        }
        C::InvalidDate { .. } | C::DateOutOfRange => {
            tr!("Data inválida. Confira a data.").into()
        }
        C::InvalidSlug(x) => trf!("Identificador inválido no pack: {}. Confira o pack.", x),
        C::UnknownRuleSet(x) => trf!("Regras desconhecidas no pack: {}. Confira o pack.", x),
        C::NotFound { kind, id } => trf!(
            "Não encontrado: {} nº {}. Pode ter saído do jogo; volte e abra de novo.",
            kind,
            id
        ),
        C::ImmutableOption => tr!("Essa opção é fixa: só muda num novo jogo.").into(),
        C::InvalidOptionValue => {
            tr!("Valor de opção inválido. Escolha um dos valores da lista.").into()
        }
        C::VarUnavailableForCompetition { .. } => {
            tr!("O VAR não existe nessa competição.").into()
        }
        C::NoEligibleReferee { .. } => tr!(
            "Não há árbitro disponível para essa competição. Salve e envie o relatório de erro."
        )
        .into(),
        C::PlayerIneligible { .. } => tr!(
            "Esse jogador não pode ser escalado: é de outro clube, está lesionado ou suspenso. Escolha outro."
        )
        .into(),
        C::DuplicateShirtNumber { numero, .. } => trf!(
            "A camisa {} já é de outro jogador do clube. Escolha outro número.",
            numero
        ),
        C::InvalidShirtNumber { .. } => tr!("O número da camisa vai de 1 a 99.").into(),
        C::InvalidGridCell { .. } => {
            tr!("Essa posição fica fora do campo tático. Escolha outra.").into()
        }
        C::InvalidLineup { motivo, .. } => {
            trf!("Escalação inválida: {}. Ajuste a Tática.", motivo)
        }
        C::IllegalSubstitution { motivo } => trf!("Troca não permitida: {}.", motivo),
        C::SubLimitReached => tr!("Sem trocas ou paradas disponíveis.").into(),
        C::PartidaJaRealizada { .. } => tr!("Essa partida já foi jogada.").into(),
        C::MatchNotFinished => tr!("A partida ainda não acabou. Termine o jogo antes.").into(),
        C::InboxRespostaInvalida { .. } => {
            tr!("Essa resposta não vale mais. Abra a Caixa de novo.").into()
        }
        C::InvalidMatchChoice { .. } => {
            tr!("Essa partida não pode ser escolhida. Escolha uma das partidas do dia.").into()
        }
        C::InboxItemInvalido { motivo } => {
            trf!("Item da Caixa inválido: {}. Abra a Caixa de novo.", motivo)
        }
        C::EscolhaClubeInvalida { motivo } => trf!("Não dá para assumir esse clube: {}.", motivo),
        C::NegociacaoInvalida { motivo } => trf!("Negociação recusada: {}.", motivo),
        C::PropostaInvalida { motivo } => trf!("Proposta inválida: {}.", motivo),
        C::AcaoInvalida { motivo } => trf!("Ação recusada: {}.", motivo),
        C::ExclusividadeAtiva => tr!(
            "Seu contrato é exclusivo: não dá para acumular a seleção. Espere o fim dele ou negocie outro."
        )
        .into(),
        C::VinculoDuplicado => tr!("Você já tem um contrato desse tipo.").into(),
        C::ConfirmacaoNecessaria { multa } => trf!(
            "Isso custa uma multa de {}. Confirme para seguir.",
            ui::money(multa.0)
        ),
        C::InvalidCallup { motivo } => trf!("Convocação inválida: {}. Ajuste a lista.", motivo),
        C::SaldoInsuficiente { falta }
        | C::CursoRecusado(uaifoot_core::RecusaCurso::SemDinheiro { falta }) => {
            trf!("Dinheiro insuficiente: faltam {}.", ui::money(falta.0))
        }
        // item 9 da 4.3: a mesma frase que a tela mostra no botao desabilitado
        C::CursoRecusado(r) => trf!("Inscrição recusada: {}.", recusa_curso(r)),
        C::InvalidRange
        | C::DuplicateId { .. }
        | C::NameTableFull
        | C::NameTableVazia
        | C::TmpRefNaoResolvido { .. }
        | C::TmpRefDuplicado { .. }
        | C::AvancoDeDataEmEtapa
        | C::ZeragemDeAutosaveEmEtapa
        | C::InvalidTiebreakConfig
        | C::IdsEsgotados { .. } => interno(e),
    }
}

thread_local! {
    /// A ultima view que falhou neste redesenho (o [`crate::career::Shown`]
    /// anota), para o estado vazio dizer o motivo.
    static VIEW: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Item 9 da 4.3: por que o curso (ou o auxiliar) nao cabe hoje, numa frase
/// curta, sem ponto final: vai no botao desabilitado e no aviso de erro.
pub fn recusa_curso(r: &uaifoot_core::RecusaCurso) -> String {
    use uaifoot_core::RecusaCurso as R;
    use uaifoot_core::career::cursos::Requisito;
    match r {
        R::SemTecnico => tr!("só o técnico com ficha faz cursos").into(),
        R::SemDinheiro { falta } => trf!("faltam {}", ui::money(falta.0)),
        R::JaFeito => tr!("já feito").into(),
        R::EmAndamento => tr!("já em andamento").into(),
        R::NoTeto => tr!("já no teto").into(),
        R::RequisitoFaltando(Requisito::Licenca(l)) => {
            trf!("exige a licença {}", ui::licenca_nome(*l))
        }
        R::RequisitoFaltando(Requisito::Auxiliar) => tr!("contrate um auxiliar antes").into(),
    }
}

/// Anota o erro da view que falhou.
pub fn anotar_view(e: &str) {
    VIEW.with(|v| *v.borrow_mut() = Some(e.to_owned()));
}

/// A tela que nao montou porque a view falhou (E27): o estado vazio com o
/// motivo e o caminho de volta ao Inicio, em vez da tela em branco.
pub fn view_falhou(p: &mut ChildSpawnerCommands, f: &Fonts) {
    let motivo = VIEW
        .with(|v| v.borrow().clone())
        .unwrap_or_else(|| tr!("O motor não respondeu.").into());
    ui::empty_state(
        p,
        f,
        "inicio",
        tr!("Não deu para mostrar esta tela"),
        &motivo,
        Some((tr!("Voltar ao Início"), Action::Go(Screen::Hub), None)),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{Lang, set_lang};
    use uaifoot_core::Money;

    /// Uma amostra de cada variante (as com campo, com um valor qualquer).
    fn amostras() -> Vec<CoreError> {
        use CoreError as C;
        vec![
            C::Calendar(uaifoot_core::CalendarError::NoAvailableSlot {
                season: 2027,
                competition: "brasileiro".into(),
                stage: 0,
                round: 3,
            }),
            C::Rollover(RolloverError::CompetitionNotFinished {
                competicao: "Paulista".into(),
            }),
            C::Rollover(RolloverError::UnresolvedEntry {
                competicao: "Copa".into(),
                motivo: "x".into(),
            }),
            C::Ficha(FichaError::NomeVazio),
            C::Ficha(FichaError::IdadeInvalida { idade: 12 }),
            C::Ficha(FichaError::SelecaoInexistente { selecao: 9 }),
            C::Ficha(FichaError::PontosInvalidos { soma: 31 }),
            C::Ficha(FichaError::AtributoForaDaEscala {
                atributo: "tatica",
                valor: 99,
            }),
            C::InvalidCompetition { motivo: "x" },
            C::InvalidBracket { motivo: "x" },
            C::InvalidDate {
                year: 2027,
                month: 2,
                day: 30,
            },
            C::DateOutOfRange,
            C::InvalidRange,
            C::InvalidSlug("a b".into()),
            C::NotFound {
                kind: "jogador",
                id: 7,
            },
            C::DuplicateId {
                kind: "jogador",
                id: 7,
            },
            C::NameTableFull,
            C::NameTableVazia,
            C::TmpRefNaoResolvido { tmp: 1 },
            C::TmpRefDuplicado { tmp: 1 },
            C::AvancoDeDataEmEtapa,
            C::ZeragemDeAutosaveEmEtapa,
            C::ImmutableOption,
            C::InvalidOptionValue,
            C::VarUnavailableForCompetition { competicao: 1 },
            C::NoEligibleReferee { competicao: 1 },
            C::PlayerIneligible { jogador: 1 },
            C::DuplicateShirtNumber {
                clube: 1,
                numero: 10,
            },
            C::InvalidShirtNumber { numero: 0 },
            C::InvalidGridCell { col: 9, row: 9 },
            C::InvalidLineup {
                clube: 1,
                motivo: "sem goleiro",
            },
            C::InvalidTiebreakConfig,
            C::IllegalSubstitution { motivo: "x" },
            C::SubLimitReached,
            C::UnknownRuleSet("x".into()),
            C::PartidaJaRealizada { partida: 1 },
            C::MatchNotFinished,
            C::InboxRespostaInvalida { item: 1 },
            C::InvalidMatchChoice { partida: 1 },
            C::InboxItemInvalido { motivo: "x" },
            C::EscolhaClubeInvalida { motivo: "x" },
            C::NegociacaoInvalida { motivo: "x" },
            C::PropostaInvalida { motivo: "x" },
            C::AcaoInvalida { motivo: "x" },
            C::ExclusividadeAtiva,
            C::VinculoDuplicado,
            C::ConfirmacaoNecessaria {
                multa: Money(1_000_000),
            },
            C::InvalidCallup { motivo: "x" },
            C::IdsEsgotados { kind: "jogador" },
            C::SaldoInsuficiente {
                falta: Money(500_000),
            },
            C::CursoRecusado(uaifoot_core::RecusaCurso::JaFeito),
        ]
    }

    /// Os erros de comando que o motor devolve alem do `CoreError`.
    fn amostras_motor() -> Vec<EngineError> {
        use EngineError as E;
        vec![
            E::NotFound("7".into()),
            E::ClubNotFound("7".into()),
            E::Save(uaifoot_engine::SaveError::Truncado),
            E::Save(uaifoot_engine::SaveError::MagicInvalido),
            E::ReplayDivergente,
            E::Bloqueado(Vec::new()),
            E::InvalidState("x".into()),
            E::MatchInProgress,
            E::NoOpenMatch,
            E::InvalidLineup("x"),
            E::TaticaInvalida("x".into()),
            E::CalibrationInvalid("x".into()),
            E::Core(CoreError::SubLimitReached),
        ]
    }

    /// O texto tecnico que nao pode chegar ao jogador: a chave do motor
    /// (`carreira.`), o `Debug` do dinheiro e o `Display` cru.
    fn tecnico(msg: &str, cru: &str) -> bool {
        msg == cru
            || msg.contains("Money(")
            || msg.contains('_') && !msg.contains("Erro interno")
            || ["carreira.", "inbox.", "ficha.", "rollover.", "calendar."]
                .iter()
                .any(|k| msg.contains(k))
    }

    #[test]
    fn todo_erro_do_motor_tem_mensagem_clara_nos_tres_idiomas() {
        for lang in Lang::ALL {
            set_lang(lang);
            for e in amostras() {
                let m = mensagem(e.clone());
                assert!(!tecnico(&m, &e.to_string()), "{lang:?} {e:?}: {m}");
                // a mensagem diz o que fazer ou o motivo: nunca uma palavra so
                assert!(m.split(' ').count() >= 3, "{lang:?} {e:?}: {m}");
            }
            for e in amostras_motor() {
                let cru = e.to_string();
                let m = mensagem(e);
                assert!(!tecnico(&m, &cru), "{lang:?}: {m}");
            }
        }
        set_lang(Lang::Pt);
    }

    /// As amostras cobrem toda variante de `CoreError` (lidas do fonte do
    /// core): variante nova sem amostra falha aqui.
    #[test]
    fn amostras_cobrem_todo_core_error() {
        // lido em tempo de teste (o `include_str` confundiria o teste do catalogo)
        let caminho = concat!(env!("CARGO_MANIFEST_DIR"), "/../crates/core/src/error.rs");
        let fonte = std::fs::read_to_string(caminho).expect("fonte do core");
        let corpo = fonte
            .split("pub enum CoreError {")
            .nth(1)
            .and_then(|r| r.split("\n}").next())
            .expect("enum CoreError no fonte");
        let tem: Vec<String> = amostras().iter().map(|e| codigo(e)).collect();
        for linha in corpo.lines().map(str::trim) {
            if !linha.starts_with(|c: char| c.is_ascii_uppercase()) {
                continue;
            }
            let nome: String = linha
                .chars()
                .take_while(char::is_ascii_alphanumeric)
                .collect();
            assert!(tem.contains(&nome), "CoreError::{nome} sem amostra");
        }
    }

    #[test]
    fn traduz_no_idioma_escolhido() {
        set_lang(Lang::En);
        let en = mensagem(CoreError::SubLimitReached);
        set_lang(Lang::Pt);
        assert_ne!(en, mensagem(CoreError::SubLimitReached));
    }

    #[test]
    fn texto_que_nao_e_do_motor_passa_como_esta() {
        assert_eq!(mensagem("disco cheio"), "disco cheio");
    }
}
