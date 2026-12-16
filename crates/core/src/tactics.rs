//! Tatica: a escalacao do tecnico, a posicao real de cada celula da grade, o
//! encaixe das formacoes, a escalacao automatica, o rodizio e a numeracao.
//! Os numeros do balanceamento moram em [`RegrasTatica`].

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
pub use uaifoot_rules::{
    Celula, Formation, FormationId, Funcao, PesosSetores, PlayStyle, Posture, RegrasTatica,
};
use uaifoot_rules::{Position, RuleSet};

use crate::match_sim::state::{em_campo, fator_condicao, fator_moral, notas_dos_setores};
use crate::{Club, ClubId, CoreError, Lineup, Player, PlayerId, Setor, UserCommand, World};
use crate::{apto, forca_efetiva_posicao};

pub mod posicoes;

use posicoes::{Classe, Urgencia, melhor_para};

/// Titulares de uma escalacao definida pelo usuario.
const TITULARES: usize = 11;
/// Reservas que o engine inscreve.
const RESERVAS: usize = 12;
const NEUTRO: u32 = 10_000;

/// A tatica de um clube.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Escalacao {
    pub formation: FormationId,
    pub posture: Posture,
    /// No maximo um de cada grupo: marcacao, saida de bola, corredor e
    /// contra-ataque.
    pub styles: Vec<PlayStyle>,
    pub starters: Vec<GridSlotAssignment>,
    pub captain: PlayerId,
    pub takers: SetPieceTakers,
}

/// Um titular e o seu lugar.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct GridSlotAssignment {
    pub jogador: PlayerId,
    /// `None`: o goleiro.
    pub celula: Option<Celula>,
    pub funcao: Funcao,
    pub instrucoes: Vec<Instrucao>,
}

impl Escalacao {
    /// O atleta e titular, capitao ou cobrador?
    pub fn usa(&self, jogador: PlayerId) -> bool {
        self.captain == jogador
            || self.starters.iter().any(|s| s.jogador == jogador)
            || self.takers.penaltis.contains(&jogador)
            || self.takers.falta == Some(jogador)
            || self.takers.escanteio == Some(jogador)
    }
}

impl GridSlotAssignment {
    pub(crate) fn novo(jogador: PlayerId, celula: Option<Celula>) -> Self {
        Self {
            jogador,
            celula,
            funcao: Funcao::Padrao,
            instrucoes: Vec::new(),
        }
    }
}

/// Instrucao individual. Entra no save pelo indice: so acrescente no fim.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum Instrucao {
    SubirAoAtaque,
    FicarNaDefesa,
    /// Um adversario, no maximo um por titular. O custo ao marcador vale
    /// sempre; o efeito no marcado, so com os dois em campo (e nunca no
    /// goleiro).
    Marcar(PlayerId),
}

/// Os cobradores. Vazio ou `None`: o motor escolhe o melhor em campo.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct SetPieceTakers {
    /// Na ordem de preferencia, tambem a da disputa de penaltis.
    pub penaltis: Vec<PlayerId>,
    pub falta: Option<PlayerId>,
    pub escanteio: Option<PlayerId>,
}

/// Sugestao de poupar um titular cansado.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rodizio {
    pub sai: PlayerId,
    pub posicao: Position,
    /// `None`: nao ha reserva descansado.
    pub entra: Option<PlayerId>,
}

/// A posicao real de quem esta em `celula`; `None` fora da grade.
pub fn posicao_na_grade(regras: &RegrasTatica, celula: Option<Celula>) -> Option<Position> {
    let Some(celula) = celula else {
        return Some(Position::Gol);
    };
    regras
        .grade
        .get(usize::from(celula.row))?
        .get(usize::from(celula.col))
        .copied()
}

/// O fator de `formacao` contra `adversaria`, em pontos-base: o encaixe do
/// conjunto de regras, com o bonus (nunca o onus) ampliado pela Tatica do
/// tecnico.
pub fn fator_encaixe(
    regras: &RegrasTatica,
    formacao: &FormationId,
    adversaria: &FormationId,
    tatica: u8,
) -> u32 {
    let encaixe = regras
        .encaixes
        .get(formacao)
        .and_then(|contra| contra.get(adversaria))
        .map_or(0, |&v| i64::from(v));
    let amplia = if encaixe > 0 {
        i64::from(NEUTRO) + i64::from(tatica) * i64::from(regras.tatica_bps_por_ponto)
    } else {
        i64::from(NEUTRO)
    };
    let fator = i64::from(NEUTRO) + encaixe * amplia / i64::from(NEUTRO);
    u32::try_from(fator.max(0)).unwrap_or(NEUTRO)
}

/// Multiplicadores de setor ja combinados, em pontos-base.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Setores {
    pub meio: u32,
    pub ataque: u32,
    pub defesa: u32,
}

impl Default for Setores {
    fn default() -> Self {
        Self {
            meio: NEUTRO,
            ataque: NEUTRO,
            defesa: NEUTRO,
        }
    }
}

impl Setores {
    fn com(self, pesos: PesosSetores) -> Self {
        let vezes = |a: u32, b: u16| (u64::from(a) * u64::from(b) / u64::from(NEUTRO)) as u32;
        Self {
            meio: vezes(self.meio, pesos.meio),
            ataque: vezes(self.ataque, pesos.ataque),
            defesa: vezes(self.defesa, pesos.defesa),
        }
    }
}

/// A tatica de um time numa partida, resolvida no apito inicial. O padrao e
/// neutro.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct TaticaEmJogo {
    /// Encaixe, postura e estilos.
    time: Setores,
    /// Funcao e instrucoes de cada titular; quem entra depois joga no padrao.
    individuais: BTreeMap<PlayerId, Setores>,
    /// O capitao e o bonus enquanto ele esta em campo.
    capitao: Option<(PlayerId, u32)>,
    /// Corredor preferido (`true`: laterais) e o peso.
    concentracao: Option<(bool, u32)>,
    /// (marcador, marcado).
    marcacoes: Vec<(PlayerId, PlayerId)>,
    pub marcacao_bps: u16,
    pub penaltis: Vec<PlayerId>,
    pub falta: Option<PlayerId>,
    pub escanteio: Option<PlayerId>,
    /// O encaixe e os pesos dos estilos, para refazer `time` quando a postura
    /// muda no meio do jogo.
    encaixe: u32,
    estilos: Vec<PesosSetores>,
    /// Os pesos de cada postura das regras.
    posturas: BTreeMap<Posture, PesosSetores>,
    /// A postura de agora; `None` sem escalacao (neutra).
    pub postura: Option<Posture>,
    /// A postura do apito (ou da ultima mudanca do tecnico): a base das
    /// reacoes da IA ao placar.
    pub postura_base: Option<Posture>,
}

/// `encaixe` nos tres setores, com a postura e os estilos, nesta ordem (a
/// ordem dos arredondamentos e a do apito).
fn combinar(encaixe: u32, postura: Option<&PesosSetores>, estilos: &[PesosSetores]) -> Setores {
    let mut time = Setores {
        meio: encaixe,
        ataque: encaixe,
        defesa: encaixe,
    };
    if let Some(&pesos) = postura {
        time = time.com(pesos);
    }
    for &pesos in estilos {
        time = time.com(pesos);
    }
    time
}

