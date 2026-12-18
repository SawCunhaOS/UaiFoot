//! O que so existe no navegador: saves no IndexedDB, baixar e escolher arquivos.
//!
//! IndexedDB e nao `localStorage`: um save tem de 0,4 a 1,5 MB e cresce com as
//! temporadas (NFR-4 aceita ate 50 MB), e o `localStorage` guarda ~5 MB de
//! texto por site.
//!
//! O IndexedDB e assincrono e o jogo le e grava no meio de um quadro. Por isso
//! a base inteira e copiada para a memoria na abertura e cada gravacao atualiza
//! a copia e manda a transacao em seguida.
// ponytail: gravacao em segundo plano: um erro (cota cheia) chega um quadro
// depois como aviso, e fechar a aba no mesmo instante perde esse save (o
// anterior fica inteiro). Se pesar, esperar a transacao antes de seguir.
// A copia em memoria custa o tamanho dos saves; trocar por leitura sob
// demanda quando houver muitos slots grandes.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::io;

use js_sys::{Array, Uint8Array};
use uaifoot_engine::storage::Storage;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{IdbDatabase, IdbTransactionMode};

const DB: &str = "uaifoot";
const STORE: &str = "saves";
/// Teto de um save escolhido no seletor (o mesmo dos saves).
const MAX_PICK_BYTES: f64 = 64.0 * 1024.0 * 1024.0;

thread_local! {
    /// nome -> (gravado em, segundos desde 1970; bytes)
    static CACHE: RefCell<BTreeMap<String, (u64, Vec<u8>)>> = RefCell::default();
    static DB_HANDLE: RefCell<Option<IdbDatabase>> = RefCell::default();
    static READY: Cell<bool> = const { Cell::new(false) };
    static PICKED: RefCell<Vec<(String, Vec<u8>)>> = RefCell::default();
    static ERRORS: RefCell<Vec<String>> = RefCell::default();
}

/// O motivo do navegador em texto: a `message` do `Error` (ou a string
/// lancada); o `Debug` do `JsValue` so quando nao ha nenhum dos dois.
fn js_err(e: JsValue) -> String {
    e.dyn_ref::<js_sys::Error>()
        .map(|x| String::from(x.message()))
        .or_else(|| e.as_string())
        .unwrap_or_else(|| format!("{e:?}"))
}

fn report(msg: String) {
    web_sys::console::error_1(&msg.clone().into());
    ERRORS.with(|e| e.borrow_mut().push(msg));
}

/// Callback de um disparo so (o wasm-bindgen solta depois da chamada).
fn once(f: impl FnOnce() + 'static) -> js_sys::Function {
    Closure::once_into_js(f).unchecked_into()
}

fn window() -> Result<web_sys::Window, String> {
    web_sys::window().ok_or_else(|| "sem window".to_owned())
}

/// Abre o banco e copia os saves para a memoria; [`take_ready`] avisa quando
/// terminou.
pub fn open() {
    if let Err(e) = try_open() {
        // story 21.4: o que chega ao jogador sai no idioma escolhido
        report(trf!("Os saves do navegador (IndexedDB) não abriram: {}", e));
        // segue sem saves gravados: o jogo ainda roda
        READY.set(true);
    }
}

fn try_open() -> Result<(), String> {
    let factory = window()?
        .indexed_db()
        .map_err(js_err)?
        .ok_or(tr!("o navegador não tem IndexedDB"))?;
    let req = factory.open_with_u32(DB, 1).map_err(js_err)?;
    let r = req.clone();
    req.set_onupgradeneeded(Some(&once(move || {
        if let Ok(db) = r.result().and_then(JsCast::dyn_into::<IdbDatabase>) {
            let _ = db.create_object_store(STORE);
        }
    })));
    let r = req.clone();
    req.set_onsuccess(Some(&once(move || {
        let loaded = r
            .result()
            .and_then(JsCast::dyn_into::<IdbDatabase>)
            .map_err(js_err)
            .and_then(load_all);
        if let Err(e) = loaded {
            report(trf!("Os saves do navegador (IndexedDB) não abriram: {}", e));
            READY.set(true);
        }
    })));
    req.set_onerror(Some(&once(|| {
        report(
            tr!("O navegador recusou abrir os saves (IndexedDB); o jogo segue sem eles.").into(),
        );
        READY.set(true);
    })));
    Ok(())
}

