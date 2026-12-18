//! Tela 83 (frente 14B): os atalhos de teclado remapeáveis. As teclas
//! trocadas ficam no aparelho (`atalhos.txt`, ao lado do `prefs.txt` e do
//! `tabelas.txt`), nunca no save, e valem na hora: as telas leem a tecla de
//! cada atalho por [`tecla`] e [`rotulo`] ao serem montadas.
//!
//! Espaço, Esc e Tab são fixos (o jogo depende deles). Uma tecla nova que
//! já é de outro atalho do mesmo escopo vira um conflito avisado, com
//! "Trocar os dois" (cada um fica com a tecla do outro) ou "Cancelar".

use std::collections::BTreeMap;

use bevy::prelude::KeyCode;

/// O grupo da tela 83 (a coluna e o título).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grupo {
    Telas,
    Acoes,
    AoVivo,
}

/// Um atalho: a chave no `atalhos.txt`, o grupo, o nome (chave do
/// catálogo, traduzida no uso), as teclas padrão e se é fixo.
pub struct Def {
    pub id: &'static str,
    pub grupo: Grupo,
    pub nome: &'static str,
    /// Postura (5) e velocidade (3) trocam as teclas juntas, em ordem.
    pub padrao: &'static [KeyCode],
    pub fixa: bool,
}

const fn def(
    id: &'static str,
    grupo: Grupo,
    nome: &'static str,
    padrao: &'static [KeyCode],
) -> Def {
    Def {
        id,
        grupo,
        nome,
        padrao,
        fixa: false,
    }
}

const fn fixa(
    id: &'static str,
    grupo: Grupo,
    nome: &'static str,
    padrao: &'static [KeyCode],
) -> Def {
    Def {
        fixa: true,
        ..def(id, grupo, nome, padrao)
    }
}

use Grupo::{Acoes, AoVivo, Telas};
use KeyCode as K;

/// Os atalhos da tela 83, na ordem da tela (as telas na ordem do menu).
pub const DEFS: &[Def] = &[
    def("inicio", Telas, k!("Início"), &[K::KeyH]),
    def("caixa", Telas, k!("Caixa de entrada"), &[K::KeyI]),
    def("calendario", Telas, k!("Calendário"), &[K::KeyC]),
    def("elenco", Telas, k!("Elenco"), &[K::KeyE]),
    def("tatica", Telas, k!("Tática"), &[K::KeyA]),
    def("partidas", Telas, k!("Partidas"), &[K::KeyP]),
    def("treinos", Telas, k!("Treinos & Base"), &[K::KeyR]),
    def("financas", Telas, k!("Finanças"), &[K::KeyF]),
    def("meu_clube", Telas, k!("Meu clube"), &[K::KeyM]),
    def("contratacoes", Telas, k!("Contratações"), &[K::KeyJ]),
    def("clubes", Telas, k!("Clubes"), &[K::KeyB]),
    def("feed", Telas, k!("Feed"), &[K::KeyN]),
    def("competicoes", Telas, k!("Competições"), &[K::KeyT]),
    def("tecnicos", Telas, k!("Técnicos"), &[K::KeyO]),
    def("selecao", Telas, k!("Seleção"), &[K::KeyL]),
    def("carreira", Telas, k!("Carreira"), &[K::KeyK]),
    def("saves", Telas, k!("Saves"), &[K::KeyV]),
    def("config", Telas, k!("Configurações"), &[K::KeyG]),
    fixa(
        "avancar",
        Acoes,
        k!("Avançar · botão principal"),
        &[K::Space],
    ),
    fixa("voltar", Acoes, k!("Voltar ou fechar"), &[K::Escape]),
    def("dia", Acoes, k!("+1 dia"), &[K::KeyD]),
    def("salvar", Acoes, k!("Salvar"), &[K::F5]),
    // com Ctrl: a letra sozinha nao conflita com as das telas
    def("buscar", Acoes, k!("Buscar"), &[K::KeyK]),
    def(
        "postura",
        AoVivo,
        k!("Postura"),
        &[K::KeyQ, K::KeyW, K::KeyE, K::KeyR, K::KeyY],
    ),
    def(
        "velocidade",
        AoVivo,
        k!("Velocidade"),
        &[K::Digit1, K::Digit2, K::Digit3],
    ),
    def("substituir", AoVivo, k!("Substituir"), &[K::KeyT]),
    fixa("avisos", AoVivo, k!("Fila de avisos"), &[K::Tab]),
];