impl TaticaEmJogo {
    /// A tatica de `lineup` contra `adversario`. Sem tecnico no mundo, o
    /// encaixe nao e ampliado.
    pub fn new(world: &World, regras: &RegrasTatica, lineup: &Lineup, adversario: &Lineup) -> Self {
        let Some(e) = &lineup.tatica else {
            return Self::default();
        };
        let tatica_do_tecnico = world
            .clubes
            .get(lineup.clube)
            .and_then(|c| world.tecnicos.get(c.tecnico))
            .map_or(0, |t| t.tatica);
        let encaixe = adversario.tatica.as_ref().map_or(NEUTRO, |outra| {
            fator_encaixe(regras, &e.formation, &outra.formation, tatica_do_tecnico)
        });
        let estilos: Vec<PesosSetores> = e
            .styles
            .iter()
            .filter_map(|estilo| regras.estilos.get(estilo).copied())
            .collect();
        let time = combinar(encaixe, regras.posturas.get(&e.posture), &estilos);
        let concentracao = e.styles.iter().find_map(|estilo| match estilo {
            PlayStyle::AtacarPeloMeio => Some(false),
            PlayStyle::AtacarPelasLaterais => Some(true),
            _ => None,
        });
        let mut individuais = BTreeMap::new();
        let mut marcacoes = Vec::new();
        for slot in &e.starters {
            let mut setores = Setores::default();
            if let Some(&pesos) = regras.funcoes.get(&slot.funcao) {
                setores = setores.com(pesos);
            }
            for &instrucao in &slot.instrucoes {
                setores = setores.com(match instrucao {
                    Instrucao::SubirAoAtaque => regras.subir_ao_ataque,
                    Instrucao::FicarNaDefesa => regras.ficar_na_defesa,
                    Instrucao::Marcar(alvo) => {
                        marcacoes.push((slot.jogador, alvo));
                        regras.marcador
                    }
                });
            }
            individuais.insert(slot.jogador, setores);
        }
        let capitao = world.jogadores.get(e.captain).ok().map(|p| {
            let lideranca = u32::from(p.atributos.mentais.lideranca);
            (e.captain, u32::from(regras.capitao_bps) * lideranca / 99)
        });
        Self {
            time,
            individuais,
            capitao,
            concentracao: concentracao.map(|c| (c, u32::from(regras.concentracao_bps))),
            marcacoes,
            marcacao_bps: regras.marcacao_bps,
            penaltis: e.takers.penaltis.clone(),
            falta: e.takers.falta,
            escanteio: e.takers.escanteio,
            encaixe,
            estilos,
            posturas: regras.posturas.clone(),
            postura: Some(e.posture),
            postura_base: Some(e.posture),
        }
    }

    /// Troca a postura no meio do jogo (a IA reagindo ao placar), mantendo o
    /// encaixe e os estilos. Sem escalacao (neutra), nao muda nada.
    pub fn mudar_postura(&mut self, postura: Posture) {
        if self.postura.is_none() {
            return;
        }
        self.time = combinar(self.encaixe, self.posturas.get(&postura), &self.estilos);
        self.postura = Some(postura);
    }

    /// Os fatores do time com `em_campo` jogando.
    pub fn do_time(&self, mut em_campo: impl Iterator<Item = PlayerId>) -> Setores {
        let bonus = self
            .capitao
            .filter(|&(capitao, _)| em_campo.any(|id| id == capitao))
            .map_or(0, |(_, bonus)| bonus);
        let com = |v: u32| (u64::from(v) * u64::from(NEUTRO + bonus) / u64::from(NEUTRO)) as u32;
        Setores {
            meio: com(self.time.meio),
            ataque: com(self.time.ataque),
            defesa: com(self.time.defesa),
        }
    }

    /// Os fatores de um jogador na `posicao`.
    pub fn do_jogador(&self, id: PlayerId, posicao: Position) -> Setores {
        let mut setores = self.individuais.get(&id).copied().unwrap_or_default();
        if let Some((laterais, bps)) = self.concentracao {
            let lateral = matches!(
                posicao,
                Position::Ld | Position::Le | Position::Ala | Position::Pd | Position::Pe
            );
            let fator = if lateral == laterais {
                NEUTRO + bps
            } else {
                NEUTRO.saturating_sub(bps)
            };
            setores.ataque =
                (u64::from(setores.ataque) * u64::from(fator) / u64::from(NEUTRO)) as u32;
        }
        setores
    }

    /// Os adversarios que tem um marcador entre os `em_campo`.
    pub fn marcados(&self, em_campo: impl Iterator<Item = PlayerId>) -> BTreeSet<PlayerId> {
        if self.marcacoes.is_empty() {
            return BTreeSet::new();
        }
        let em_campo: BTreeSet<PlayerId> = em_campo.collect();
        self.marcacoes
            .iter()
            .filter(|(marcador, _)| em_campo.contains(marcador))
            .map(|&(_, alvo)| alvo)
            .collect()
    }
}

/// Por que um titular nao pode jogar pelo clube hoje. E a regra unica da
/// escalacao valida: [`check_escalacao`] (o comando que grava a escalacao), o
/// apito do pre-jogo e as views leem dela.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Impedimento {
    /// Saiu do clube (vendido, emprestado, dispensado).
    ForaDoClube,
    Lesionado,
    Suspenso,
    /// Servindo a selecao na data.
    Convocado,
}

/// O que impede `jogador` de jogar por `clube` hoje; `None`: pode. Com mais de
/// um motivo, vale o primeiro na ordem de [`Impedimento`].
pub fn impedimento(
    world: &World,
    clube: ClubId,
    jogador: PlayerId,
) -> Result<Option<Impedimento>, CoreError> {
    let club = world.clubes.get(clube)?;
    let p = world.jogadores.get(jogador)?;
    // lesao e suspensao valem a partir do seu `desde`, como em `apto`
    let vale = |desde: Option<crate::Date>| desde.is_none_or(|d| d <= world.data);
    let e = &p.estado;
    Ok(if !do_clube(club, jogador) {
        Some(Impedimento::ForaDoClube)
    } else if e.lesao > 0 && vale(e.lesao_desde) {
        Some(Impedimento::Lesionado)
    } else if e.suspensao > 0 && vale(e.suspensao_desde) {
        Some(Impedimento::Suspenso)
    } else if !disponivel(world, club, jogador, p) {
        Some(Impedimento::Convocado)
    } else {
        None
    })
}

/// `jogador` e do clube e pode jogar por ele hoje?
pub fn elegivel(world: &World, clube: ClubId, jogador: PlayerId) -> Result<bool, CoreError> {
    Ok(impedimento(world, clube, jogador)?.is_none())
}

/// Pode jogar hoje pelo clube: apto e, fora da selecao, nao convocado.
fn disponivel(world: &World, clube: &Club, id: PlayerId, p: &Player) -> bool {
    apto(p, world.data) && (clube.selecao.is_some() || !world.convocado(id, world.data))
}

fn do_clube(clube: &Club, id: PlayerId) -> bool {
    clube.profissionais.contains(&id) || clube.juniores.contains(&id)
}

/// A escalacao pode ser gravada hoje? A estrutura de [`check_estrutura`], com
/// todos os titulares aptos e do clube, so adversarios marcados e nenhuma
/// trava de posicao ([`posicoes::validar_escalacao`]).
pub fn check_escalacao(world: &World, clube: ClubId, e: &Escalacao) -> Result<(), CoreError> {
    let club = world.clubes.get(clube)?;
    for slot in &e.starters {
        let id = slot.jogador;
        if !elegivel(world, clube, id)? {
            return Err(CoreError::PlayerIneligible { jogador: id.0 });
        }
        for &instrucao in &slot.instrucoes {
            if let Instrucao::Marcar(alvo) = instrucao {
                world.jogadores.get(alvo)?;
                if do_clube(club, alvo) {
                    return Err(CoreError::InvalidLineup {
                        clube: clube.0,
                        motivo: "so se marca um adversario",
                    });
                }
            }
        }
    }
    check_estrutura(world, clube, e)?;
    // goleiro na linha ou linha no gol tendo alternativa (pedido de 16/12/2026)
    if let Some(trava) = posicoes::travas_de_posicao(world, clube, e)? {
        return Err(CoreError::InvalidLineup {
            clube: clube.0,
            motivo: trava.motivo_da_trava(),
        });
    }
    Ok(())
}

