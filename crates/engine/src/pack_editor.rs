//! Fachada de pack para os hosts e o editor de packs (épico 15). So bytes:
//! ler e gravar e com o host.

use std::collections::BTreeMap;

use uaifoot_pack::Pack;
use uaifoot_pack::schema::{self, Familiarity, Position, Setor};

use crate::EngineError;

/// Arquivos fonte de um pack: caminho relativo com `/` -> conteudo.
pub use uaifoot_pack::Files as PackFiles;
/// Teto de um `.uaipack`; o host nao precisa ler alem disso.
pub use uaifoot_pack::MAX_UNPACKED_BYTES as MAX_PACK_BYTES;
pub use uaifoot_pack::rules::{
    CompetitionDef, EntrySource, LeagueDef, StageDef, Tiebreaker, Turnos, ZoneDef, ZoneKind,
};
/// Registros como estao nos fontes: referencias pelo `id` textual.
pub use uaifoot_pack::schema::{Clube as ClubeFonte, Jogador as JogadorFonte, Uniforme};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackSummary {
    pub pack_id: String,
    pub clubes: usize,
    pub jogadores: usize,
}

impl From<Pack> for PackSummary {
    fn from(pack: Pack) -> Self {
        Self {
            clubes: pack.clubes.len(),
            jogadores: pack.jogadores.len(),
            pack_id: pack.manifest.pack_id,
        }
    }
}

/// Valida os fontes e devolve os bytes do `.uaipack`.
pub fn build_pack(source: &PackFiles) -> Result<(Vec<u8>, PackSummary), EngineError> {
    let (bytes, pack) = uaifoot_pack::build(source)?;
    Ok((bytes, pack.into()))
}

/// Valida um `.uaipack` sem copiar o conteudo dele (os PNGs nem ficam na
/// memoria): veja [`abrir_pack`].
pub fn validate_pack(bytes: &[u8]) -> Result<PackSummary, EngineError> {
    Ok(abrir_pack(bytes)?.into())
}

/// Le e valida um `.uaipack` de `r` uma entrada por vez, sem o arquivo
/// inteiro na memoria (RAM: 2 GB no PC, 2 GB na web). O pack volta sem os
/// PNGs: o jogo os le sob demanda pelo indice (`index_pack`).
pub fn abrir_pack(r: impl std::io::Read) -> Result<Pack, EngineError> {
    Ok(uaifoot_pack::load_reader(r)?)
}

/// Os arquivos de um `.uaipack`, sem validar o conteudo: `pack unpack` abre
/// tambem um pack que precisa de conserto. Os caminhos ja vem conferidos.
pub fn unpack_pack(bytes: &[u8]) -> Result<PackFiles, EngineError> {
    Ok(uaifoot_pack::archive::read(bytes, MAX_PACK_BYTES)?)
}