fn load_all(db: IdbDatabase) -> Result<(), String> {
    let tx = db.transaction_with_str(STORE).map_err(js_err)?;
    let store = tx.object_store(STORE).map_err(js_err)?;
    let keys = store.get_all_keys().map_err(js_err)?;
    let vals = store.get_all().map_err(js_err)?;
    tx.set_oncomplete(Some(&once(move || {
        let (Ok(keys), Ok(vals)) = (keys.result(), vals.result()) else {
            return READY.set(true);
        };
        let (keys, vals): (Array, Array) = (keys.unchecked_into(), vals.unchecked_into());
        CACHE.with(|c| {
            let mut c = c.borrow_mut();
            for i in 0..keys.length() {
                let Some(name) = keys.get(i).as_string() else {
                    continue;
                };
                let mut raw = Uint8Array::new(&vals.get(i)).to_vec();
                let Some(stamp) = raw.first_chunk::<8>() else {
                    continue;
                };
                let stamp = u64::from_le_bytes(*stamp);
                // tira o carimbo no lugar: um pack de 40 MB nao ganha 2a copia
                raw.drain(..8);
                c.insert(name, (stamp, raw));
            }
            bevy::log::info!("IndexedDB: {} arquivo(s) de save", c.len());
        });
        READY.set(true);
    })));
    // leitura abortada: segue sem saves, com o mesmo aviso de quando o banco
    // nao abre (a rodada nao cria texto novo)
    tx.set_onabort(Some(&once(|| {
        report(
            tr!("O navegador recusou abrir os saves (IndexedDB); o jogo segue sem eles.").into(),
        );
        READY.set(true);
    })));
    DB_HANDLE.with(|h| *h.borrow_mut() = Some(db));
    Ok(())
}

/// `true` uma vez, quando a copia dos saves acabou de chegar.
pub fn take_ready() -> bool {
    thread_local!(static SEEN: Cell<bool> = const { Cell::new(false) });
    READY.get() && !SEEN.replace(true)
}

/// Arquivos escolhidos no seletor desde a ultima chamada.
pub fn take_picked() -> Vec<(String, Vec<u8>)> {
    PICKED.with(|p| std::mem::take(&mut *p.borrow_mut()))
}

/// Erros das gravacoes em segundo plano desde a ultima chamada.
pub fn take_errors() -> Vec<String> {
    ERRORS.with(|e| std::mem::take(&mut *e.borrow_mut()))
}

/// Manda a mudanca para o IndexedDB (`None` apaga).
fn persist(name: &str, value: Option<&[u8]>) -> io::Result<()> {
    let fail = |e: String| io::Error::other(e);
    DB_HANDLE.with(|h| {
        let h = h.borrow();
        let db = h
            .as_ref()
            .ok_or_else(|| fail(tr!("os saves ainda estão abrindo").into()))?;
        let tx = db
            .transaction_with_str_and_mode(STORE, IdbTransactionMode::Readwrite)
            .map_err(|e| fail(js_err(e)))?;
        let store = tx.object_store(STORE).map_err(|e| fail(js_err(e)))?;
        let key = JsValue::from_str(name);
        match value {
            Some(v) => store.put_with_key(&Uint8Array::from(v), &key),
            None => store.delete(&key),
        }
        .map_err(|e| fail(js_err(e)))?;
        // um erro vira `abort` em seguida (e a cota cheia so chega como
        // `abort`): os dois avisam, mas a mensagem sai uma vez so
        let msg = std::rc::Rc::new(Cell::new(Some(trf!(
            "Não deu para gravar {} no navegador (espaço cheio?)",
            name
        ))));
        let m = msg.clone();
        tx.set_onerror(Some(&once(move || m.take().map_or((), report))));
        tx.set_onabort(Some(&once(move || msg.take().map_or((), report))));
        Ok(())
    })
}

fn now() -> u64 {
    (js_sys::Date::now() / 1000.0) as u64
}

/// Os saves no IndexedDB do site.
pub struct IdbStorage;

