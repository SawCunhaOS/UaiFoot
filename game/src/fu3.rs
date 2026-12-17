//! Frente FU3 (13ª rodada, frente única de UI): o estado e as ações das
//! telas desta frente (colunas e filtros salvos, Estaduais, amistosos), num
//! módulo próprio como os da UP e da UM: um campo no `Game` ([`Estado`]) e
//! uma variante no `Action` (`Action::Fu3`).

use crate::career::Tabela;
use crate::{Game, Screen};

/// O que as telas da FU3 lembram entre um redesenho e outro.
#[derive(Clone, Debug, Default)]
pub struct Estado {
    /// Story 8.1: a escolha de colunas da tabela aberta.
    pub colunas: bool,
}

/// As ações da FU3.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Acao {
    /// Story 8.1: abre ou fecha a escolha de colunas.
    Colunas,
    /// Story 8.1: mostra ou esconde a coluna (pela chave de ordenação).
    Coluna(u8),
    /// Story 8.1: volta a tabela da tela ao padrão (ordem, filtro, colunas).
    Restaurar,
}

/// O nome de uma tela nas preferências das tabelas.
pub fn chave(s: Screen) -> String {
    format!("{s:?}")
}

/// As telas de tabela cujas escolhas ficam guardadas; as dos passos de um
/// fluxo (o filtro de países do Novo jogo) começam sempre limpas.
pub fn guarda(s: Screen) -> bool {
    matches!(
        s,
        Screen::Squad
            | Screen::Clubs
            | Screen::Table
            | Screen::Coaches
            | Screen::Contratacoes
            | Screen::National
    )
}

pub fn act(g: &mut Game, a: Acao) {
    match a {
        Acao::Colunas => g.fu3.colunas = !g.fu3.colunas,
        Acao::Coluna(c) => {
            let mut t = g.tabela_atual();
            if let Some(i) = t.ocultas.iter().position(|x| *x == c) {
                t.ocultas.remove(i);
            } else {
                t.ocultas.push(c);
                t.ocultas.sort_unstable();
                // a coluna escondida nao segue ordenando
                if t.sort.is_some_and(|s| s.0 == c) {
                    t.sort = None;
                }
            }
            g.sort = t.sort;
            g.guardar_tabela(t);
        }
        Acao::Restaurar => {
            g.sort = None;
            g.filter.clear();
            g.guardar_tabela(Tabela::default());
        }
    }
}

impl Game {
    /// Story 8.1: as escolhas da tabela da tela aberta, com a ordem e o
    /// filtro de agora.
    pub fn tabela_atual(&self) -> Tabela {
        Tabela {
            sort: self.sort,
            filtro: self.filter.clone(),
            ..self.tabelas.de(&chave(self.screen))
        }
    }

    /// Story 8.1: as colunas escondidas da tela aberta.
    pub fn ocultas(&self) -> Vec<u8> {
        self.tabelas.de(&chave(self.screen)).ocultas
    }

    /// Guarda as escolhas da tela aberta e grava, se mudaram. Erro de disco
    /// nao interrompe o jogo: a escolha vale na sessao e o aviso aparece.
    pub fn guardar_tabela(&mut self, t: Tabela) {
        let tela = chave(self.screen);
        if self.tabelas.guardar(&tela, t)
            && let Err(e) = self.tabelas.save()
        {
            self.fail(e);
        }
    }

    /// Ao sair da tela: o filtro e a ordem dela ficam para a proxima vez.
    pub fn guardar_ao_sair(&mut self) {
        if !guarda(self.screen) {
            return;
        }
        let t = self.tabela_atual();
        self.guardar_tabela(t);
    }
}