/// As teclas que um atalho pode receber: letras, números e F1 a F12, com o
/// rótulo gravado no arquivo e mostrado na tela.
const LIVRES: [(KeyCode, &str); 48] = [
    (K::KeyA, "A"),
    (K::KeyB, "B"),
    (K::KeyC, "C"),
    (K::KeyD, "D"),
    (K::KeyE, "E"),
    (K::KeyF, "F"),
    (K::KeyG, "G"),
    (K::KeyH, "H"),
    (K::KeyI, "I"),
    (K::KeyJ, "J"),
    (K::KeyK, "K"),
    (K::KeyL, "L"),
    (K::KeyM, "M"),
    (K::KeyN, "N"),
    (K::KeyO, "O"),
    (K::KeyP, "P"),
    (K::KeyQ, "Q"),
    (K::KeyR, "R"),
    (K::KeyS, "S"),
    (K::KeyT, "T"),
    (K::KeyU, "U"),
    (K::KeyV, "V"),
    (K::KeyW, "W"),
    (K::KeyX, "X"),
    (K::KeyY, "Y"),
    (K::KeyZ, "Z"),
    (K::Digit1, "1"),
    (K::Digit2, "2"),
    (K::Digit3, "3"),
    (K::Digit4, "4"),
    (K::Digit5, "5"),
    (K::Digit6, "6"),
    (K::Digit7, "7"),
    (K::Digit8, "8"),
    (K::Digit9, "9"),
    (K::Digit0, "0"),
    (K::F1, "F1"),
    (K::F2, "F2"),
    (K::F3, "F3"),
    (K::F4, "F4"),
    (K::F5, "F5"),
    (K::F6, "F6"),
    (K::F7, "F7"),
    (K::F8, "F8"),
    (K::F9, "F9"),
    (K::F10, "F10"),
    (K::F11, "F11"),
    (K::F12, "F12"),
];

/// O rótulo de uma tecla ("M", "1", "F5", "Espaço"), estático para ir
/// direto na dica dos botões.
pub fn nome_estatico(k: KeyCode) -> &'static str {
    match k {
        K::Space => tr!("Espaço"),
        K::Escape => tr!("Esc"),
        K::Tab => "Tab",
        _ => LIVRES.iter().find(|(x, _)| *x == k).map_or("?", |(_, n)| n),
    }
}

/// [`nome_estatico`] como `String`.
pub fn nome_da_tecla(k: KeyCode) -> String {
    nome_estatico(k).to_owned()
}

/// A tecla pode ser de um atalho (letra, número ou F1 a F12).
pub fn livre(k: KeyCode) -> bool {
    LIVRES.iter().any(|(x, _)| *x == k)
}

fn de_nome(n: &str) -> Option<KeyCode> {
    LIVRES.iter().find(|(_, x)| *x == n).map(|(k, _)| *k)
}

pub fn def_de(id: &str) -> Option<&'static Def> {
    DEFS.iter().find(|d| d.id == id)
}

/// O escopo em que duas teclas iguais conflitam: as telas e as ações valem
/// juntas fora da partida; o ao vivo tem as dele; o Buscar vai com Ctrl.
fn escopo(d: &Def) -> u8 {
    match (d.grupo, d.id) {
        (_, "buscar") => 2,
        (AoVivo, _) => 1,
        _ => 0,
    }
}

/// As teclas que o escopo usa fora da tela 83 e que nenhum atalho pode
/// tomar: no ao vivo, F (formações) e S (pular); com Ctrl, Q (sair).
fn reservadas(escopo: u8) -> &'static [KeyCode] {
    match escopo {
        1 => &[K::KeyF, K::KeyS],
        2 => &[K::KeyQ],
        _ => &[],
    }
}