impl Storage for IdbStorage {
    fn read(&self, name: &str, max: u64) -> io::Result<Vec<u8>> {
        CACHE.with(|c| match c.borrow().get(name) {
            Some((_, b)) if b.len() as u64 > max => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                trf!("arquivo grande demais ({} bytes)", b.len()),
            )),
            // ponytail: a trait devolve `Vec`, entao cada leitura copia; quem le
            // o pack solta a copia logo depois (o assistente ao comecar a
            // carreira). Os PNGs ja leem so o pedaco (`read_at`); ler o pack
            // sem copiar pede `Storage` com fatia emprestada ou `Rc<[u8]>`.
            Some((_, b)) => Ok(b.clone()),
            None => Err(io::ErrorKind::NotFound.into()),
        })
    }

    fn write(&self, name: &str, bytes: &[u8]) -> io::Result<()> {
        let stamp = now();
        let mut raw = stamp.to_le_bytes().to_vec();
        raw.extend_from_slice(bytes);
        persist(name, Some(&raw))?;
        // o cache fica com o mesmo buffer, sem o carimbo: uma copia a menos
        // no pico (o pack importado tem dezenas de MB)
        raw.drain(..8);
        CACHE.with(|c| c.borrow_mut().insert(name.to_owned(), (stamp, raw)));
        Ok(())
    }

    fn remove(&self, name: &str) -> io::Result<()> {
        let had = CACHE.with(|c| c.borrow_mut().remove(name).is_some());
        if !had {
            return Err(io::ErrorKind::NotFound.into());
        }
        persist(name, None)
    }

    fn list(&self) -> Vec<(String, u64)> {
        CACHE.with(|c| {
            c.borrow()
                .iter()
                .map(|(n, (t, _))| (n.clone(), *t))
                .collect()
        })
    }

    fn exists(&self, name: &str) -> bool {
        CACHE.with(|c| c.borrow().contains_key(name))
    }

    fn len(&self, name: &str) -> io::Result<u64> {
        CACHE.with(|c| match c.borrow().get(name) {
            Some((_, b)) => Ok(b.len() as u64),
            None => Err(io::ErrorKind::NotFound.into()),
        })
    }

    /// So o pedaco, sem copiar o arquivo inteiro como o `read` (os PNGs do
    /// pack sob demanda, fase 0d).
    fn read_at(&self, name: &str, pos: u64, buf: &mut [u8]) -> io::Result<()> {
        CACHE.with(|c| match c.borrow().get(name) {
            Some((_, b)) => {
                buf.copy_from_slice(uaifoot_engine::storage::slice_at(b, pos, buf.len())?);
                Ok(())
            }
            None => Err(io::ErrorKind::NotFound.into()),
        })
    }
}

fn document() -> Result<web_sys::Document, String> {
    window()?
        .document()
        .ok_or_else(|| "sem document".to_owned())
}

/// Baixa `bytes` como o arquivo `name`.
pub fn download(name: &str, bytes: &[u8]) -> Result<(), String> {
    let parts = Array::of1(&Uint8Array::from(bytes));
    let blob = web_sys::Blob::new_with_u8_array_sequence(&parts).map_err(js_err)?;
    let url = web_sys::Url::create_object_url_with_blob(&blob).map_err(js_err)?;
    let a: web_sys::HtmlAnchorElement = document()?
        .create_element("a")
        .map_err(js_err)?
        .unchecked_into();
    a.set_href(&url);
    a.set_download(name);
    a.click();
    // o navegador ainda le o blob depois do clique: solta a URL mais tarde
    let _ = window()?.set_timeout_with_callback_and_timeout_and_arguments_0(
        &once(move || {
            let _ = web_sys::Url::revoke_object_url(&url);
        }),
        10_000,
    );
    Ok(())
}

/// Abre o seletor de saves e packs; o que for escolhido sai em [`take_picked`].
pub fn pick_files() -> Result<(), String> {
    pick(".uaifoot,.uaipack", true)
}

/// Abre o seletor de arquivos com o filtro `accept` (FU3: tambem as taticas,
/// `.uaitactic.json`); o que for escolhido sai em [`take_picked`].
pub fn pick(accept: &str, multiple: bool) -> Result<(), String> {
    let input: web_sys::HtmlInputElement = document()?
        .create_element("input")
        .map_err(js_err)?
        .unchecked_into();
    input.set_type("file");
    input.set_accept(accept);
    input.set_multiple(multiple);
    let inp = input.clone();
    input.set_onchange(Some(&once(move || {
        let Some(files) = inp.files() else { return };
        for i in 0..files.length() {
            let Some(f) = files.get(i) else { continue };
            let name = f.name();
            // um pack tem o teto do pack (o full do Brasfoot tem 370 MB e
            // cabe no teto de 2 GB da web); um save, o dos saves
            let max = if name.ends_with(".uaipack") {
                uaifoot_engine::MAX_PACK_BYTES as f64
            } else {
                MAX_PICK_BYTES
            };
            if f.size() > max {
                report(trf!("{}: arquivo grande demais", name));
                continue;
            }
            wasm_bindgen_futures::spawn_local(async move {
                match wasm_bindgen_futures::JsFuture::from(f.array_buffer()).await {
                    Ok(buf) => PICKED.with(|p| {
                        p.borrow_mut().push((name, Uint8Array::new(&buf).to_vec()));
                    }),
                    Err(e) => report(format!("{name}: {}", js_err(e))),
                }
            });
        }
    })));
    input.click();
    Ok(())
}