/// A escalacao e coerente em si, sem olhar quem esta apto ou no clube (isso
/// muda depois de gravada). Basta caber na grade e nas formacoes de um dos
/// conjuntos de regras do mundo.
pub fn check_estrutura(world: &World, clube: ClubId, e: &Escalacao) -> Result<(), CoreError> {
    let erro = |motivo| {
        Err(CoreError::InvalidLineup {
            clube: clube.0,
            motivo,
        })
    };
    if e.starters.len() != TITULARES {
        return erro("sao 11 titulares");
    }
    let mut titulares = BTreeSet::new();
    for slot in &e.starters {
        if !titulares.insert(slot.jogador) {
            return erro("jogador repetido");
        }
        let instrucoes: BTreeSet<_> = slot.instrucoes.iter().collect();
        if instrucoes.len() != slot.instrucoes.len()
            || (instrucoes.contains(&Instrucao::SubirAoAtaque)
                && instrucoes.contains(&Instrucao::FicarNaDefesa))
        {
            return erro("instrucoes repetidas ou contraditorias");
        }
        let marcados = instrucoes
            .iter()
            .filter(|i| matches!(i, Instrucao::Marcar(_)));
        if marcados.count() > 1 {
            return erro("cada titular marca no maximo um adversario");
        }
    }
    if e.starters.iter().filter(|s| s.celula.is_none()).count() != 1 {
        return erro("e exatamente um goleiro");
    }
    let celulas: BTreeSet<Celula> = e.starters.iter().filter_map(|s| s.celula).collect();
    if celulas.len() != TITULARES - 1 {
        return erro("dois jogadores na mesma celula");
    }
    let na_grade = |r: &RuleSet, c: Celula| posicao_na_grade(&r.tatica, Some(c)).is_some();
    if let Some(&fora) = celulas
        .iter()
        .find(|&&c| !world.regras.values().any(|r| na_grade(r, c)))
    {
        return Err(CoreError::InvalidGridCell {
            col: fora.col,
            row: fora.row,
        });
    }
    let cabe = world.regras.values().any(|r| {
        r.tatica.formacoes.iter().any(|f| f.id == e.formation)
            && celulas.iter().all(|&c| na_grade(r, c))
    });
    if !cabe {
        return erro("formacao desconhecida ou celula fora da grade");
    }
    let grupos: BTreeSet<u8> = e.styles.iter().map(|&s| grupo_do_estilo(s)).collect();
    if grupos.len() != e.styles.len() {
        return erro("estilos repetidos ou contraditorios");
    }
    let penaltis: BTreeSet<&PlayerId> = e.takers.penaltis.iter().collect();
    if penaltis.len() != e.takers.penaltis.len() {
        return erro("cobrador de penalti repetido");
    }
    let funcoes = e
        .takers
        .penaltis
        .iter()
        .chain(&e.takers.falta)
        .chain(&e.takers.escanteio)
        .chain([&e.captain]);
    if !funcoes.into_iter().all(|id| titulares.contains(id)) {
        return erro("capitao e cobradores precisam ser titulares");
    }
    Ok(())
}

/// Os estilos de um mesmo grupo se excluem: os tipos de marcacao, os de saida
/// de bola, o contra-ataque e os corredores.
pub(crate) fn grupo_do_estilo(estilo: PlayStyle) -> u8 {
    match estilo {
        PlayStyle::MarcacaoAlta | PlayStyle::MarcacaoMedia | PlayStyle::MarcacaoBaixa => 0,
        PlayStyle::ToqueCurto | PlayStyle::BolaLonga => 1,
        PlayStyle::ContraAtaque => 2,
        PlayStyle::AtacarPeloMeio | PlayStyle::AtacarPelasLaterais => 3,
    }
}

/// `jogador` e do clube e `numero` esta em `1..=99`?
pub fn check_camisa(
    world: &World,
    clube: ClubId,
    jogador: PlayerId,
    numero: u8,
) -> Result<(), CoreError> {
    if !do_clube(world.clubes.get(clube)?, jogador) {
        return Err(CoreError::PlayerIneligible { jogador: jogador.0 });
    }
    if !(1..=99).contains(&numero) {
        return Err(CoreError::InvalidShirtNumber { numero });
    }
    Ok(())
}

/// A camisa gravada de `jogador` e valida e so dele na `numeracao` do clube?
pub fn check_numeracao(
    world: &World,
    clube: ClubId,
    numeracao: &BTreeMap<PlayerId, u8>,
    jogador: PlayerId,
    numero: u8,
) -> Result<(), CoreError> {
    check_camisa(world, clube, jogador, numero)?;
    if numeracao
        .iter()
        .any(|(&dono, &n)| n == numero && dono != jogador)
    {
        return Err(CoreError::DuplicateShirtNumber {
            clube: clube.0,
            numero,
        });
    }
    Ok(())
}

/// Da a camisa `numero` a `jogador`. Se ela tem dono, os dois permutam: o dono
/// fica com a antiga de `jogador`, ou sem camisa se ele nao tinha nenhuma.
pub fn permutar_numero(numeracao: &mut BTreeMap<PlayerId, u8>, jogador: PlayerId, numero: u8) {
    let antigo = numeracao.remove(&jogador);
    let dono = numeracao
        .iter()
        .find(|&(_, &n)| n == numero)
        .map(|(&id, _)| id);
    if let Some(dono) = dono {
        match antigo {
            Some(antigo) => numeracao.insert(dono, antigo),
            None => numeracao.remove(&dono),
        };
    }
    numeracao.insert(jogador, numero);
}

/// A numeracao do clube como estara depois dos comandos ainda na fila.
pub fn numeracao_prevista(
    world: &World,
    clube: ClubId,
) -> Result<BTreeMap<PlayerId, u8>, CoreError> {
    let mut numeracao = world.clubes.get(clube)?.numeracao.clone();
    for comando in &world.comandos_do_usuario {
        if let &UserCommand::DefinirNumero {
            clube: c,
            jogador,
            numero,
        } = comando
            && c == clube
        {
            permutar_numero(&mut numeracao, jogador, numero);
        }
    }
    Ok(numeracao)
}

/// A escalacao do clube como estara depois dos comandos ainda na fila.
pub fn escalacao_prevista(world: &World, clube: ClubId) -> Result<Option<&Escalacao>, CoreError> {
    let gravada = world.clubes.get(clube)?.escalacao.as_ref();
    let na_fila = world
        .comandos_do_usuario
        .iter()
        .rev()
        .find_map(|c| match c {
            UserCommand::DefinirEscalacao {
                clube: c,
                escalacao,
            } if *c == clube => Some(escalacao),
            _ => None,
        });
    Ok(na_fila.or(gravada))
}