/// As teclas trocadas pelo jogador (o que não está aqui fica no padrão).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mapa {
    pub trocadas: BTreeMap<&'static str, Vec<KeyCode>>,
}

/// Por que a tecla nova não entra direto.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Conflito {
    /// A tecla é fixa no escopo (F e S no ao vivo, Ctrl+Q).
    Fixa(KeyCode),
    /// A tecla já é do atalho `outro`.
    Com { outro: &'static str, tecla: KeyCode },
    /// A mesma tecla duas vezes na postura ou na velocidade.
    Repetida(KeyCode),
}

impl Mapa {
    /// As teclas do atalho `id` (as trocadas ou as padrão).
    pub fn teclas(&self, id: &str) -> Vec<KeyCode> {
        self.trocadas
            .get(id)
            .cloned()
            .or_else(|| def_de(id).map(|d| d.padrao.to_vec()))
            .unwrap_or_default()
    }

    /// O rótulo das teclas de `id`: "M", "Q W E R Y", "Ctrl+K".
    pub fn rotulo(&self, id: &str) -> String {
        let nomes: Vec<String> = self.teclas(id).into_iter().map(nome_da_tecla).collect();
        let r = nomes.join(" ");
        if id == "buscar" {
            format!("Ctrl+{r}")
        } else {
            r
        }
    }

    /// O primeiro conflito das teclas `novas` para o atalho `id`.
    pub fn conflito(&self, id: &str, novas: &[KeyCode]) -> Option<Conflito> {
        let d = def_de(id)?;
        let esc = escopo(d);
        for (i, k) in novas.iter().enumerate() {
            if novas[..i].contains(k) {
                return Some(Conflito::Repetida(*k));
            }
            if reservadas(esc).contains(k) {
                return Some(Conflito::Fixa(*k));
            }
        }
        DEFS.iter()
            .filter(|o| o.id != id && escopo(o) == esc)
            .find_map(|o| {
                let delas = self.teclas(o.id);
                novas
                    .iter()
                    .find(|k| delas.contains(k))
                    .map(|&tecla| Conflito::Com { outro: o.id, tecla })
            })
    }

    /// Grava as teclas de `id` (no padrão, o atalho sai do arquivo).
    pub fn trocar(&mut self, id: &str, novas: Vec<KeyCode>) {
        let Some(d) = def_de(id) else { return };
        if d.fixa || novas.len() != d.padrao.len() {
            return;
        }
        if novas == d.padrao {
            self.trocadas.remove(d.id);
        } else {
            self.trocadas.insert(d.id, novas);
        }
    }

    /// "Trocar os dois": `id` fica com `novas` e `outro` recebe, no lugar de
    /// cada tecla tomada, uma das que `id` larga. `false` (nada muda) se
    /// `id` não larga teclas bastantes.
    pub fn trocar_os_dois(&mut self, id: &str, novas: Vec<KeyCode>, outro: &str) -> bool {
        let velhas = self.teclas(id);
        let mut soltas = velhas.iter().filter(|k| !novas.contains(k)).copied();
        let mut dele = self.teclas(outro);
        for k in &mut dele {
            if novas.contains(k) {
                match soltas.next() {
                    Some(s) => *k = s,
                    None => return false,
                }
            }
        }
        self.trocar(outro, dele);
        self.trocar(id, novas);
        true
    }

    /// Uma linha `id=Q,W,E,R,Y` por atalho trocado.
    pub fn texto(&self) -> String {
        self.trocadas
            .iter()
            .map(|(id, ks)| {
                let nomes: Vec<String> = ks.iter().map(|k| nome_da_tecla(*k)).collect();
                format!("{id}={}\n", nomes.join(","))
            })
            .collect()
    }

    /// O contrário de [`Mapa::texto`]; linha estragada (atalho que não
    /// existe, tecla fora da lista, número errado de teclas) fica no padrão.
    pub fn parse(text: &str) -> Self {
        let mut m = Self::default();
        for (k, v) in text.lines().filter_map(|l| l.split_once('=')) {
            let Some(d) = def_de(k.trim()) else { continue };
            let ks: Option<Vec<KeyCode>> = v.split(',').map(|n| de_nome(n.trim())).collect();
            if let Some(ks) = ks {
                m.trocar(d.id, ks);
            }
        }
        m
    }
}

