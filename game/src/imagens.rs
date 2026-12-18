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
    /// Frente FU2: escudos de save (pelo slot) que faltam no cache.
    saves: BTreeSet<String>,
    /// Story 17.1: PNGs do editor de packs que faltam, com os bytes.
    editor: BTreeMap<(String, u64), Vec<u8>>,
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
    /// Frente FU2: o escudo de cada save da tela de título, pelo slot
    /// (`None`: o save não tem o PNG). Poucos; soltos com o resto.
    saves: BTreeMap<String, Option<Handle<Image>>>,
    /// Story 17.1: as prévias do editor de packs, pelo caminho no pack e um
    /// resumo dos bytes (trocar o PNG muda a chave). Soltas ao trocar de tela.
    editor: BTreeMap<(String, u64), Option<Handle<Image>>>,
    relogio: u64,
    tela: Option<Screen>,
    anotado: Mutex<Anotado>,
}

impl Imagens {
    /// O escudo do save `slot` (o PNG ao lado do `.meta`), se já foi lido;
    /// senão o pede para depois do redesenho.
    pub fn escudo_do_save(&self, slot: &str) -> Option<Handle<Image>> {
        match self.saves.get(slot) {
            Some(h) => h.clone(),
            None => {
                if let Ok(mut a) = self.anotado.lock() {
                    a.saves.insert(slot.to_owned());
                }
                None
            }
        }
    }

    /// Story 17.1: a prévia de um PNG do editor de packs (`caminho` no pack),
    /// se já foi decodificada; senão a pede para depois do redesenho.
    pub fn previa(&self, caminho: &str, png: &[u8]) -> Option<Handle<Image>> {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        png.hash(&mut h);
        let chave = (caminho.to_owned(), h.finish());
        if let Some(img) = self.editor.get(&chave) {
            return img.clone();
        }
        if let Ok(mut a) = self.anotado.lock() {
            a.editor.insert(chave, png.to_vec());
        }
        None
    }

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

    /// Depois do redesenho: le e decodifica os clubes pedidos que cabem no
    /// [`LIMITE`] e solta o que saiu da tela (ao trocar de tela, ou o mais
    /// antigo para dar lugar aos novos). `true` se
    /// leu algo (a tela tem de ser montada de novo para mostrar).
    pub fn carregar(&mut self, images: &mut Assets<Image>, tela: Screen) -> bool {
        let Anotado {
            vistos,
            pedidos,
            tacas,
            saves,
            editor,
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
            self.editor.clear();
        }
        // as prévias do editor vêm dos bytes em memória, sem pack nem save
        for (chave, png) in &editor {
            let h = crate::decode_png(png).map(|i| images.add(i));
            self.editor.insert(chave.clone(), h);
        }
        // os escudos dos saves vêm de arquivos próprios, sem o pack
        for slot in &saves {
            let h = crate::career::escudo_do_save(slot)
                .and_then(|b| crate::decode_png(&b))
                .map(|i| images.add(i));
            self.saves.insert(slot.clone(), h);
        }
        let cabe = self.abrir_espaco(pedidos.len(), agora);
        let Some(fonte) = &self.fonte else {
            return !saves.is_empty() || !editor.is_empty();
        };
        let mut decode = |b: &[u8]| crate::decode_png(b).map(|i| images.add(i));
        // o que nao coube fica com o escudo pelas cores: le-lo soltaria outro
        // que esta na tela, e a tela pediria de novo a cada quadro
        for &clube in pedidos.iter().take(cabe) {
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
        cabe > 0 || !tacas.is_empty() || !saves.is_empty() || !editor.is_empty()
    }

    /// Abre espaco para `novos` clubes sem passar do [`LIMITE`]: solta os de
    /// uso mais antigo que estao fora da tela (`uso < agora`) e devolve
    /// quantos dos novos cabem. Antes a poda cortava por um valor de `uso`
    /// e guardava todos os empatados nele: com a tela cheia (todos com
    /// `uso == agora`) o cache passava do limite.
    fn abrir_espaco(&mut self, novos: usize, agora: u64) -> usize {
        let sobra = (self.cache.len() + novos).saturating_sub(LIMITE);
        if sobra > 0 {
            let mut velhos: Vec<(u64, u32)> = self
                .cache
                .iter()
                .filter(|(_, e)| e.uso < agora)
                .map(|(&k, e)| (e.uso, k))
                .collect();
            velhos.sort_unstable();
            for (_, k) in velhos.into_iter().take(sobra) {
                self.cache.remove(&k);
            }
        }
        LIMITE.saturating_sub(self.cache.len()).min(novos)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Um cache com os clubes `ids` vistos no redesenho `uso`.
    fn com(cache: &mut Imagens, ids: std::ops::Range<u32>, uso: u64) {
        for id in ids {
            let e = Entrada {
                escudo: None,
                camisas: Vec::new(),
                uso,
            };
            cache.cache.insert(id, e);
        }
    }

    /// Plano perf E: com a tela mais cheia que o espaco livre, a poda solta
    /// so os de fora da tela e os novos entram ate o [`LIMITE`], nunca alem
    /// (a poda antiga guardava todos os empatados no corte).
    #[test]
    fn poda_nao_passa_do_limite() {
        let mut im = Imagens::default();
        // 50 de uma tela antiga e 150 vistos agora (redesenho 2)
        com(&mut im, 0..50, 1);
        com(&mut im, 50..200, 2);
        let cabe = im.abrir_espaco(100, 2);
        assert_eq!(cabe, 50, "so cabe o lugar dos 50 de fora da tela");
        assert!(im.cache.keys().all(|&k| k >= 50), "soltou um da tela");
        com(&mut im, 1000..1000 + u32::try_from(cabe).expect("cabe"), 2);
        assert_eq!(im.cache.len(), LIMITE);
        // a tela toda no cache: nada mais entra nem sai
        assert_eq!(im.abrir_espaco(10, 2), 0);
        assert_eq!(im.cache.len(), LIMITE);
        // no redesenho seguinte o mais antigo sai primeiro
        im.cache.get_mut(&50).expect("50").uso = 1;
        assert_eq!(im.abrir_espaco(1, 3), 1);
        assert!(!im.cache.contains_key(&50));
        assert_eq!(im.cache.len(), LIMITE - 1);
    }
}
