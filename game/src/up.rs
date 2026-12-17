//! Frente UP (pos-jogo e temporada, 17/12/2026): o estado de tela e as acoes
//! das telas novas (premios, rankings, chaves do mata-mata, salas de trofeus).
//! Fica num modulo proprio para nao espalhar campos no `Game` nem variantes
//! no `Action`: um campo ([`Estado`]) e uma variante (`Action::Up`).

use crate::{Game, Screen};

/// `Game::expanded` do seletor de competição dos Prêmios (desenho
/// `fu2-premios-seletor`).
pub const ABRE_COMPETICAO: u32 = 3101;

/// O que as telas da UP lembram entre um redesenho e outro.
#[derive(Clone, Debug, Default)]
pub struct Estado {
    /// Item 19: a temporada escolhida na tela de premios; `None` = a mais
    /// recente com premio.
    pub ano: Option<u16>,
    /// Item 20: o pais escolhido; `None` = o do clube do usuario.
    pub pais: Option<u32>,
    /// Item 20: a competicao escolhida; `None` = a principal do usuario no
    /// pais, senao a primeira.
    pub comp: Option<u32>,
    /// Aba dos rankings: 0 CBF, 1 clubes no mundo, 2 ligas no mundo.
    pub ranking: u8,
    /// Celular (tela 282): a rodada da chave mostrada; `None` = a ultima aberta.
    pub rodada: Option<usize>,
    /// Tela 25: o banco aberto no pre-jogo (0 mandante, 1 visitante).
    pub banco: Option<usize>,
}

/// As acoes das telas da UP.
#[derive(Clone, Debug)]
pub enum Up {
    /// Troca a temporada e volta ao pais e a competicao padrao.
    Ano(u16),
    /// Escolhe o pais; a competicao volta ao padrao dele.
    Pais(u32),
    Comp(u32),
    Ranking(u8),
    Rodada(usize),
    /// Tela 25: escolhe a camisa da partida (`1..=3`); vai ao motor, que a
    /// guarda no dia aberto e a usa no ao vivo, no pós-jogo e no replay.
    Camisa(u8),
    /// Tela 25: abre ou fecha o banco de um lado.
    Banco(usize),
    /// Abre a tela de premios na temporada dada (fim de temporada).
    AbrirPremios(Option<u16>),
}

impl Game {
    /// Aplica uma acao da UP; só muda o estado da tela, menos a camisa, que
    /// vai ao motor.
    pub fn up_act(&mut self, a: Up) {
        match a {
            Up::Ano(ano) => {
                self.up.ano = Some(ano);
                self.up.comp = None;
            }
            Up::Pais(p) => {
                self.up.pais = Some(p);
                self.up.comp = None;
            }
            Up::Comp(c) => {
                self.up.comp = Some(c);
                // o seletor dos Prêmios fecha ao escolher
                self.expanded = None;
                self.filter.clear();
            }
            Up::Ranking(r) => self.up.ranking = r,
            Up::Rodada(r) => self.up.rodada = Some(r),
            Up::Camisa(number) => {
                let cmd = uaifoot_engine::dto::UserCommandDto::AoVivo {
                    command: uaifoot_engine::dto::LiveCommandDto::Camisa { number },
                };
                if let Some(Err(e)) = self.career.as_mut().map(|c| c.command(cmd)) {
                    self.fail(e);
                }
            }
            Up::Banco(l) => {
                self.up.banco = (self.up.banco != Some(l)).then_some(l);
            }
            Up::AbrirPremios(ano) => {
                self.up = Estado {
                    ano,
                    ranking: self.up.ranking,
                    ..Estado::default()
                };
                self.go(Screen::Premios);
            }
        }
    }
}
