//! Editor de packs (épico 15): o estado da tela e as ações. Busca, edição e
//! validação são do motor ([`PackEditor`]); aqui só se escolhe o que pedir.

use uaifoot_engine::PackEditor;

use crate::{Game, Screen, career};

/// Linhas por página nas listas.
pub const PAGE: usize = 40;

#[derive(Default)]
pub struct EditorState {
    pub ed: Option<PackEditor>,
    /// Os packs de [`career::installed_packs`]; vazio = o de exemplo.
    pub packs: Vec<String>,
    /// Índice em `packs` do pack aberto.
    pub open: Option<usize>,
    /// 0 clubes, 1 jogadores, 2 competições.
    pub tab: u8,
    /// `id` do registro aberto no detalhe.
    pub sel: Option<String>,
    pub page: usize,
}

#[derive(Clone, Debug)]
pub enum Ed {
    /// Abre a tela e relista os packs.
    Start,
    Open(usize),
    Tab(u8),
    /// Abre o registro `id` na aba.
    Pick(u8, String),
    /// Página anterior (`-1`) ou seguinte (`1`).
    Page(i8),
}

impl Game {
    pub(crate) fn editor_act(&mut self, a: Ed) {
        let st = &mut self.editor;
        match a {
            Ed::Start => {
                st.packs = career::installed_packs();
                let first = st.ed.is_none();
                self.go(Screen::PackEditor);
                // um clique a menos: abre o de exemplo
                if first {
                    self.editor_act(Ed::Open(0));
                }
            }
            Ed::Open(i) => {
                let Some(name) = st.packs.get(i) else { return };
                let opened = career::read_pack(name)
                    .and_then(|b| PackEditor::open(&b).map_err(|e| e.to_string()));
                match opened {
                    Ok(ed) => {
                        *st = EditorState {
                            ed: Some(ed),
                            packs: std::mem::take(&mut st.packs),
                            open: Some(i),
                            ..EditorState::default()
                        };
                        self.ok("Pack aberto.");
                    }
                    // o pack aberto antes continua como estava
                    Err(e) => self.fail(format!("Pack recusado: {e}")),
                }
            }
            Ed::Tab(t) => {
                st.tab = t;
                st.sel = None;
                st.page = 0;
                self.filter.clear();
            }
            Ed::Pick(t, id) => {
                st.tab = t;
                st.sel = Some(id);
            }
            Ed::Page(d) => {
                st.page = st.page.saturating_add_signed(isize::from(d)).min(10_000);
            }
        }
    }
}