const ARQUIVO: &str = "atalhos.txt";

/// Lê o `atalhos.txt` do aparelho e o põe em vigor (nos testes, nada vai
/// ao disco: cada jornada começa no padrão).
pub fn carregar() {
    if cfg!(test) {
        return;
    }
    let m = crate::career::store()
        .read(ARQUIVO, 1 << 12)
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .map_or_else(Mapa::default, |t| Mapa::parse(&t));
    usar(m);
}

/// Grava o mapa em vigor no aparelho.
pub fn gravar() -> Result<(), String> {
    if cfg!(test) {
        return Ok(());
    }
    let t = ler(Mapa::texto);
    crate::career::store()
        .write(ARQUIVO, t.as_bytes())
        .map_err(crate::erros::mensagem)
}

// o mapa em vigor e global, como o tema e a fonte da `ui`: as telas leem a
// tecla de cada atalho ao serem montadas, sem receber o `Game`
#[cfg(not(test))]
static MAPA: std::sync::RwLock<Mapa> = std::sync::RwLock::new(Mapa {
    trocadas: BTreeMap::new(),
});

// nos testes, de cada thread: uma jornada que troca teclas nao muda as das
// outras (como o idioma em `i18n`)
#[cfg(test)]
thread_local! {
    static MAPA: std::cell::RefCell<Mapa> = const {
        std::cell::RefCell::new(Mapa { trocadas: BTreeMap::new() })
    };
}

/// `f` sobre o mapa em vigor.
pub fn ler<R>(f: impl FnOnce(&Mapa) -> R) -> R {
    #[cfg(not(test))]
    {
        let m = MAPA
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        f(&m)
    }
    #[cfg(test)]
    {
        MAPA.with(|m| f(&m.borrow()))
    }
}

/// Põe `m` em vigor.
pub fn usar(m: Mapa) {
    #[cfg(not(test))]
    {
        *MAPA
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = m;
    }
    #[cfg(test)]
    {
        MAPA.with(|x| *x.borrow_mut() = m);
    }
}

/// A (primeira) tecla do atalho `id` em vigor.
pub fn tecla(id: &str) -> KeyCode {
    ler(|m| m.teclas(id).first().copied().unwrap_or(KeyCode::Abort))
}

/// A tecla do atalho `id` em vigor com o rótulo, para a dica do botão.
pub fn par(id: &str) -> (KeyCode, &'static str) {
    let k = tecla(id);
    (k, nome_estatico(k))
}

/// As teclas do atalho `id` em vigor (postura e velocidade têm várias).
pub fn teclas(id: &str) -> Vec<KeyCode> {
    ler(|m| m.teclas(id))
}

/// O rótulo do atalho `id` em vigor: "M", "Q W E R Y", "Ctrl+K".
pub fn rotulo(id: &str) -> String {
    ler(|m| m.rotulo(id))
}

/// O que a tela 83 lembra entre um redesenho e outro.
#[derive(Clone, Debug, Default)]
pub struct Estado {
    /// "Aperte a nova tecla…": o atalho e as teclas já apertadas.
    pub captura: Option<(&'static str, Vec<KeyCode>)>,
    /// O conflito avisado, à espera de "Trocar os dois" ou "Cancelar".
    pub conflito: Option<Pendente>,
}

/// Um conflito à espera da decisão do jogador.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pendente {
    pub id: &'static str,
    pub novas: Vec<KeyCode>,
    pub outro: &'static str,
    pub tecla: KeyCode,
}

/// As ações da tela 83.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Acao {
    /// "Trocar": espera a nova tecla do atalho.
    Trocar(&'static str),
    /// "Trocar os dois" do conflito avisado.
    TrocarOsDois,
    /// "Cancelar" do conflito, ou o Esc na captura.
    Cancelar,
    /// "Restaurar padrões".
    Restaurar,
}

/// O nome traduzido do atalho `id`.
pub fn nome(id: &str) -> &'static str {
    def_de(id).map_or("", |d| crate::i18n::t(d.nome))
}