/// Uma fatia de uma lista do editor: `total` conta tudo o que passa no filtro.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Pagina<T> {
    pub total: usize,
    pub itens: Vec<T>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClubeLinha {
    pub id: String,
    pub nome: String,
    pub uf: Option<String>,
    pub profissionais: usize,
    pub juniores: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JogadorLinha {
    pub id: String,
    pub nome: String,
    pub clube: String,
    pub clube_nome: String,
    /// A primeira posicao natural.
    pub posicao: Option<Position>,
    pub junior: bool,
    pub nascimento: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompeticaoLinha {
    pub id: String,
    pub nome: String,
    pub participantes: usize,
    pub fases: usize,
}

/// Uma edicao do editor. Toda edicao preserva os `id`s existentes; as que
/// criam geram um `id` do nome, estavel e independente da ordem das listas.
#[derive(Clone, Debug, PartialEq)]
pub enum PackEdit {
    /// Troca o clube de mesmo `id` (o elenco vem junto).
    Clube(ClubeFonte),
    /// Troca o jogador de mesmo `id` e o poe em `clube`, nos juniores ou nos
    /// profissionais.
    Jogador {
        clube: String,
        junior: bool,
        jogador: JogadorFonte,
    },
    /// Troca a competicao de mesmo `id`.
    Competicao(CompetitionDef),
    /// Clube novo com elenco minimo, tecnico, cores e estadio copiados do
    /// primeiro clube do pack; o usuario ajusta depois.
    NovoClube {
        nome: String,
    },
    /// Jogador novo, copiado de um da mesma posicao, nos profissionais.
    NovoJogador {
        clube: String,
        nome: String,
        posicao: Position,
    },
    RemoverJogador {
        id: String,
    },
    /// Story 17.1: poe (`Some`) ou tira (`None`) o PNG de um clube ou
    /// selecao. O arquivo e entrada nao confiavel: so PNG, ate
    /// [`MAX_IMAGEM_BYTES`].
    Imagem {
        clube: String,
        tipo: ImagemPack,
        png: Option<Vec<u8>>,
    },
}

/// Story 17.1: os PNGs opcionais de um clube no pack (`assets/`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ImagemPack {
    Escudo,
    EscudoMini,
    /// Camisa `1..=3`.
    Camisa(u8),
}

impl ImagemPack {
    /// O caminho do PNG no pack, como o `pack validate` o espera.
    pub fn caminho(self, clube: &str) -> String {
        match self {
            Self::Escudo => format!("assets/escudos/{clube}.png"),
            Self::EscudoMini => format!("assets/escudos-mini/{clube}.png"),
            Self::Camisa(n) => format!("assets/camisas/{clube}-{n}.png"),
        }
    }
}

/// Teto de um PNG posto pelo editor: os escudos do Brasfoot tem ~15 KB, e o
/// pack inteiro tem o teto de [`MAX_PACK_BYTES`].
pub const MAX_IMAGEM_BYTES: usize = 1024 * 1024;

/// Assinatura de arquivo PNG (a mesma do `pack validate`).
const PNG_MAGIC: &[u8; 8] = b"\x89PNG\r\n\x1a\n";

/// O pack aberto no editor (FR-35): os fontes em memoria, os clubes e as
/// competicoes ja lidos, e o resultado do `pack validate` sobre o estado atual.
#[derive(Clone, Debug)]
pub struct PackEditor {
    files: PackFiles,
    clubes: BTreeMap<String, ClubeFonte>,
    competicoes: BTreeMap<String, CompetitionDef>,
    /// O erro do `pack validate`; `None` = pode exportar.
    problema: Option<String>,
    /// O `pack_id` do pack aberto.
    pub origem: String,
    pub alterado: bool,
}

const CLUBES: &str = "clubes/";
const COMPETICOES: &str = "competicoes/";

impl PackEditor {
    /// Abre um `.uaipack` (entrada nao confiavel): teto de tamanho, tar, schema
    /// e todas as regras do `pack validate`. Recusado, nada muda no host.
    pub fn open(bytes: &[u8]) -> Result<Self, EngineError> {
        let origem = uaifoot_pack::load_reader(bytes)?.manifest.pack_id;
        let files = unpack_pack(bytes)?;
        let mut clubes = BTreeMap::new();
        let mut competicoes = BTreeMap::new();
        for (path, content) in &files {
            if let Some(id) = stem(path, CLUBES, ".json") {
                let clube = serde_json::from_slice(content).map_err(|e| invalido(path, e))?;
                clubes.insert(id.to_owned(), clube);
            } else if let Some(id) = stem(path, COMPETICOES, ".ron") {
                let def = ron::de::from_bytes(content).map_err(|e| invalido(path, e))?;
                competicoes.insert(id.to_owned(), def);
            }
        }
        Ok(Self {
            files,
            clubes,
            competicoes,
            problema: None,
            origem,
            alterado: false,
        })
    }

    /// Os fontes do estado atual (o que o `pack validate` le).
    pub fn arquivos(&self) -> &PackFiles {
        &self.files
    }

    /// O erro que impede exportar, como o `pack validate` o escreve.
    pub fn problema(&self) -> Option<&str> {
        self.problema.as_deref()
    }

    pub fn clubes(&self, filtro: &str, offset: usize, limit: usize) -> Pagina<ClubeLinha> {
        pagina(
            self.clubes
                .values()
                .filter(|c| casa(filtro, &[&c.nome, &c.id]))
                .map(|c| ClubeLinha {
                    id: c.id.clone(),
                    nome: c.nome.clone(),
                    uf: c.estado.clone(),
                    profissionais: c.profissionais.len(),
                    juniores: c.juniores.len(),
                }),
            offset,
            limit,
        )
    }

    /// Jogadores de todos os clubes, em ordem de nome (e `id` no empate).
    pub fn jogadores(&self, filtro: &str, offset: usize, limit: usize) -> Pagina<JogadorLinha> {
        let mut todos: Vec<JogadorLinha> = self
            .clubes
            .values()
            .flat_map(|c| {
                let pros = c.profissionais.iter().map(move |j| (c, j, false));
                pros.chain(c.juniores.iter().map(move |j| (c, j, true)))
            })
            .filter(|(c, j, _)| casa(filtro, &[&j.nome, &j.id, &c.nome]))
            .map(|(c, j, junior)| JogadorLinha {
                id: j.id.clone(),
                nome: j.nome.clone(),
                clube: c.id.clone(),
                clube_nome: c.nome.clone(),
                posicao: natural(j),
                junior,
                nascimento: j.nascimento.clone(),
            })
            .collect();
        todos.sort_by(|a, b| a.nome.cmp(&b.nome).then_with(|| a.id.cmp(&b.id)));
        pagina(todos.into_iter(), offset, limit)
    }

    pub fn competicoes(
        &self,
        filtro: &str,
        offset: usize,
        limit: usize,
    ) -> Pagina<CompeticaoLinha> {
        pagina(
            self.competicoes
                .values()
                .filter(|c| casa(filtro, &[&c.nome, &c.id]))
                .map(|c| CompeticaoLinha {
                    id: c.id.clone(),
                    nome: c.nome.clone(),
                    participantes: c.participantes.len(),
                    fases: c.fases.len(),
                }),
            offset,
            limit,
        )
    }

    pub fn clube(&self, id: &str) -> Option<&ClubeFonte> {
        self.clubes.get(id)
    }

    /// O jogador, o clube dele e se e junior.
    pub fn jogador(&self, id: &str) -> Option<(&ClubeFonte, &JogadorFonte, bool)> {
        self.clubes.values().find_map(|c| {
            let pro = c
                .profissionais
                .iter()
                .find(|j| j.id == id)
                .map(|j| (c, j, false));
            pro.or_else(|| c.juniores.iter().find(|j| j.id == id).map(|j| (c, j, true)))
        })
    }

    pub fn competicao(&self, id: &str) -> Option<&CompetitionDef> {
        self.competicoes.get(id)
    }

    /// Idade no ano do pack (a data do manifesto, que esta no `pack_id`).
    pub fn idade(&self, j: &JogadorFonte) -> Option<i32> {
        let ano = |s: &str| s.get(..4)?.parse::<i32>().ok();
        let base = ano(self.origem.split_once('@')?.1)?;
        Some(base - ano(&j.nascimento)?)
    }

    /// `(id, nome)` dos estadios, para o seletor do clube.
    pub fn estadios(&self) -> Vec<(String, String)> {
        self.files
            .iter()
            .filter_map(|(path, content)| {
                stem(path, "estadios/", ".json")?;
                let e: schema::Estadio = serde_json::from_slice(content).ok()?;
                Some((e.id, e.nome))
            })
            .collect()
    }

    /// Os nomes do catalogo de caracteristicas (`regras/jogadores.ron`).
    pub fn caracteristicas(&self) -> Vec<String> {
        self.files
            .get("regras/jogadores.ron")
            .and_then(|b| ron::de::from_bytes::<uaifoot_pack::rules::PlayerRulesDef>(b).ok())
            .map(|r| r.caracteristicas.into_iter().map(|t| t.0).collect())
            .unwrap_or_default()
    }

    /// Aplica a edicao e revalida o pack inteiro. Edicao malformada (registro
    /// que nao existe, nome vazio) e recusada sem mudar nada; a que quebra uma
    /// regra do pack entra e vira o [`problema`](Self::problema).
    /// Devolve o `id` do registro editado ou criado.
    pub fn edit(&mut self, edit: PackEdit) -> Result<String, EngineError> {
        let id = match edit {
            PackEdit::Clube(clube) => {
                let id = clube.id.clone();
                let antigo = self.clubes.get_mut(&id).ok_or_else(|| nao_achou(&id))?;
                *antigo = clube;
                self.grava_clube(&id)?;
                id
            }
            PackEdit::Jogador {
                clube,
                junior,
                jogador,
            } => {
                let id = jogador.id.clone();
                if !self.clubes.contains_key(&clube) {
                    return Err(nao_achou(&clube));
                }
                let origem = self.jogador(&id).map(|(c, ..)| c.id.clone());
                let origem = origem.ok_or_else(|| nao_achou(&id))?;
                self.tira_jogador(&origem, &id);
                self.poe_jogador(&clube, junior, jogador);
                self.grava_clube(&origem)?;
                self.grava_clube(&clube)?;
                id
            }
            PackEdit::Competicao(def) => {
                let id = def.id.clone();
                let antiga = self
                    .competicoes
                    .get_mut(&id)
                    .ok_or_else(|| nao_achou(&id))?;
                *antiga = def;
                let texto = ron::ser::to_string_pretty(&*antiga, ron::ser::PrettyConfig::default())
                    .map_err(|e| invalido(&id, e))?;
                self.files
                    .insert(format!("{COMPETICOES}{id}.ron"), texto.into_bytes());
                id
            }
            PackEdit::NovoClube { nome } => self.novo_clube(&nome)?,
            PackEdit::NovoJogador {
                clube,
                nome,
                posicao,
            } => self.novo_jogador(&clube, &nome, posicao)?,
            PackEdit::Imagem { clube, tipo, png } => self.imagem_edit(&clube, tipo, png)?,
            PackEdit::RemoverJogador { id } => {
                let clube = self.jogador(&id).map(|(c, ..)| c.id.clone());
                let clube = clube.ok_or_else(|| nao_achou(&id))?;
                self.tira_jogador(&clube, &id);
                self.grava_clube(&clube)?;
                id
            }
        };
        self.alterado = true;
        self.problema = self.exportar().err().map(|e| e.to_string());
        Ok(id)
    }

    /// O `.uaipack` do estado atual e o `pack_id` novo (`<nome>@<data>+<blake3>`
    /// do conteudo). Pela mesma funcao do `pack validate`: o que ela recusa nao
    /// sai.
    pub fn exportar(&self) -> Result<(Vec<u8>, String), EngineError> {
        let (bytes, resumo) = build_pack(&self.files)?;
        Ok((bytes, resumo.pack_id))
    }

    /// Story 17.1: o PNG do clube no estado atual (para a previa no editor).
    pub fn imagem(&self, clube: &str, tipo: ImagemPack) -> Option<&[u8]> {
        self.files.get(&tipo.caminho(clube)).map(Vec::as_slice)
    }

    /// Poe ou tira um PNG; recusa sem mudar nada o que nao e PNG, o grande
    /// demais, a camisa fora de `1..=3` e o clube que nao existe.
    fn imagem_edit(
        &mut self,
        clube: &str,
        tipo: ImagemPack,
        png: Option<Vec<u8>>,
    ) -> Result<String, EngineError> {
        let caminho = tipo.caminho(clube);
        let existe = self.clubes.contains_key(clube)
            || self.files.contains_key(&format!("selecoes/{clube}.json"));
        if !existe {
            return Err(nao_achou(clube));
        }
        if matches!(tipo, ImagemPack::Camisa(n) if !(1..=3).contains(&n)) {
            return Err(invalido(&caminho, "a camisa vai de 1 a 3"));
        }
        match png {
            Some(bytes) => {
                if bytes.len() > MAX_IMAGEM_BYTES {
                    return Err(invalido(&caminho, "imagem maior que 1 MB"));
                }
                if !bytes.starts_with(PNG_MAGIC) {
                    return Err(invalido(&caminho, "o arquivo não é PNG"));
                }
                self.files.insert(caminho.clone(), bytes);
            }
            None => {
                self.files
                    .remove(&caminho)
                    .ok_or_else(|| nao_achou(&caminho))?;
            }
        }
        Ok(caminho)
    }

    fn grava_clube(&mut self, id: &str) -> Result<(), EngineError> {
        let clube = self.clubes.get(id).ok_or_else(|| nao_achou(id))?;
        let bytes = serde_json::to_vec_pretty(clube).map_err(|e| invalido(id, e))?;
        self.files.insert(format!("{CLUBES}{id}.json"), bytes);
        Ok(())
    }

    fn tira_jogador(&mut self, clube: &str, id: &str) {
        if let Some(c) = self.clubes.get_mut(clube) {
            c.profissionais.retain(|j| j.id != id);
            c.juniores.retain(|j| j.id != id);
        }
    }

    fn poe_jogador(&mut self, clube: &str, junior: bool, jogador: JogadorFonte) {
        if let Some(c) = self.clubes.get_mut(clube) {
            if junior {
                c.juniores.push(jogador);
            } else {
                c.profissionais.push(jogador);
            }
        }
    }

    fn ids_jogadores(&self) -> Vec<&str> {
        self.clubes
            .values()
            .flat_map(|c| c.profissionais.iter().chain(&c.juniores))
            .map(|j| j.id.as_str())
            .collect()
    }

    fn novo_clube(&mut self, nome: &str) -> Result<String, EngineError> {
        let base = slug(nome)?;
        // clubes e selecoes dividem o espaco de `id`s
        let id = livre(&base, |id| {
            self.clubes.contains_key(id) || self.files.contains_key(&format!("selecoes/{id}.json"))
        });
        let mut clube = self
            .clubes
            .values()
            .next()
            .cloned()
            .ok_or_else(|| nao_achou("clube modelo"))?;
        let tecnicos: Vec<&str> = self
            .clubes
            .values()
            .map(|c| c.tecnico.id.as_str())
            .collect();
        clube.tecnico.id = livre(&format!("tec-{id}"), |t| tecnicos.contains(&t));
        clube.tecnico.nome = format!("Técnico {}", nome.trim());
        let mut usados: Vec<String> = self
            .ids_jogadores()
            .into_iter()
            .map(str::to_owned)
            .collect();
        for (n, j) in (1..).zip(clube.profissionais.iter_mut().chain(&mut clube.juniores)) {
            j.id = livre(&format!("jog-{id}-{n}"), |x| usados.iter().any(|u| u == x));
            usados.push(j.id.clone());
            j.nome = format!("Jogador {n}");
        }
        clube.id.clone_from(&id);
        clube.nome = nome.trim().to_owned();
        clube.rivais.clear();
        self.clubes.insert(id.clone(), clube);
        self.grava_clube(&id)?;
        Ok(id)
    }

    fn novo_jogador(
        &mut self,
        clube: &str,
        nome: &str,
        posicao: Position,
    ) -> Result<String, EngineError> {
        if !self.clubes.contains_key(clube) {
            return Err(nao_achou(clube));
        }
        let base = format!("jog-{}", slug(nome)?);
        let setor = Setor::natural(&BTreeMap::from([(posicao, Familiarity::Natural)]));
        let mut jogador = self
            .clubes
            .values()
            .flat_map(|c| &c.profissionais)
            .find(|j| Setor::natural(&j.posicoes) == setor)
            .cloned()
            .ok_or_else(|| nao_achou("jogador modelo"))?;
        let usados = self.ids_jogadores();
        jogador.id = livre(&base, |x| usados.contains(&x));
        jogador.nome = nome.trim().to_owned();
        jogador.posicoes = BTreeMap::from([(posicao, Familiarity::Natural)]);
        jogador.caracteristicas.clear();
        let id = jogador.id.clone();
        self.poe_jogador(clube, false, jogador);
        self.grava_clube(clube)?;
        Ok(id)
    }
}

fn stem<'a>(path: &'a str, dir: &str, ext: &str) -> Option<&'a str> {
    path.strip_prefix(dir)?.strip_suffix(ext)
}