/// Poe `jogador` em `celula` (`None`: o gol). Titular em lugar ocupado permuta
/// os dois; reserva toma o lugar de um titular. Os demais titulares que ficaram
/// inelegiveis sao trocados pelo melhor apto (AD-16), para a escalacao poder
/// ser gravada.
pub fn mover_na_grade(
    world: &World,
    clube: ClubId,
    regras: &RuleSet,
    mut e: Escalacao,
    jogador: PlayerId,
    celula: Option<Celula>,
) -> Result<Escalacao, CoreError> {
    if let Some(c) = celula
        && posicao_na_grade(&regras.tatica, celula).is_none()
    {
        return Err(CoreError::InvalidGridCell {
            col: c.col,
            row: c.row,
        });
    }
    if !elegivel(world, clube, jogador)? {
        return Err(CoreError::PlayerIneligible { jogador: jogador.0 });
    }
    let erro = |motivo| CoreError::InvalidLineup {
        clube: clube.0,
        motivo,
    };
    let origem = e.starters.iter().position(|s| s.jogador == jogador);
    let destino = e.starters.iter().position(|s| s.celula == celula);
    // quem o usuario acabou de tirar nao volta para outra vaga
    let barrado = match (origem, destino) {
        (None, Some(d)) => Some(e.starters[d].jogador),
        _ => None,
    };
    match (origem, destino) {
        (Some(o), Some(d)) => {
            let antiga = e.starters[o].celula;
            e.starters[d].celula = antiga;
            e.starters[o].celula = celula;
        }
        (Some(o), None) => {
            if e.starters[o].celula.is_none() {
                return Err(erro("o gol nao pode ficar vazio"));
            }
            e.starters[o].celula = celula;
        }
        (None, Some(d)) => e.starters[d] = GridSlotAssignment::novo(jogador, celula),
        (None, None) => return Err(erro("reserva entra no lugar de um titular")),
    }
    ajustar(world, clube, regras, e, barrado)?.ok_or_else(|| erro("a escalacao nao cabe na grade"))
}

type Livres<'a> = Vec<(PlayerId, &'a Player)>;

/// Os profissionais aptos hoje.
fn aptos(world: &World, clube: ClubId) -> Result<Livres<'_>, CoreError> {
    let mut livres = Vec::new();
    let club = world.clubes.get(clube)?;
    for &id in &club.profissionais {
        let p = world.jogadores.get(id)?;
        if disponivel(world, club, id, p) {
            livres.push((id, p));
        }
    }
    Ok(livres)
}

/// Tira de `livres` o melhor para a posicao pela [`posicoes::melhor_para`]
/// na `urgencia`, com a condicao de hoje; empate, o menor ID.
fn tirar_melhor(
    world: &World,
    livres: &mut Livres,
    posicao: Position,
    urgencia: Urgencia,
) -> Option<PlayerId> {
    let id = melhor_para(world, livres, posicao, urgencia, |_, p| p.estado.condicao)?;
    let indice = livres.iter().position(|l| l.0 == id)?;
    Some(livres.remove(indice).0)
}

/// Uma vaga da escalacao que precisa ser preenchida: o gol por
/// [`Urgencia::GolVazio`]; a linha por [`Urgencia::Obrigatoria`] e, so se nao
/// sobrou jogador de linha, por emergencia (goleiro na linha), para o time nao
/// ir a campo com menos.
fn preencher(world: &World, livres: &mut Livres, posicao: Position) -> Option<PlayerId> {
    tirar_melhor(world, livres, posicao, Urgencia::GolVazio).or_else(|| {
        let id = posicoes::melhor_ate(world, livres, posicao, Classe::Emergencia, |_, p| {
            p.estado.condicao
        })?;
        let indice = livres.iter().position(|l| l.0 == id)?;
        Some(livres.remove(indice).0)
    })
}

fn capitao(world: &World, titulares: &[GridSlotAssignment]) -> Option<PlayerId> {
    titulares
        .iter()
        .filter_map(|s| {
            let p = world.jogadores.get(s.jogador).ok()?;
            Some((p.atributos.mentais.lideranca, Reverse(s.jogador)))
        })
        .max()
        .map(|(_, Reverse(id))| id)
}

/// O melhor XI apto pela condicao atual na `formacao` pedida (sem ela, ou
/// desconhecida, a primeira das regras), com a sugestao de rodizio. Juniores
/// nunca entram; o gol primeiro (sem goleiro apto, o de linha que mais rende
/// no gol) e as vagas de linha da mais escassa a mais farta, cada uma pela
/// [`posicoes::melhor_para`]; faltando gente, a escalacao sai incompleta, e
/// sem ninguem nao ha escalacao.
// ponytail: guloso por escassez; atribuicao otima se o XI sair ruim
pub fn autoescalar(
    world: &World,
    clube: ClubId,
    regras: &RuleSet,
    formacao: Option<&FormationId>,
) -> Result<Option<(Escalacao, Vec<Rodizio>)>, CoreError> {
    let formacoes = &regras.tatica.formacoes;
    let Some(formacao) = formacoes
        .iter()
        .find(|f| Some(&f.id) == formacao)
        .or(formacoes.first())
    else {
        return Err(CoreError::InvalidLineup {
            clube: clube.0,
            motivo: "o conjunto de regras nao tem formacoes",
        });
    };
    let mut livres = aptos(world, clube)?;
    let celulas = std::iter::once(None).chain(formacao.celulas.iter().copied().map(Some));
    let mut lugares = Vec::with_capacity(TITULARES);
    for celula in celulas.take(regras.leis.jogadores_em_campo.into()) {
        let Some(posicao) = posicao_na_grade(&regras.tatica, celula) else {
            return Err(CoreError::InvalidLineup {
                clube: clube.0,
                motivo: "formacao fora da grade",
            });
        };
        lugares.push((celula, posicao));
    }
    // o gol primeiro; depois as vagas com menos candidatos que encaixam (3.2.3),
    // para o unico lateral esquerdo nao ser gasto no meio
    let rules = &world.regras_jogadores;
    let encaixam = |pos| {
        livres
            .iter()
            .filter(|(_, p)| posicoes::classe(p, pos, rules) <= Classe::Boa)
            .count()
    };
    let mut ordem: Vec<(bool, usize, usize)> = lugares
        .iter()
        .enumerate()
        .map(|(i, &(celula, pos))| (celula.is_some(), encaixam(pos), i))
        .collect();
    ordem.sort_unstable();
    let mut escolhidos: Vec<Option<GridSlotAssignment>> = vec![None; lugares.len()];
    for (.., i) in ordem {
        let (celula, posicao) = lugares[i];
        if let Some(id) = preencher(world, &mut livres, posicao) {
            escolhidos[i] = Some(GridSlotAssignment::novo(id, celula));
        }
    }
    let starters: Vec<GridSlotAssignment> = escolhidos.into_iter().flatten().collect();
    let Some(captain) = capitao(world, &starters) else {
        return Ok(None);
    };
    let escalacao = Escalacao {
        formation: formacao.id.clone(),
        posture: Posture::Equilibrada,
        styles: Vec::new(),
        starters,
        captain,
        takers: SetPieceTakers::default(),
    };
    let rodizio = sugestao_rodizio(world, clube, &escalacao, &regras.tatica)?;
    Ok(Some((escalacao, rodizio)))
}

