//! Fase 0d (principio de memoria, `Docs/pendencias.md` 5.2): escudos e
//! camisas do pack sob demanda. Antes, abrir o save lia o pack inteiro (367 MB
//! no `brasfoot-full-assets`), desempacotava e decodificava as imagens de
//! todos os clubes. Agora: o indice do pack e montado uma vez por save; o
//! redesenho pede o clube que aparece na tela, que e lido e decodificado
//! depois dele (o escudo pelas cores fica no lugar ate o proximo quadro); o
//! cache tem teto e solta o que saiu da tela ao trocar de tela ou de save.
//! Tudo e chaveado pelo id do clube (`ClubId`): dois clubes com o mesmo nome
//! tem cada um o seu PNG.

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
    vistos: BTreeSet<u32>,
    pedidos: BTreeSet<u32>,
    /// Frente BF: tacas (por `CompetitionId`) que faltam no cache.
    tacas: BTreeSet<u32>,
}

/// O cache de imagens do pack do save aberto.
#[derive(Default)]
pub struct Imagens {
    /// `pack_id` e slot do save de onde vem [`Imagens::fonte`]: o id do
    /// clube so vale no mundo daquele save (o recorte de paises renumera).
    de: Option<(String, String)>,
    fonte: Option<PackPngs>,
    cache: BTreeMap<u32, Entrada>,
    /// Frente BF: as tacas lidas, por `CompetitionId` (`None`: nao decodifica).
    /// Poucas (uma por competicao na tela), soltas ao trocar de tela.
    tacas: BTreeMap<u32, Option<Handle<Image>>>,
    relogio: u64,
    tela: Option<Screen>,
    anotado: Mutex<Anotado>,
}

impl Imagens {
    /// O escudo do clube, se ja foi lido; senao o pede para depois do
    /// redesenho (e quem chama desenha o escudo pelas cores).
    pub fn escudo(&self, clube: u32) -> Option<Handle<Image>> {
        self.olha(clube)?.escudo.clone()
    }

    /// As camisas do clube (vazio ate serem lidas; veja [`Imagens::escudo`]).
    pub fn camisas(&self, clube: u32) -> Vec<Handle<Image>> {
        self.olha(clube)
            .map(|e| e.camisas.clone())
            .unwrap_or_default()
    }

    /// A taca da competicao, se ja foi lida; senao a pede para depois do
    /// redesenho (e quem chama desenha o trofeu padrao).
    pub fn trofeu(&self, comp: u32) -> Option<Handle<Image>> {
        if let Some(t) = self.tacas.get(&comp) {
            return t.clone();
        }
        if self.fonte.as_ref().is_some_and(|f| f.tem_trofeu(comp))
            && let Ok(mut a) = self.anotado.lock()
        {
            a.tacas.insert(comp);
        }
        None
    }

    fn olha(&self, clube: u32) -> Option<&Entrada> {
        let e = self.cache.get(&clube);
        if e.is_some() || self.fonte.as_ref().is_some_and(|f| f.tem(clube)) {
            // um Mutex envenenado so perde a anotacao: o escudo sai pelas cores
            if let Ok(mut a) = self.anotado.lock() {
                let lista = if e.is_some() {
                    &mut a.vistos
                } else {
                    &mut a.pedidos
                };
                lista.insert(clube);
            }
        }
        e
    }

    /// Antes do redesenho: outro save (ou pack) solta tudo e monta o indice
    /// do novo uma vez.
    pub fn preparar(&mut self, career: Option<&Career>) {
        let de = career.map(|c| {
            let pack = c.session.sim_state().opcoes_fixas.pack_id.clone();
            (pack, c.slot.clone())
        });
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
        let Anotado {
            vistos,
            pedidos,
            tacas,
        } = self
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
            self.tacas.clear();
        }
        let Some(fonte) = &self.fonte else {
            return false;
        };
        let mut decode = |b: &[u8]| crate::decode_png(b).map(|i| images.add(i));
        for &clube in &pedidos {
            let pngs = fonte.ler(clube);
            let entrada = Entrada {
                escudo: pngs.escudo.as_deref().and_then(&mut decode),
                camisas: pngs.camisas.iter().filter_map(|b| decode(b)).collect(),
                uso: agora,
            };
            self.cache.insert(clube, entrada);
        }
        for &comp in &tacas {
            let png = fonte.trofeu(comp);
            self.tacas
                .insert(comp, png.as_deref().and_then(&mut decode));
        }
        if self.cache.len() > LIMITE {
            let mut usos: Vec<u64> = self.cache.values().map(|e| e.uso).collect();
            usos.sort_unstable();
            let corte = usos[self.cache.len() - LIMITE];
            // o que esta na tela agora (`uso == agora`) nunca sai
            self.cache.retain(|_, e| e.uso >= corte);
        }
        !pedidos.is_empty() || !tacas.is_empty()
    }
}