fn natural(j: &JogadorFonte) -> Option<Position> {
    j.posicoes
        .iter()
        .find(|&(_, &f)| f == Familiarity::Natural)
        .map(|(&p, _)| p)
}

fn pagina<T>(itens: impl Iterator<Item = T>, offset: usize, limit: usize) -> Pagina<T> {
    let todos: Vec<T> = itens.collect();
    Pagina {
        total: todos.len(),
        itens: todos.into_iter().skip(offset).take(limit).collect(),
    }
}

/// Busca sem acento nem caixa em qualquer um dos textos.
fn casa(filtro: &str, textos: &[&str]) -> bool {
    let f = sem_acento(filtro.trim());
    f.is_empty() || textos.iter().any(|t| sem_acento(t).contains(&f))
}

fn sem_acento(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

/// `id` do nome: minusculas sem acento, o resto vira `-`. Nunca depende da
/// posicao numa lista.
pub fn slug(nome: &str) -> Result<String, EngineError> {
    let mut out = String::new();
    for c in sem_acento(nome).chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = out.trim_end_matches('-').to_owned();
    if out.is_empty() {
        return Err(EngineError::InvalidState(
            "o nome precisa de ao menos uma letra ou número".into(),
        ));
    }
    Ok(out)
}

/// `base`, ou `base-2`, `base-3`... o primeiro que ninguem usa.
fn livre(base: &str, usado: impl Fn(&str) -> bool) -> String {
    let mut id = base.to_owned();
    let mut n = 2;
    while usado(&id) {
        id = format!("{base}-{n}");
        n += 1;
    }
    id
}

fn nao_achou(id: &str) -> EngineError {
    EngineError::NotFound(id.to_owned())
}

fn invalido(path: &str, e: impl std::fmt::Display) -> EngineError {
    EngineError::Pack(uaifoot_pack::PackError::Parse {
        caminho: path.to_owned(),
        motivo: e.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use uaifoot_pack::schema::TraitId;

    type R = Result<(), Box<dyn std::error::Error>>;

    fn editor() -> Result<PackEditor, Box<dyn std::error::Error>> {
        let (bytes, _) = build_pack(&crate::tests::sample_files()?)?;
        Ok(PackEditor::open(&bytes)?)
    }

    /// Story 17.1: o editor poe, troca e tira os PNGs de um clube; o que nao
    /// e PNG, a camisa 4 e o clube inexistente sao recusados sem mudar nada,
    /// e o pack exportado traz o PNG posto.
    #[test]
    fn imagens_do_clube_entram_e_saem_validadas() -> R {
        let mut ed = editor()?;
        let png = b"\x89PNG\r\n\x1a\nresto".to_vec();
        let escudo = |clube: &str, png: Option<Vec<u8>>| PackEdit::Imagem {
            clube: clube.into(),
            tipo: ImagemPack::Escudo,
            png,
        };
        assert_eq!(ed.imagem("monte-farol", ImagemPack::Escudo), None);
        ed.edit(escudo("monte-farol", Some(png.clone())))?;
        assert_eq!(
            ed.imagem("monte-farol", ImagemPack::Escudo),
            Some(png.as_slice())
        );
        assert_eq!(ed.problema(), None);
        let (bytes, _) = ed.exportar()?;
        let files = unpack_pack(&bytes)?;
        assert_eq!(files.get("assets/escudos/monte-farol.png"), Some(&png));

        let antes = ed.arquivos().clone();
        assert!(
            ed.edit(escudo("monte-farol", Some(b"GIF89a".to_vec())))
                .is_err()
        );
        assert!(ed.edit(escudo("nao-existe", Some(png.clone()))).is_err());
        let camisa4 = PackEdit::Imagem {
            clube: "monte-farol".into(),
            tipo: ImagemPack::Camisa(4),
            png: Some(png.clone()),
        };
        assert!(ed.edit(camisa4).is_err());
        let grande = [png.clone(), vec![0; MAX_IMAGEM_BYTES]].concat();
        assert!(ed.edit(escudo("monte-farol", Some(grande))).is_err());
        assert_eq!(ed.arquivos(), &antes, "recusa mudou o pack");

        ed.edit(escudo("monte-farol", None))?;
        assert_eq!(ed.imagem("monte-farol", ImagemPack::Escudo), None);
        assert!(ed.edit(escudo("monte-farol", None)).is_err());
        Ok(())
    }

    #[test]
    fn abre_e_lista_com_busca_e_paginas() -> R {
        let ed = editor()?;
        assert_eq!(ed.problema(), None);
        let todos = ed.clubes("", 0, 100);
        assert_eq!(todos.total, 8);
        let pag = ed.clubes("", 6, 5);
        assert_eq!((pag.total, pag.itens.len()), (8, 2));
        assert!(ed.clubes("", 50, 5).itens.is_empty());
        let farol = ed.clubes("FAROL", 0, 10);
        assert_eq!(farol.itens.len(), 1);
        assert_eq!(farol.itens[0].id, "monte-farol");
        assert!(ed.jogadores("", 0, 10).total >= 8 * 30);
        assert_eq!(ed.competicoes("", 0, 10).total, 2);
        Ok(())
    }

    #[test]
    fn recusa_pack_malformado_ou_grande() -> R {
        let (bytes, _) = build_pack(&crate::tests::sample_files()?)?;
        assert!(matches!(
            PackEditor::open(&bytes[..bytes.len() / 2]),
            Err(crate::EngineError::Pack(uaifoot_pack::PackError::Archive {
                motivo: "conteudo truncado",
                ..
            }))
        ));
        assert!(matches!(
            PackEditor::open(b"lixo"),
            Err(crate::EngineError::Pack(uaifoot_pack::PackError::Archive {
                motivo: "arquivo truncado",
                ..
            }))
        ));
        let mut files = crate::tests::sample_files()?;
        files.insert("clubes/monte-farol.json".into(), b"{".to_vec());
        assert!(
            matches!(build_pack(&files), Err(crate::EngineError::Pack(uaifoot_pack::PackError::Parse { caminho, .. })) if caminho == "clubes/monte-farol.json")
        );
        // Cabeçalho que declara 8 GiB, com checksum válido: o editor tem de
        // recusar pelo teto, sem alocar um buffer do tamanho do teto (1 GB).
        let mut bomba = uaifoot_pack::archive::write(&[("a".to_owned(), vec![])].into())?;
        bomba[124..136].copy_from_slice(b"77777777777\0");
        bomba[148..156].fill(b' ');
        let soma: u32 = bomba[..512].iter().map(|&b| u32::from(b)).sum();
        bomba[148..156].copy_from_slice(format!("{soma:06o}\0 ").as_bytes());
        let erro = PackEditor::open(&bomba).err().map(|e| e.to_string());
        assert!(erro.is_some_and(|e| e.contains("excede")));
        Ok(())
    }

    fn goleiros(ed: &PackEditor, clube: &str) -> Vec<String> {
        ed.clube(clube)
            .map(|c| {
                let gol = c
                    .profissionais
                    .iter()
                    .filter(|j| natural(j) == Some(Position::Gol));
                gol.map(|j| j.id.clone()).collect()
            })
            .unwrap_or_default()
    }

    #[test]
    fn edita_clube_e_jogador_sem_mudar_ids() -> R {
        let mut ed = editor()?;
        let mut c = ed.clube("monte-farol").cloned().ok_or("clube")?;
        c.nome = "Farol do Monte".into();
        c.estado = Some("MG".into());
        assert_eq!(ed.edit(PackEdit::Clube(c))?, "monte-farol");
        assert_eq!(
            ed.clube("monte-farol").map(|c| c.nome.as_str()),
            Some("Farol do Monte")
        );
        assert_eq!(ed.problema(), None);

        // atributo fora de 1..=99: entra, vira o problema e bloqueia exportar
        let id = goleiros(&ed, "monte-farol")[0].clone();
        let (_, j, _) = ed.jogador(&id).ok_or("jogador")?;
        let mut j = j.clone();
        j.atributos.tecnicos.passe = 0;
        let edit = |j: JogadorFonte| PackEdit::Jogador {
            clube: "monte-farol".into(),
            junior: false,
            jogador: j,
        };
        ed.edit(edit(j.clone()))?;
        assert!(ed.problema().is_some_and(|e| e.contains(&id)));
        assert!(
            matches!(ed.exportar(), Err(crate::EngineError::Pack(uaifoot_pack::PackError::InvalidPlayer { campo, .. })) if campo == "atributos.tecnicos.passe")
        );
        j.atributos.tecnicos.passe = 50;
        // 3 caracteristicas: o maximo e 2
        let catalogo = ed.caracteristicas();
        j.caracteristicas = catalogo.iter().take(3).cloned().map(TraitId).collect();
        ed.edit(edit(j.clone()))?;
        assert!(ed.problema().is_some());
        j.caracteristicas.truncate(2);
        ed.edit(edit(j))?;
        assert_eq!(ed.problema(), None);

        // registro que nao existe: recusado sem mudar nada
        let fantasma = PackEdit::RemoverJogador {
            id: "nao-existe".into(),
        };
        assert!(
            matches!(ed.edit(fantasma), Err(crate::EngineError::NotFound(id)) if id == "nao-existe")
        );
        Ok(())
    }

    #[test]
    fn elenco_minimo_e_transferencia() -> R {
        let mut ed = editor()?;
        let gols = goleiros(&ed, "monte-farol");
        // leva goleiros para outro clube ate faltar no de origem
        for id in &gols {
            let (_, j, _) = ed.jogador(id).ok_or("jogador")?;
            let jogador = j.clone();
            ed.edit(PackEdit::Jogador {
                clube: "porto-zimbro".into(),
                junior: false,
                jogador,
            })?;
        }
        assert!(goleiros(&ed, "monte-farol").is_empty());
        assert_eq!(goleiros(&ed, "porto-zimbro").len(), gols.len() * 2);
        let erro = ed.problema().ok_or("devia faltar goleiro")?;
        assert!(
            erro.contains("monte-farol") && erro.contains("GOL"),
            "{erro}"
        );
        assert!(
            matches!(ed.exportar(), Err(crate::EngineError::Pack(uaifoot_pack::PackError::InvalidSquadComposition { clube, .. })) if clube == "monte-farol")
        );
        Ok(())
    }

    #[test]
    fn criar_gera_slug_estavel_e_pack_valido() -> R {
        let mut ed = editor()?;
        assert_eq!(
            ed.edit(PackEdit::NovoClube {
                nome: "Novo Clube".into()
            })?,
            "novo-clube"
        );
        assert_eq!(
            ed.edit(PackEdit::NovoClube {
                nome: " novo  clube! ".into()
            })?,
            "novo-clube-2"
        );
        assert_eq!(ed.problema(), None);
        let novo = |nome: &str| PackEdit::NovoJogador {
            clube: "novo-clube".into(),
            nome: nome.into(),
            posicao: Position::Ca,
        };
        assert_eq!(ed.edit(novo("Zé Gol"))?, "jog-ze-gol");
        assert_eq!(ed.edit(novo("Ze Gol"))?, "jog-ze-gol-2");
        assert!(
            matches!(ed.edit(novo("  ")), Err(crate::EngineError::InvalidState(m)) if m.contains("ao menos uma letra"))
        );
        assert_eq!(ed.problema(), None);
        let (_, j, _) = ed.jogador("jog-ze-gol").ok_or("criado")?;
        assert_eq!(natural(j), Some(Position::Ca));
        assert!(ed.idade(j).is_some());
        Ok(())
    }

    fn sample() -> Result<PackEditor, Box<dyn std::error::Error>> {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sample");
        let (bytes, _) = build_pack(&crate::storage::read_pack_dir(&dir)?)?;
        Ok(PackEditor::open(&bytes)?)
    }

    /// O editor aponta o mesmo erro que o `pack validate` sobre os mesmos fontes.
    fn mesmo_erro_do_validate(ed: &PackEditor, trecho: &str) -> R {
        let erro = ed.problema().ok_or("devia ter erro")?;
        assert!(erro.contains(trecho), "{erro}");
        let cli = build_pack(ed.arquivos()).err().ok_or("validate aceitou")?;
        assert_eq!(cli.to_string(), erro);
        Ok(())
    }

    #[test]
    fn competicao_valida_igual_ao_pack_validate() -> R {
        let mut ed = sample()?;
        let original = ed.competicao("serie-a").cloned().ok_or("serie-a")?;

        // participantes e desempates validos: sem erro
        let mut def = original.clone();
        def.participantes.swap(0, 1);
        if let Some(StageDef::League(l)) = def.fases.first_mut() {
            l.desempates.swap(1, 2);
            l.turnos = Turnos::Unico;
        }
        ed.edit(PackEdit::Competicao(def))?;
        assert_eq!(ed.problema(), None);

        // vaga que aponta para a propria fase: ciclo
        let mut def = original.clone();
        if let Some(StageDef::League(l)) = def.fases.first_mut() {
            l.entrada = EntrySource::FromOutcome {
                comp_id: "serie-a".into(),
                stage_idx: 0,
                from_rank: 1,
                to_rank: 20,
            };
        }
        ed.edit(PackEdit::Competicao(def))?;
        mesmo_erro_do_validate(&ed, "cycle_detected")?;

        // vaga de uma competicao que nao existe: sem origem
        let mut def = original.clone();
        if let Some(StageDef::League(l)) = def.fases.first_mut() {
            l.entrada = EntrySource::FromOutcome {
                comp_id: "nao-existe".into(),
                stage_idx: 0,
                from_rank: 1,
                to_rank: 20,
            };
        }
        ed.edit(PackEdit::Competicao(def))?;
        mesmo_erro_do_validate(&ed, "unresolved_slot")?;

        // zona alem do numero de clubes (o primeiro erro e o das vagas
        // continentais que saem dessas zonas)
        let mut def = original.clone();
        if let Some(StageDef::League(l)) = def.fases.first_mut()
            && let Some(z) = l.zonas.last_mut()
        {
            z.to_pos = 25;
        }
        ed.edit(PackEdit::Competicao(def))?;
        mesmo_erro_do_validate(&ed, "invalido")?;

        // clube a menos que as vagas fixas
        let mut def = original.clone();
        def.participantes.pop();
        ed.edit(PackEdit::Competicao(def))?;
        mesmo_erro_do_validate(&ed, "invalid_def")?;

        ed.edit(PackEdit::Competicao(original))?;
        assert_eq!(ed.problema(), None);
        Ok(())
    }

    #[test]
    fn slug_estavel_sem_acento_e_sem_colisao() -> R {
        assert_eq!(slug("  São João  da Barra! ")?, "sao-joao-da-barra");
        assert!(
            matches!(slug("!!!"), Err(crate::EngineError::InvalidState(m)) if m.contains("ao menos uma letra"))
        );
        assert_eq!(livre("a", |x| x == "a" || x == "a-2"), "a-3");
        Ok(())
    }
}