/// Para cada titular abaixo da condicao de rodizio, o reserva descansado que
/// mais rende no lugar dele. Faltando descansados, as vagas que sobram ficam
/// com os mais condicionados (o proprio titular, se ninguem esta melhor).
/// Ninguem e sugerido duas vezes, e so entra quem serve na posicao
/// ([`Urgencia::Opcional`]: goleiro so com goleiro).
pub fn sugestao_rodizio(
    world: &World,
    clube: ClubId,
    escalacao: &Escalacao,
    regras: &RegrasTatica,
) -> Result<Vec<Rodizio>, CoreError> {
    let limite = regras.condicao_rodizio;
    let mut reservas = aptos(world, clube)?;
    reservas.retain(|&(id, _)| escalacao.starters.iter().all(|s| s.jogador != id));
    let (mut descansados, mut cansados): (Livres, Livres) = reservas
        .into_iter()
        .partition(|(_, p)| p.estado.condicao >= limite);
    // os cansados, na ordem da escalacao
    let mut sugestoes = Vec::new();
    let mut condicoes = Vec::new();
    for slot in &escalacao.starters {
        let condicao = world.jogadores.get(slot.jogador)?.estado.condicao;
        if condicao >= limite {
            continue;
        }
        let Some(posicao) = posicao_na_grade(regras, slot.celula) else {
            continue;
        };
        condicoes.push((condicao, sugestoes.len()));
        sugestoes.push(Rodizio {
            sai: slot.jogador,
            posicao,
            entra: None,
        });
    }
    // o mais cansado escolhe primeiro, entre os descansados e entre os demais
    condicoes.sort_unstable();
    for &(_, indice) in &condicoes {
        let posicao = sugestoes[indice].posicao;
        sugestoes[indice].entra =
            tirar_melhor(world, &mut descansados, posicao, Urgencia::Opcional);
    }
    for (condicao, indice) in condicoes {
        let sugestao = &mut sugestoes[indice];
        if sugestao.entra.is_some() {
            continue;
        }
        let posicao = sugestao.posicao;
        let melhor = cansados
            .iter()
            .enumerate()
            .filter(|(_, (_, p))| {
                p.estado.condicao > condicao
                    && posicoes::classe(p, posicao, &world.regras_jogadores) <= Classe::Aceitavel
            })
            .max_by_key(|(_, (id, p))| {
                let forca = forca_efetiva_posicao(p, posicao, &world.regras_jogadores);
                (p.estado.condicao, forca, Reverse(*id))
            })
            .map(|(i, _)| i);
        sugestao.entra = melhor.map(|i| cansados.remove(i).0);
    }
    Ok(sugestoes)
}

/// Uma mudanca na tatica; o resto da escalacao fica como esta.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AjusteTatico {
    Formacao(FormationId),
    Postura(Posture),
    /// Ligar um estilo desliga o outro do mesmo grupo.
    Estilo {
        estilo: PlayStyle,
        ativo: bool,
    },
    Capitao(PlayerId),
    Falta(Option<PlayerId>),
    Escanteio(Option<PlayerId>),
    /// A ordem inteira dos cobradores de penalti.
    Penaltis(Vec<PlayerId>),
    Funcao {
        jogador: PlayerId,
        funcao: Funcao,
    },
    Instrucoes {
        jogador: PlayerId,
        instrucoes: Vec<Instrucao>,
    },
}

fn nao_cabe(clube: ClubId) -> CoreError {
    CoreError::InvalidLineup {
        clube: clube.0,
        motivo: "a escalacao nao cabe na grade",
    }
}

/// A escalacao como pode ir a campo hoje (AD-16).
fn em_condicoes(
    world: &World,
    clube: ClubId,
    regras: &RuleSet,
    e: Escalacao,
) -> Result<Escalacao, CoreError> {
    ajustar(world, clube, regras, e, None)?.ok_or_else(|| nao_cabe(clube))
}

/// `e` com o `ajuste`. A validade do resultado e de [`check_escalacao`].
pub fn definir_tatica(
    world: &World,
    clube: ClubId,
    regras: &RuleSet,
    e: Escalacao,
    ajuste: AjusteTatico,
) -> Result<Escalacao, CoreError> {
    let mut e = em_condicoes(world, clube, regras, e)?;
    let erro = |motivo| CoreError::InvalidLineup {
        clube: clube.0,
        motivo,
    };
    match ajuste {
        AjusteTatico::Formacao(id) => {
            let formacao = regras.tatica.formacoes.iter().find(|f| f.id == id);
            let formacao = formacao.ok_or_else(|| erro("formacao desconhecida"))?;
            // `em_condicoes` deixa o goleiro na frente
            let mut linha: Vec<GridSlotAssignment> = e
                .starters
                .iter()
                .filter(|s| s.celula.is_some())
                .cloned()
                .collect();
            e.starters.retain(|s| s.celula.is_none());
            // ponytail: guloso, celula a celula, como a escalacao automatica
            for &celula in &formacao.celulas {
                let Some(posicao) = posicao_na_grade(&regras.tatica, Some(celula)) else {
                    return Err(erro("formacao fora da grade"));
                };
                let mut livres = Vec::with_capacity(linha.len());
                for s in &linha {
                    livres.push((s.jogador, world.jogadores.get(s.jogador)?));
                }
                let Some(id) = preencher(world, &mut livres, posicao) else {
                    break;
                };
                if let Some(i) = linha.iter().position(|s| s.jogador == id) {
                    let mut slot = linha.remove(i);
                    slot.celula = Some(celula);
                    e.starters.push(slot);
                }
            }
            if !linha.is_empty() {
                return Err(erro("a formacao nao comporta os titulares"));
            }
            e.formation = id;
        }
        AjusteTatico::Postura(postura) => e.posture = postura,
        AjusteTatico::Estilo { estilo, ativo } => {
            if ativo {
                let grupo = grupo_do_estilo(estilo);
                e.styles.retain(|&s| grupo_do_estilo(s) != grupo);
                e.styles.push(estilo);
            } else {
                e.styles.retain(|&s| s != estilo);
            }
        }
        AjusteTatico::Capitao(id) => e.captain = id,
        AjusteTatico::Falta(id) => e.takers.falta = id,
        AjusteTatico::Escanteio(id) => e.takers.escanteio = id,
        AjusteTatico::Penaltis(mut ordem) => {
            // a tela ainda lista quem `em_condicoes` acabou de trocar
            ordem.retain(|&id| e.starters.iter().any(|s| s.jogador == id));
            e.takers.penaltis = ordem;
        }
        AjusteTatico::Funcao { jogador, funcao } => {
            let slot = e.starters.iter_mut().find(|s| s.jogador == jogador);
            slot.ok_or_else(|| erro("so titular tem funcao"))?.funcao = funcao;
        }
        AjusteTatico::Instrucoes {
            jogador,
            instrucoes,
        } => {
            let slot = e.starters.iter_mut().find(|s| s.jogador == jogador);
            slot.ok_or_else(|| erro("so titular tem instrucoes"))?
                .instrucoes = instrucoes;
        }
    }
    Ok(e)
}

/// A escalacao automatica pela condicao na formacao de `atual`, mantendo a
/// tatica do time e, de quem continua titular, funcao, instrucoes, bracadeira e
/// cobrancas.
pub fn escalacao_automatica(
    world: &World,
    clube: ClubId,
    regras: &RuleSet,
    atual: &Escalacao,
) -> Result<Escalacao, CoreError> {
    let (mut nova, _) = autoescalar(world, clube, regras, Some(&atual.formation))?
        .ok_or_else(|| nao_cabe(clube))?;
    nova.posture = atual.posture;
    nova.styles.clone_from(&atual.styles);
    for slot in &mut nova.starters {
        if let Some(antes) = atual.starters.iter().find(|a| a.jogador == slot.jogador) {
            slot.funcao = antes.funcao;
            slot.instrucoes.clone_from(&antes.instrucoes);
        }
    }
    nova.takers = atual.takers.clone();
    if nova.starters.iter().any(|s| s.jogador == atual.captain) {
        nova.captain = atual.captain;
    }
    // so limpa os cobradores que sairam
    em_condicoes(world, clube, regras, nova)
}