/// `true` uma vez, quando o service worker de uma versao nova ficou pronto
/// (`window.uaifootNovaVersao`, posto pelo `main.js`).
pub fn take_nova_versao() -> bool {
    thread_local!(static SEEN: Cell<bool> = const { Cell::new(false) });
    let Some(w) = web_sys::window() else {
        return false;
    };
    let nova = js_sys::Reflect::get(&w, &"uaifootNovaVersao".into()).is_ok_and(|v| v.is_truthy());
    nova && !SEEN.replace(true)
}

/// O jogador confirmou: ativa a versao nova e recarrega (`main.js`).
pub fn recarregar() {
    let f = web_sys::window()
        .and_then(|w| js_sys::Reflect::get(&w, &"uaifootRecarregar".into()).ok())
        .and_then(|f| f.dyn_into::<js_sys::Function>().ok());
    if let Some(f) = f {
        let _ = f.call0(&JsValue::NULL);
    }
}

/// Teclado virtual do celular: a fila do `main.js` (`window.uaifootTeclas`)
/// em teclas para o `type_text`. Cada item é a edição do `<input>` escondido,
/// `[antes, depois]`, ou o nome de uma tecla do `keydown` (Enter, Esc, Tab).
pub fn teclas() -> Vec<bevy::input::keyboard::Key> {
    let Some(w) = web_sys::window() else {
        return Vec::new();
    };
    let Ok(fila) = js_sys::Reflect::get(&w, &"uaifootTeclas".into()) else {
        return Vec::new();
    };
    let Ok(fila) = fila.dyn_into::<Array>() else {
        return Vec::new();
    };
    if fila.length() == 0 {
        return Vec::new();
    }
    // troca a fila por uma vazia: o main.js sempre empurra em
    // `window.uaifootTeclas`, e o wasm roda na mesma thread
    let _ = js_sys::Reflect::set(&w, &"uaifootTeclas".into(), &Array::new());
    let mut teclas = Vec::new();
    for item in fila.iter() {
        if let Some(nome) = item.as_string() {
            teclas.extend(crate::teclado::tecla_nomeada(&nome));
        } else if let Ok(par) = item.dyn_into::<Array>() {
            let (Some(antes), Some(depois)) = (par.get(0).as_string(), par.get(1).as_string())
            else {
                continue;
            };
            teclas.extend(crate::teclado::teclas_da_edicao(&antes, &depois));
        }
    }
    teclas
}

thread_local! {
    /// O toque apertou um campo de texto e o `main.js` foi avisado.
    static ARMADO: Cell<bool> = const { Cell::new(false) };
}

/// O dedo apertou um campo de texto: o `touchend` do `main.js` foca o input
/// já no gesto, com este `inputmode` (o iOS só abre o teclado assim).
pub fn armar_teclado(modo: &str) {
    if let Some(w) = web_sys::window() {
        ARMADO.set(true);
        let _ = js_sys::Reflect::set(&w, &"uaifootTecladoArmado".into(), &modo.into());
    }
}

/// Desfaz o [`armar_teclado`]; `true` se estava armado.
pub fn desarmar_teclado() -> bool {
    if !ARMADO.replace(false) {
        return false;
    }
    if let Some(w) = web_sys::window() {
        let _ = js_sys::Reflect::set(&w, &"uaifootTecladoArmado".into(), &JsValue::NULL);
    }
    true
}

/// Avisa o `main.js` (`window.uaifootTeclado`) do campo focado: o
/// `inputmode` dele, ou `None` para fechar o teclado.
pub fn teclado(modo: Option<&str>) {
    let f = web_sys::window()
        .and_then(|w| js_sys::Reflect::get(&w, &"uaifootTeclado".into()).ok())
        .and_then(|f| f.dyn_into::<js_sys::Function>().ok());
    if let Some(f) = f {
        let modo = modo.map_or(JsValue::NULL, JsValue::from);
        let _ = f.call1(&JsValue::NULL, &modo);
    }
}
