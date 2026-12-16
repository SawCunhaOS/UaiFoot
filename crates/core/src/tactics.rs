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
        let mut time = Setores {
            meio: encaixe,
            ataque: encaixe,
            defesa: encaixe,
        };
        if let Some(&pesos) = regras.posturas.get(&e.posture) {
            time = time.com(pesos);
        }
        for estilo in &e.styles {
            if let Some(&pesos) = regras.estilos.get(estilo) {
                time = time.com(pesos);
            }
        }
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
        }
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
/// todos os titulares aptos e do clube e so adversarios marcados.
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
    check_estrutura(world, clube, e)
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

/// Tira de `livres` quem mais rende na posicao com a condicao de hoje; empate,
/// o menor ID.
fn tirar_melhor(world: &World, livres: &mut Livres, posicao: Position) -> Option<PlayerId> {
    let (indice, _) = livres.iter().enumerate().max_by_key(|(_, (id, p))| {
        let forca = u32::from(forca_efetiva_posicao(p, posicao, &world.regras_jogadores));
        let nota = forca * fator_condicao(p.estado.condicao);
        (nota, Reverse(*id))
    })?;
    Some(livres.remove(indice).0)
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
/// nunca entram; sem goleiro apto, um jogador de linha vai para o gol; faltando
/// gente, a escalacao sai incompleta, e sem ninguem nao ha escalacao.
// ponytail: guloso, posicao a posicao; atribuicao otima se o XI sair ruim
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
    let lugares = std::iter::once(None).chain(formacao.celulas.iter().copied().map(Some));
    let mut starters = Vec::with_capacity(TITULARES);
    for celula in lugares.take(regras.leis.jogadores_em_campo.into()) {
        let Some(posicao) = posicao_na_grade(&regras.tatica, celula) else {
            return Err(CoreError::InvalidLineup {
                clube: clube.0,
                motivo: "formacao fora da grade",
            });
        };
        let Some(id) = tirar_melhor(world, &mut livres, posicao) else {
            break;
        };
        starters.push(GridSlotAssignment::novo(id, celula));
    }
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
/// Ninguem e sugerido duas vezes, e goleiro so troca com goleiro.
pub fn sugestao_rodizio(
    world: &World,
    clube: ClubId,
    escalacao: &Escalacao,
    regras: &RegrasTatica,
) -> Result<Vec<Rodizio>, CoreError> {
    let limite = regras.condicao_rodizio;
    let mut reservas = aptos(world, clube)?;
    reservas.retain(|&(id, _)| escalacao.starters.iter().all(|s| s.jogador != id));
    let (descansados, mut cansados): (Livres, Livres) = reservas
        .into_iter()
        .partition(|(_, p)| p.estado.condicao >= limite);
    let goleiro = |p: &Player| p.setor() == Some(Setor::Goleiro);
    let (mut goleiros, mut linha): (Livres, Livres) =
        descansados.into_iter().partition(|(_, p)| goleiro(p));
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
        let livres = if posicao == Position::Gol {
            &mut goleiros
        } else {
            &mut linha
        };
        sugestoes[indice].entra = tirar_melhor(world, livres, posicao);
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
                p.estado.condicao > condicao && goleiro(p) == (posicao == Position::Gol)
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
                let Some(id) = tirar_melhor(world, &mut livres, posicao) else {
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

/// Os inscritos: os titulares nas posicoes da grade e, no banco, um goleiro e
/// os melhores aptos que sobram. `None` se a escalacao nao cabe na grade.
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
    // o melhor goleiro que sobrou tem lugar garantido
    if let Some(i) = livres
        .iter()
        .position(|(_, p)| p.setor() == Some(Setor::Goleiro))
    {
        let goleiro = livres.remove(i);
        livres.insert(0, goleiro);
    }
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
            None => tirar_melhor(world, &mut livres, posicao).ok_or_else(|| nao_cabe(clube))?,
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

/// Os inscritos da escalacao automatica, na primeira formacao das regras.
pub fn escalar_automatico(
    world: &World,
    clube: ClubId,
    regras: &RuleSet,
) -> Result<Lineup, CoreError> {
    let vazia = Lineup {
        clube,
        titulares: Vec::new(),
        reservas: Vec::new(),
        tatica: None,
    };
    let Some((escalacao, _)) = autoescalar(world, clube, regras, None)? else {
        return Ok(vazia);
    };
    Ok(inscrever(world, clube, regras, escalacao)?.unwrap_or(vazia))
}

/// Os inscritos do clube para um jogo hoje: a escalacao definida, com quem
/// ficou inelegivel trocado pelo melhor apto (AD-16); sem definicao, ou se ela
/// nao cabe na grade destas regras, a automatica.
pub fn escalar(world: &World, clube: ClubId, regras: &RuleSet) -> Result<Lineup, CoreError> {
    if let Some(definida) = &world.clubes.get(clube)?.escalacao {
        let ajustada = ajustar(world, clube, regras, definida.clone(), None)?;
        if let Some(escalacao) = ajustada
            && let Some(lineup) = inscrever(world, clube, regras, escalacao)?
        {
            return Ok(lineup);
        }
    }
    escalar_automatico(world, clube, regras)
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
        if let Some(id) = tirar_melhor(world, &mut livres, posicao) {
            starters.push(GridSlotAssignment::novo(id, slot.celula));
        }
    }
    // sem ninguem para o gol, o ultimo da lista vai para la
    if starters.iter().all(|s| s.celula.is_some())
        && let Some(ultimo) = starters.last_mut()
    {
        ultimo.celula = None;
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