/// `atual` com o [`sugestao_rodizio`] aplicado, e o plano seguido.
pub fn aplicar_rodizio(
    world: &World,
    clube: ClubId,
    regras: &RuleSet,
    atual: Escalacao,
) -> Result<(Escalacao, Vec<Rodizio>), CoreError> {
    let mut e = em_condicoes(world, clube, regras, atual)?;
    let plano = sugestao_rodizio(world, clube, &e, &regras.tatica)?;
    for troca in &plano {
        let slot = e.starters.iter_mut().find(|s| s.jogador == troca.sai);
        if let (Some(slot), Some(entra)) = (slot, troca.entra) {
            *slot = GridSlotAssignment::novo(entra, slot.celula);
        }
    }
    Ok((em_condicoes(world, clube, regras, e)?, plano))
}

/// Os titulares na ordem em que cobram penalti: os designados e, depois, os
/// demais do melhor ao pior, o goleiro por ultimo.
pub fn ordem_penaltis(world: &World, e: &Escalacao) -> Result<Vec<PlayerId>, CoreError> {
    let mut fila = Vec::with_capacity(e.starters.len());
    for slot in &e.starters {
        let p = world.jogadores.get(slot.jogador)?;
        let ordem = e.takers.penaltis.iter().position(|&id| id == slot.jogador);
        let nota = 2 * u16::from(p.atributos.tecnicos.finalizacao)
            + u16::from(p.atributos.mentais.decisao)
            + u16::from(p.atributos.mentais.temperamento);
        fila.push((
            ordem.unwrap_or(usize::MAX),
            slot.celula.is_none(),
            Reverse(nota),
            slot.jogador,
        ));
    }
    fila.sort_unstable();
    Ok(fila.into_iter().map(|(.., id)| id).collect())
}

/// A forca do time, `0..=100`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ForcaTime {
    pub geral: u8,
    pub defesa: u8,
    pub meio: u8,
    pub ataque: u8,
}

/// A forca com que a escalacao iria a campo hoje: familiaridade, moral,
/// condicao e tatica, pelas mesmas contas da partida, sem mando, sorte do dia
/// nem encaixe contra o adversario.
pub fn forca_do_time(
    world: &World,
    clube: ClubId,
    regras: &RuleSet,
    escalacao: Escalacao,
) -> Result<ForcaTime, CoreError> {
    let e = em_condicoes(world, clube, regras, escalacao)?;
    let mut titulares = Vec::with_capacity(e.starters.len());
    for slot in &e.starters {
        let posicao = posicao_na_grade(&regras.tatica, slot.celula);
        titulares.push((posicao.ok_or_else(|| nao_cabe(clube))?, slot.jogador));
    }
    let lineup = Lineup {
        clube,
        titulares,
        reservas: Vec::new(),
        tatica: Some(e),
    };
    let neutro = Lineup {
        clube,
        titulares: Vec::new(),
        reservas: Vec::new(),
        tatica: None,
    };
    let tatica = TaticaEmJogo::new(world, &regras.tatica, &lineup, &neutro);
    let mut jogadores = Vec::with_capacity(lineup.titulares.len());
    for &(posicao, id) in &lineup.titulares {
        let estado = &world.jogadores.get(id)?.estado;
        let fatores = [
            fator_moral(estado.moral),
            fator_condicao(estado.condicao),
            NEUTRO,
            NEUTRO,
            NEUTRO,
        ];
        jogadores.push(em_campo(world, id, posicao, fatores, NEUTRO, false)?);
    }
    let em_campo_max = regras.leis.jogadores_em_campo;
    let [meio, ataque, defesa, goleiro] = notas_dos_setores(&tatica, &jogadores, em_campo_max);
    let nota = |bps: u32| ((bps + 50) / 100).min(100) as u8;
    Ok(ForcaTime {
        geral: nota((meio + ataque + defesa + goleiro) / 4),
        defesa: nota(defesa),
        meio: nota(meio),
        ataque: nota(ataque),
    })
}

/// O setor de uma posicao da grade (`ALA` conta como defesa, como em
/// [`Setor::natural`]).
fn setor_da_posicao(posicao: Position) -> Setor {
    match posicao {
        Position::Gol => Setor::Goleiro,
        Position::Zag | Position::Ld | Position::Le | Position::Ala => Setor::Defesa,
        Position::Vol | Position::Mc | Position::Mei => Setor::Meio,
        Position::Pd | Position::Pe | Position::Sa | Position::Ca => Setor::Ataque,
    }
}

/// Os inscritos: os titulares nas posicoes da grade e, no banco, um goleiro,
/// um reserva de cada setor de linha do XI e os melhores aptos que sobram. `None` se a escalacao nao cabe na grade.
fn inscrever(
    world: &World,
    clube: ClubId,
    regras: &RuleSet,
    escalacao: Escalacao,
) -> Result<Option<Lineup>, CoreError> {
    let mut titulares = Vec::with_capacity(escalacao.starters.len());
    for slot in &escalacao.starters {
        let Some(posicao) = posicao_na_grade(&regras.tatica, slot.celula) else {
            return Ok(None);
        };
        titulares.push((posicao, slot.jogador));
    }
    let mut livres = aptos(world, clube)?;
    livres.retain(|&(id, _)| titulares.iter().all(|t| t.1 != id));
    let forca = |p: &Player, posicao| forca_efetiva_posicao(p, posicao, &world.regras_jogadores);
    livres.sort_by_key(|(id, p)| {
        let melhor = Position::ALL.map(|pos| forca(p, pos)).into_iter().max();
        (Reverse(melhor), *id)
    });
    // lugar garantido, nesta ordem: o melhor goleiro que sobrou e o melhor
    // reserva de cada setor de linha do XI (3.2.3), depois os melhores
    let setores_do_xi: Vec<Setor> = [Setor::Defesa, Setor::Meio, Setor::Ataque]
        .into_iter()
        .filter(|&setor| {
            titulares
                .iter()
                .any(|t| t.0 != Position::Gol && setor_da_posicao(t.0) == setor)
        })
        .collect();
    let mut garantidos = Vec::new();
    for setor in std::iter::once(Setor::Goleiro).chain(setores_do_xi) {
        if let Some(i) = livres.iter().position(|(_, p)| p.setor() == Some(setor)) {
            garantidos.push(livres.remove(i));
        }
    }
    livres.splice(0..0, garantidos);
    // story 11.2: estrangeiros por partida; os titulares vêm primeiro
    let pais = world.clubes.get(clube)?.pais;
    let estrangeiro = |id: PlayerId| world.jogadores.get(id).is_ok_and(|p| p.pais != pais);
    let mut vagas = usize::from(regras.mercado.estrangeiros_por_jogo)
        .saturating_sub(titulares.iter().filter(|t| estrangeiro(t.1)).count());
    let reservas = livres
        .iter()
        .map(|&(id, _)| id)
        .filter(|&id| {
            if !estrangeiro(id) {
                return true;
            }
            let cabe = vagas > 0;
            vagas = vagas.saturating_sub(1);
            cabe
        })
        .take(RESERVAS)
        .collect();
    Ok(Some(Lineup {
        clube,
        titulares,
        reservas,
        tatica: Some(escalacao),
    }))
}

