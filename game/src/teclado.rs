//! Teclado virtual do celular na versão web: a parte que não depende do
//! navegador (e por isso testa no desktop).
//!
//! O jogo é um `<canvas>`, e o celular só abre o teclado com um campo HTML
//! focado. O `main.js` mantém um `<input>` escondido: o jogo diz quando um
//! campo de texto ganha o foco ([`modo`]), e o que o jogador digita volta
//! como a edição do valor do input, antes e depois, que [`teclas_da_edicao`]
//! traduz nas mesmas teclas que o `type_text` já trata no teclado físico.
//! Assim não depende do `keydown`, que no Android chega como `Unidentified`.

use bevy::input::keyboard::Key;

use crate::editor::Ed;
use crate::{Action, Field};

/// O `inputmode` do `<input>` escondido para o campo: a semente só aceita
/// dígitos, e o teclado numérico evita o jogador procurar os números.
pub fn modo(campo: Field) -> &'static str {
    match campo {
        Field::Seed => "numeric",
        _ => "text",
    }
}

/// O campo que o toque nesta ação vai focar, se for de texto. Serve para o
/// iOS, que só abre o teclado com `focus()` dentro do gesto: o foco do campo
/// sai no clique (ao soltar), e o `touchend` do navegador chega antes do
/// quadro que o processa; o apertar, um quadro antes, já arma o input.
pub fn campo_do_toque(acao: &Action) -> Option<Field> {
    match acao {
        Action::WizFocus(f) => Some(*f),
        Action::Search => Some(Field::Search),
        Action::Ed(Ed::Rename(..)) => Some(Field::EdName),
        Action::Ed(Ed::BfFocus) => Some(Field::BfDir),
        Action::Ed(Ed::BfPaisesFocus) => Some(Field::BfPaises),
        _ => None,
    }
}

/// As teclas que levam o valor `antes` do input ao valor `depois`: um
/// Backspace por caractere apagado depois do prefixo comum e uma tecla por
/// caractere novo. Cobre o `insertText`, o `deleteContentBackward` (com o
/// sentinela do `main.js`, o input nunca fica vazio e o Backspace sempre
/// chega) e a composição do teclado (Gboard, autocorreção), que troca a
/// palavra inteira.
pub fn teclas_da_edicao(antes: &str, depois: &str) -> Vec<Key> {
    let comum = antes
        .chars()
        .zip(depois.chars())
        .take_while(|(a, b)| a == b)
        .count();
    let apagar = antes.chars().count() - comum;
    let novos = depois.chars().skip(comum).map(|c| match c {
        ' ' => Key::Space,
        '\n' | '\r' => Key::Enter,
        '\t' => Key::Tab,
        c => Key::Character(c.to_string().into()),
    });
    std::iter::repeat_n(Key::Backspace, apagar)
        .chain(novos)
        .collect()
}

/// A tecla nomeada que o `main.js` manda do `keydown` do input (Enter, Esc
/// e Tab não mudam o valor, então não passam por [`teclas_da_edicao`]).
pub fn tecla_nomeada(nome: &str) -> Option<Key> {
    match nome {
        "Enter" => Some(Key::Enter),
        "Escape" => Some(Key::Escape),
        "Tab" => Some(Key::Tab),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(s: &str) -> Key {
        Key::Character(s.into())
    }

    // o sentinela do main.js (espaço de largura zero)
    const S: &str = "\u{200b}";

    #[test]
    fn letra_digitada_vira_caractere() {
        assert_eq!(teclas_da_edicao(S, &format!("{S}a")), vec![c("a")]);
    }

    #[test]
    fn apagar_o_sentinela_vira_backspace() {
        assert_eq!(teclas_da_edicao(S, ""), vec![Key::Backspace]);
    }

    #[test]
    fn espaco_vira_a_tecla_space() {
        assert_eq!(teclas_da_edicao(S, &format!("{S} ")), vec![Key::Space]);
    }

    #[test]
    fn composicao_que_troca_a_palavra_apaga_e_reescreve() {
        // Gboard compondo: "Sam" vira "Sau" (autocorreção da última letra)
        let antes = format!("{S}Sam");
        let depois = format!("{S}Sau");
        assert_eq!(
            teclas_da_edicao(&antes, &depois),
            vec![Key::Backspace, c("u")]
        );
    }

    #[test]
    fn colar_texto_vira_uma_tecla_por_caractere() {
        assert_eq!(teclas_da_edicao(S, &format!("{S}é1")), vec![c("é"), c("1")]);
    }

    #[test]
    fn valor_igual_nao_gera_tecla() {
        assert!(teclas_da_edicao(S, S).is_empty());
    }

    #[test]
    fn teclas_nomeadas_do_keydown() {
        assert_eq!(tecla_nomeada("Enter"), Some(Key::Enter));
        assert_eq!(tecla_nomeada("Escape"), Some(Key::Escape));
        assert_eq!(tecla_nomeada("Tab"), Some(Key::Tab));
        assert_eq!(tecla_nomeada("Unidentified"), None);
    }

    #[test]
    fn semente_pede_teclado_numerico_e_o_resto_texto() {
        assert_eq!(modo(Field::Seed), "numeric");
        assert_eq!(modo(Field::Name), "text");
        assert_eq!(modo(Field::Search), "text");
    }

    #[test]
    fn toque_nos_campos_arma_o_teclado() {
        assert_eq!(
            campo_do_toque(&Action::WizFocus(Field::Name)),
            Some(Field::Name)
        );
        assert_eq!(campo_do_toque(&Action::Search), Some(Field::Search));
        assert_eq!(
            campo_do_toque(&Action::Ed(Ed::BfPaisesFocus)),
            Some(Field::BfPaises)
        );
        assert_eq!(campo_do_toque(&Action::WizSeed), None);
    }
}
