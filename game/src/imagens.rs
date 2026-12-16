//! Fase 0d (principio de memoria, `Docs/pendencias.md` 5.2): escudos e
//! camisas do pack sob demanda. Antes, abrir o save lia o pack inteiro (367 MB
//! no `brasfoot-full-assets`), desempacotava e decodificava as imagens de
//! todos os clubes. Agora: o indice do pack e montado uma vez por save; o
//! redesenho pede o clube que aparece na tela, que e lido e decodificado
//! depois dele (o escudo pelas cores fica no lugar ate o proximo quadro); o
//! cache tem teto e solta o que saiu da tela ao trocar de tela ou de save.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

use bevy::prelude::*;

use crate::Screen;
use crate::career::{Career, PackPngs};

/// Clubes com imagens decodificadas ao mesmo tempo: uma tela cheia tem umas
/// 40 (a tabela da liga); cada clube sao ate 4 imagens de ~15 KB em RGBA.
const LIMITE: usize = 200;

/// As imagens de um clube; vazio quando o PNG nao decodifica (nao e pedido
/// de novo a cada quadro).
struct Entrada {
    escudo: Option<Handle<Image>>,
    camisas: Vec<Handle<Image>>,
    /// Redesenho em que apareceu por ultimo (o LRU).
    uso: u64,
}

/// O que o redesenho (que so tem `&Fonts`) anotou: clubes na tela que ja
/// estao no cache e os que faltam.
#[derive(Default)]
struct Anotado {
    vistos: BTreeSet<String>,
    pedidos: BTreeSet<String>,
}

/// O cache de imagens do pack do save aberto.
#[derive(Default)]
pub struct Imagens {
    /// `pack_id` do save de onde vem [`Imagens::fonte`].
    de: Option<String>,
    fonte: Option<PackPngs>,
    cache: BTreeMap<String, Entrada>,
    relogio: u64,
    tela: Option<Screen>,
    anotado: Mutex<Anotado>,
}

impl Imagens {
    /// O escudo do clube, se ja foi lido; senao o pede para depois do
    /// redesenho (e quem chama desenha o escudo pelas cores).
    pub fn escudo(&self, nome: &str) -> Option<Handle<Image>> {
        self.olha(nome)?.escudo.clone()
    }

    /// As camisas do clube (vazio ate serem lidas; veja [`Imagens::escudo`]).
    pub fn camisas(&self, nome: &str) -> Vec<Handle<Image>> {
        self.olha(nome)
            .map(|e| e.camisas.clone())
            .unwrap_or_default()
    }

    fn olha(&self, nome: &str) -> Option<&Entrada> {
        let e = self.cache.get(nome);
        if e.is_some() || self.fonte.as_ref().is_some_and(|f| f.tem(nome)) {
            // um Mutex envenenado so perde a anotacao: o escudo sai pelas cores
            if let Ok(mut a) = self.anotado.lock() {
                let lista = if e.is_some() {
                    &mut a.vistos
                } else {
                    &mut a.pedidos
                };
                lista.insert(nome.to_owned());
            }
        }
        e
    }

    /// Antes do redesenho: outro save (ou pack) solta tudo e monta o indice
    /// do novo uma vez.
    pub fn preparar(&mut self, career: Option<&Career>) {
        let de = career.map(|c| c.session.sim_state().opcoes_fixas.pack_id.clone());
        if de == self.de {
            return;
        }
        *self = Self {
            fonte: career.and_then(Career::pack_pngs),
            de,
            ..Self::default()
        };
    }

    /// Depois do redesenho: le e decodifica os clubes pedidos e solta o que
    /// saiu da tela (ao trocar de tela) ou passou do [`LIMITE`]. `true` se
    /// leu algo (a tela tem de ser montada de novo para mostrar).
    pub fn carregar(&mut self, images: &mut Assets<Image>, tela: Screen) -> bool {
        let Anotado { vistos, pedidos } = self
            .anotado
            .get_mut()
            .map(std::mem::take)
            .unwrap_or_default();
        self.relogio += 1;
        let agora = self.relogio;
        for n in &vistos {
            if let Some(e) = self.cache.get_mut(n) {
                e.uso = agora;
            }
        }
        if self.tela.replace(tela) != Some(tela) {
            self.cache.retain(|_, e| e.uso == agora);
        }
        let Some(fonte) = &self.fonte else {
            return false;
        };
        let mut decode = |b: &[u8]| crate::decode_png(b).map(|i| images.add(i));
        for nome in &pedidos {
            let pngs = fonte.ler(nome);
            let entrada = Entrada {
                escudo: pngs.escudo.as_deref().and_then(&mut decode),
                camisas: pngs.camisas.iter().filter_map(|b| decode(b)).collect(),
                uso: agora,
            };
            self.cache.insert(nome.clone(), entrada);
        }
        if self.cache.len() > LIMITE {
            let mut usos: Vec<u64> = self.cache.values().map(|e| e.uso).collect();
            usos.sort_unstable();
            let corte = usos[self.cache.len() - LIMITE];
            // o que esta na tela agora (`uso == agora`) nunca sai
            self.cache.retain(|_, e| e.uso >= corte);
        }
        !pedidos.is_empty()
    }
}