/// Versao do arquivo `.uaitactic.json` que este motor le e escreve.
pub const VERSAO_TATICA: u32 = 1;

/// Uma tatica portavel (story 21.3, AD-26), o conteudo do `.uaitactic.json`.
/// Os jogadores sao preferencias: quem nao esta apto no clube que importa
/// cede o lugar a escolha automatica.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaticaPortavel {
    pub versao: u32,
    pub formacao: FormationId,
    pub postura: Posture,
    pub estilos: Vec<PlayStyle>,
    /// O goleiro (`celula: None`) e os 10 de linha.
    pub lugares: Vec<LugarPortavel>,
    pub capitao: Option<PlayerId>,
    /// Na ordem de preferencia.
    pub penaltis: Vec<PlayerId>,
    pub falta: Option<PlayerId>,
    pub escanteio: Option<PlayerId>,
}

/// Um lugar da [`TaticaPortavel`].
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LugarPortavel {
    pub celula: Option<Celula>,
    pub jogador: Option<PlayerId>,
    pub funcao: Funcao,
    /// Sem `Marcar`: o adversario muda de um jogo para outro.
    pub instrucoes: Vec<Instrucao>,
}

fn sem_marcacao(instrucoes: &[Instrucao]) -> Vec<Instrucao> {
    let mut v = instrucoes.to_vec();
    v.retain(|i| !matches!(i, Instrucao::Marcar(_)));
    v
}

impl From<&Escalacao> for TaticaPortavel {
    fn from(e: &Escalacao) -> Self {
        Self {
            versao: VERSAO_TATICA,
            formacao: e.formation.clone(),
            postura: e.posture,
            estilos: e.styles.clone(),
            lugares: e
                .starters
                .iter()
                .map(|s| LugarPortavel {
                    celula: s.celula,
                    jogador: Some(s.jogador),
                    funcao: s.funcao,
                    instrucoes: sem_marcacao(&s.instrucoes),
                })
                .collect(),
            capitao: Some(e.captain),
            penaltis: e.takers.penaltis.clone(),
            falta: e.takers.falta,
            escanteio: e.takers.escanteio,
        }
    }
}

/// A escalacao do clube montada a partir de `t`, entrada nao confiavel:
/// formacao, postura, estilos, funcoes e instrucoes de cada lugar valem como
/// estao; o jogador de cada lugar, so se apto no clube hoje, senao entra o
/// melhor apto. Capitao e cobradores fora do time caem para o automatico. O
/// resultado passa por [`check_escalacao`].
pub fn aplicar_tatica_portavel(
    world: &World,
    clube: ClubId,
    regras: &RuleSet,
    t: &TaticaPortavel,
) -> Result<Escalacao, CoreError> {
    let erro = |motivo| CoreError::InvalidLineup {
        clube: clube.0,
        motivo,
    };
    if t.versao != VERSAO_TATICA {
        return Err(erro("versao de tatica desconhecida"));
    }
    if !regras.tatica.formacoes.iter().any(|f| f.id == t.formacao) {
        return Err(erro("formacao desconhecida"));
    }
    if t.lugares.len() != TITULARES {
        return Err(erro("sao 11 titulares"));
    }
    let mut livres = aptos(world, clube)?;
    // os pedidos primeiro, para a escolha automatica nao toma-los
    let pedidos: Vec<Option<PlayerId>> = t
        .lugares
        .iter()
        .map(|l| {
            let i = livres.iter().position(|&(id, _)| Some(id) == l.jogador)?;
            Some(livres.remove(i).0)
        })
        .collect();
    let mut starters = Vec::with_capacity(TITULARES);
    for (lugar, pedido) in t.lugares.iter().zip(pedidos) {
        let posicao = posicao_na_grade(&regras.tatica, lugar.celula)
            .ok_or_else(|| erro("celula fora da grade"))?;
        let jogador = match pedido {
            Some(id) => id,
            None => preencher(world, &mut livres, posicao).ok_or_else(|| nao_cabe(clube))?,
        };
        starters.push(GridSlotAssignment {
            jogador,
            celula: lugar.celula,
            funcao: lugar.funcao,
            instrucoes: sem_marcacao(&lugar.instrucoes),
        });
    }
    let em_campo = |id: &PlayerId| starters.iter().any(|s| s.jogador == *id);
    let captain = match t.capitao.filter(em_campo) {
        Some(id) => id,
        None => capitao(world, &starters).ok_or_else(|| nao_cabe(clube))?,
    };
    let mut vistos = BTreeSet::new();
    let mut penaltis = t.penaltis.clone();
    penaltis.retain(|id| em_campo(id) && vistos.insert(*id));
    let takers = SetPieceTakers {
        penaltis,
        falta: t.falta.filter(em_campo),
        escanteio: t.escanteio.filter(em_campo),
    };
    let e = Escalacao {
        formation: t.formacao.clone(),
        posture: t.postura,
        styles: t.estilos.clone(),
        starters,
        captain,
        takers,
    };
    check_escalacao(world, clube, &e)?;
    Ok(e)
}

/// O adversario de um jogo, para a IA montar o time contra ele.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Contra {
    pub adversario: ClubId,
    /// `1` mandante, `-1` visitante, `0` campo neutro.
    pub mando: i8,
}

/// Os inscritos da escalacao automatica, na primeira formacao das regras.
pub fn escalar_automatico(
    world: &World,
    clube: ClubId,
    regras: &RuleSet,
) -> Result<Lineup, CoreError> {
    escalar_automatico_contra(world, clube, regras, None)
}

/// Os inscritos da escalacao automatica; com o adversario, na formacao e na
/// postura que a IA escolhe para o jogo ([`escolher_formacao_ia`],
/// [`postura_pre_jogo`]).
pub fn escalar_automatico_contra(
    world: &World,
    clube: ClubId,
    regras: &RuleSet,
    contra: Option<Contra>,
) -> Result<Lineup, CoreError> {
    let vazia = Lineup {
        clube,
        titulares: Vec::new(),
        reservas: Vec::new(),
        tatica: None,
    };
    let escolhida = match contra {
        Some(contra) => plano_da_ia(world, clube, regras, contra)?,
        None => autoescalar(world, clube, regras, None)?.map(|(e, _)| e),
    };
    let Some(escalacao) = escolhida else {
        return Ok(vazia);
    };
    Ok(inscrever(world, clube, regras, escalacao)?.unwrap_or(vazia))
}

/// A forca media do XI de `e` nas posicoes da grade, `0..=100`.
fn forca_media_xi(world: &World, regras: &RuleSet, e: &Escalacao) -> Result<i16, CoreError> {
    let mut soma = 0u32;
    for slot in &e.starters {
        let p = world.jogadores.get(slot.jogador)?;
        if let Some(pos) = posicao_na_grade(&regras.tatica, slot.celula) {
            soma += u32::from(forca_efetiva_posicao(p, pos, &world.regras_jogadores));
        }
    }
    let n = e.starters.len().max(1) as u32;
    Ok((soma / n / 100) as i16)
}