impl crate::Game {
    /// As ações da tela 83.
    pub(crate) fn atalho_act(&mut self, a: Acao) {
        match a {
            Acao::Trocar(id) => {
                self.atalhos.conflito = None;
                self.atalhos.captura = Some((id, Vec::new()));
            }
            Acao::Cancelar => {
                self.atalhos.captura = None;
                self.atalhos.conflito = None;
            }
            Acao::TrocarOsDois => {
                let Some(p) = self.atalhos.conflito.take() else {
                    return;
                };
                let mut m = ler(Mapa::clone);
                if m.trocar_os_dois(p.id, p.novas, p.outro) {
                    usar(m);
                    self.atalhos_gravados();
                }
            }
            Acao::Restaurar => {
                self.atalhos = Estado::default();
                usar(Mapa::default());
                self.atalhos_gravados();
            }
        }
    }

    /// A tecla apertada durante a captura (o Esc cancela). Com todas as
    /// teclas do atalho, grava ou avisa o conflito.
    pub(crate) fn atalho_tecla(&mut self, k: KeyCode) {
        let Some((id, mut ks)) = self.atalhos.captura.take() else {
            return;
        };
        self.dirty = true;
        if k == KeyCode::Escape {
            return;
        }
        if !livre(k) {
            // tecla que nao pode (setas, Enter...): segue esperando
            self.atalhos.captura = Some((id, ks));
            return;
        }
        ks.push(k);
        let precisa = def_de(id).map_or(1, |d| d.padrao.len());
        if ks.len() < precisa {
            self.atalhos.captura = Some((id, ks));
            return;
        }
        let mut m = ler(Mapa::clone);
        match m.conflito(id, &ks) {
            None => {
                m.trocar(id, ks);
                usar(m);
                self.atalhos_gravados();
            }
            Some(Conflito::Com { outro, tecla }) => {
                self.atalhos.conflito = Some(Pendente {
                    id,
                    novas: ks,
                    outro,
                    tecla,
                });
            }
            Some(Conflito::Fixa(t)) => {
                self.toast = Some((
                    trf!("{} é fixa nesse lugar do jogo.", nome_da_tecla(t)),
                    crate::TOAST_SECS,
                ));
            }
            Some(Conflito::Repetida(t)) => {
                self.toast = Some((
                    trf!("{} apareceu duas vezes.", nome_da_tecla(t)),
                    crate::TOAST_SECS,
                ));
            }
        }
    }

    /// Grava o `atalhos.txt` depois de uma troca; a falha vira aviso.
    fn atalhos_gravados(&mut self) {
        self.dirty = true;
        if let Err(e) = gravar() {
            self.toast = Some((e, f32::INFINITY));
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn mapa_volta_igual_do_arquivo() {
        let mut m = Mapa::default();
        m.trocar("contratacoes", vec![K::KeyX]);
        m.trocar(
            "postura",
            vec![K::Digit1, K::Digit2, K::Digit3, K::Digit4, K::Digit5],
        );
        m.trocar("salvar", vec![K::F9]);
        assert_eq!(Mapa::parse(&m.texto()), m);
        // linha estragada fica no padrao
        let ruim = Mapa::parse("elenco=?\npostura=Q\nnada=X\n");
        assert_eq!(ruim, Mapa::default());
    }

    #[test]
    fn trocar_os_dois_troca_as_teclas() {
        let mut m = Mapa::default();
        assert_eq!(
            m.conflito("contratacoes", &[K::KeyM]),
            Some(Conflito::Com {
                outro: "meu_clube",
                tecla: K::KeyM
            })
        );
        assert!(m.trocar_os_dois("contratacoes", vec![K::KeyM], "meu_clube"));
        assert_eq!(m.teclas("contratacoes"), [K::KeyM]);
        assert_eq!(m.teclas("meu_clube"), [K::KeyJ]);
        // ao vivo e telas nao conflitam; F e S sao fixas no ao vivo
        assert_eq!(m.conflito("substituir", &[K::KeyH]), None);
        assert_eq!(
            m.conflito("substituir", &[K::KeyS]),
            Some(Conflito::Fixa(K::KeyS))
        );
    }
}