/// A formacao da IA para o jogo (3.2.3, item 4): a preferida do tecnico, se o
/// elenco a preenche sem nenhuma vaga `Ruim` ou pior; senao, entre as
/// formacoes das regras, a de maior soma de forcas do XI vezes o encaixe
/// contra a formacao prevista do adversario (a gravada dele, ou a primeira
/// das regras); empate pela ordem das regras. Devolve a escalacao montada.
pub fn escolher_formacao_ia(
    world: &World,
    clube: ClubId,
    regras: &RuleSet,
    adversaria: &FormationId,
) -> Result<Option<Escalacao>, CoreError> {
    let club = world.clubes.get(clube)?;
    let tecnico = world.tecnicos.get(club.tecnico).ok();
    let rules = &world.regras_jogadores;
    let sem_vaga_ruim = |e: &Escalacao| -> Result<bool, CoreError> {
        for slot in &e.starters {
            let p = world.jogadores.get(slot.jogador)?;
            if let Some(pos) = posicao_na_grade(&regras.tatica, slot.celula)
                && posicoes::classe(p, pos, rules) >= Classe::Ruim
            {
                return Ok(false);
            }
        }
        Ok(true)
    };
    let preferida = tecnico.and_then(|t| t.ficha.as_ref().map(|f| &f.formacao_preferida));
    if let Some(preferida) = preferida
        && regras.tatica.formacoes.iter().any(|f| f.id == *preferida)
        && let Some((e, _)) = autoescalar(world, clube, regras, Some(preferida))?
        && e.formation == *preferida
        && sem_vaga_ruim(&e)?
    {
        return Ok(Some(e));
    }
    let tatica = tecnico.map_or(0, |t| t.tatica);
    let mut melhor: Option<(u64, Escalacao)> = None;
    for formacao in &regras.tatica.formacoes {
        let Some((e, _)) = autoescalar(world, clube, regras, Some(&formacao.id))? else {
            continue;
        };
        let mut soma = 0u64;
        for slot in &e.starters {
            let p = world.jogadores.get(slot.jogador)?;
            if let Some(pos) = posicao_na_grade(&regras.tatica, slot.celula) {
                soma += u64::from(forca_efetiva_posicao(p, pos, rules));
            }
        }
        let encaixe = fator_encaixe(&regras.tatica, &formacao.id, adversaria, tatica);
        let nota = soma * u64::from(encaixe) / u64::from(NEUTRO);
        // so troca por uma estritamente melhor: o empate fica com a anterior
        if melhor.as_ref().is_none_or(|(n, _)| nota > *n) {
            melhor = Some((nota, e));
        }
    }
    Ok(melhor.map(|(_, e)| e))
}

/// A postura da IA antes do apito (3.2.3, item 5), pela diferenca `d` das
/// forcas medias (`0..=100`) ja com o mando (+3 em casa, -3 fora).
pub fn postura_pre_jogo(d: i16, mando: i8) -> Posture {
    match d {
        10.. => Posture::Ofensiva,
        4.. => Posture::Equilibrada,
        -9.. if mando >= 0 => Posture::Equilibrada,
        -9.. => Posture::Defensiva,
        -15.. => Posture::Defensiva,
        _ => Posture::Retranca,
    }
}

/// A escalacao da IA contra `contra`: a formacao escolhida e a postura pela
/// forca dos dois e o mando.
fn plano_da_ia(
    world: &World,
    clube: ClubId,
    regras: &RuleSet,
    contra: Contra,
) -> Result<Option<Escalacao>, CoreError> {
    let gravada = world.clubes.get(contra.adversario)?.escalacao.as_ref();
    let adversaria = match gravada {
        Some(e) => e.formation.clone(),
        None => match regras.tatica.formacoes.first() {
            Some(f) => f.id.clone(),
            None => return Ok(None),
        },
    };
    let Some(mut e) = escolher_formacao_ia(world, clube, regras, &adversaria)? else {
        return Ok(None);
    };
    let propria = forca_media_xi(world, regras, &e)?;
    let outra = match autoescalar(world, contra.adversario, regras, Some(&adversaria))? {
        Some((x, _)) => forca_media_xi(world, regras, &x)?,
        None => 0,
    };
    let d = propria - outra + 3 * i16::from(contra.mando);
    e.posture = postura_pre_jogo(d, contra.mando);
    Ok(Some(e))
}

/// Os inscritos do clube para um jogo hoje: a escalacao definida, com quem
/// ficou inelegivel trocado pelo melhor apto (AD-16); sem definicao, ou se ela
/// nao cabe na grade destas regras, a automatica.
pub fn escalar(world: &World, clube: ClubId, regras: &RuleSet) -> Result<Lineup, CoreError> {
    escalar_contra(world, clube, regras, None)
}

/// Como [`escalar`]; sem escalacao definida, a IA monta o time contra o
/// adversario.
pub fn escalar_contra(
    world: &World,
    clube: ClubId,
    regras: &RuleSet,
    contra: Option<Contra>,
) -> Result<Lineup, CoreError> {
    if let Some(definida) = &world.clubes.get(clube)?.escalacao {
        let ajustada = ajustar(world, clube, regras, definida.clone(), None)?;
        if let Some(escalacao) = ajustada
            && let Some(lineup) = inscrever(world, clube, regras, escalacao)?
        {
            return Ok(lineup);
        }
    }
    escalar_automatico_contra(world, clube, regras, contra)
}

/// A escalacao definida como pode ir a campo hoje; `barrado` nao preenche vaga.
fn ajustar(
    world: &World,
    clube: ClubId,
    regras: &RuleSet,
    mut e: Escalacao,
    barrado: Option<PlayerId>,
) -> Result<Option<Escalacao>, CoreError> {
    let club = world.clubes.get(clube)?;
    // o goleiro primeiro: e o ultimo lugar que pode ficar vago
    e.starters.sort_by_key(|s| s.celula.is_some());
    e.starters.truncate(regras.leis.jogadores_em_campo.into());
    let elegivel = |id| {
        do_clube(club, id)
            && world
                .jogadores
                .get(id)
                .is_ok_and(|p| disponivel(world, club, id, p))
    };
    let mantidos: BTreeSet<PlayerId> = e
        .starters
        .iter()
        .map(|s| s.jogador)
        .filter(|&id| elegivel(id))
        .collect();
    let mut livres = aptos(world, clube)?;
    livres.retain(|&(id, _)| !mantidos.contains(&id) && Some(id) != barrado);
    let mut starters = Vec::with_capacity(e.starters.len());
    for slot in e.starters {
        if mantidos.contains(&slot.jogador) {
            starters.push(slot);
            continue;
        }
        let Some(posicao) = posicao_na_grade(&regras.tatica, slot.celula) else {
            return Ok(None);
        };
        if let Some(id) = preencher(world, &mut livres, posicao) {
            starters.push(GridSlotAssignment::novo(id, slot.celula));
        }
    }
    // sem ninguem para o gol, vai para la o titular que mais rende no gol (3.2.4)
    if starters.iter().all(|s| s.celula.is_some()) {
        let no_gol = |s: &GridSlotAssignment| {
            world.jogadores.get(s.jogador).map_or(0, |p| {
                forca_efetiva_posicao(p, Position::Gol, &world.regras_jogadores)
            })
        };
        let melhor = starters
            .iter_mut()
            .max_by_key(|s| (no_gol(s), Reverse(s.jogador)));
        if let Some(melhor) = melhor {
            melhor.celula = None;
        }
    }
    let em_campo = |id: &PlayerId| starters.iter().any(|s| s.jogador == *id);
    if !em_campo(&e.captain) {
        let Some(novo) = capitao(world, &starters) else {
            return Ok(None);
        };
        e.captain = novo;
    }
    e.takers.penaltis.retain(em_campo);
    e.takers.falta = e.takers.falta.filter(em_campo);
    e.takers.escanteio = e.takers.escanteio.filter(em_campo);
    e.starters = starters;
    Ok(Some(e))
}

#[cfg(test)]
mod tests;
