//! O campo 2D da partida ao vivo: so apresentacao (FR-49, FR-64). Cada titular
//! vira um disco na celula da grade tatica que ocupa, deslocado pela postura.
//! Os lances do motor entram numa fila e sao encenados um de cada vez: antes de
//! um chute a bola chega ao autor por passes curtos entre setores vizinhos, e o
//! lugar do lance segue a funcao de quem o faz.
//!
//! Coordenadas em % do campo: x 0 = gol do mandante, 100 = gol do visitante;
//! y 0 = topo da tela. "Profundidade" `d` e o x no referencial de quem ataca:
//! 0 = proprio gol, 100 = gol rival.

use std::collections::{BTreeSet, VecDeque};

use bevy::math::Vec2;
use uaifoot_engine::dto::{PostureDto, TacticsPlayerDto};

/// `(lado, indice)` de um disco; lado 0 = mandante.
pub type Slot = (usize, usize);

/// Um titular: `cell` e `(row, col)` da grade (`row` 0 junto ao proprio gol,
/// `col` 0 a esquerda de quem ataca); `None` no goleiro.
#[derive(Clone, Debug)]
pub struct Member {
    pub id: u32,
    /// A posicao da celula (`LD`, `ZAG`, ...) ou, sem celula, a natural.
    pub pos: String,
    pub num: String,
    pub cell: Option<(u8, u8)>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Role {
    Gk,
    /// Zagueiro: na area rival so em bola parada.
    Cb,
    /// Lateral ou ala: ataca pelo proprio lado.
    Back,
    Mid,
    /// Ponta: pelo proprio lado, fechando para o meio.
    Wide,
    /// Centroavante ou segundo atacante: pelo centro.
    Fw,
}

impl Role {
    fn of(pos: &str) -> Self {
        match pos {
            "GOL" => Self::Gk,
            "ZAG" => Self::Cb,
            "LD" | "LE" | "ALA" => Self::Back,
            "VOL" | "MC" | "MEI" => Self::Mid,
            "PE" | "PD" => Self::Wide,
            _ => Self::Fw,
        }
    }

    /// 0 gol, 1 defesa, 2 meio, 3 ataque.
    const fn sector(self) -> usize {
        match self {
            Self::Gk => 0,
            Self::Cb | Self::Back => 1,
            Self::Mid => 2,
            Self::Wide | Self::Fw => 3,
        }
    }
}

/// O titular como o campo o ve: a celula e a posicao dela, se houver.
pub fn member(p: &TacticsPlayerDto) -> Member {
    Member {
        id: p.id,
        pos: p
            .slot
            .as_ref()
            .map_or_else(|| p.pos.clone(), |s| s.pos.clone()),
        num: p.shirt_number.map(|n| n.to_string()).unwrap_or_default(),
        cell: p
            .slot
            .as_ref()
            .and_then(|s| s.cell.as_ref())
            .map(|c| (c.row, c.col)),
    }
}

/// Quanto a postura empurra o bloco, em % do campo.
pub const fn posture_shift(p: &PostureDto) -> f32 {
    match p {
        PostureDto::Retranca => -8.0,
        PostureDto::Defensiva => -4.0,
        PostureDto::Equilibrada => 0.0,
        PostureDto::Ofensiva => 4.0,
        PostureDto::TudoAoAtaque => 8.0,
    }
}

/// x no referencial do lado: `d` 0 = proprio gol, 100 = gol rival.
fn depth(side: usize, d: f32) -> f32 {
    if side == 0 { d } else { 100.0 - d }
}

/// Direcao de ataque do lado: +1 mandante, -1 visitante.
fn dir(side: usize) -> f32 {
    if side == 0 { 1.0 } else { -1.0 }
}

/// Como uma tela espalha a formacao no campo, em %: `x` e o corredor (0 = a
/// lateral esquerda de quem ataca), `y` a profundidade (0 = o proprio gol).
/// A linha da grade do pack (`row` 0 junto ao gol) da a profundidade, e a
/// funcao da o corredor; o lado direito (colunas acima do meio) e o espelho.
/// Valores conferidos com as faixas reais de `Docs/formacoes-referencia.md`
/// (§6 e §7, StatsBomb, 708 jogos).
#[derive(Clone, Copy, Debug)]
pub struct Spread {
    /// Profundidade do goleiro.
    pub keeper: f32,
    /// Profundidade da linha 0 e da ultima linha da grade.
    pub rows: (f32, f32),
    /// Quanto LE e LD sobem sobre a linha deles.
    pub backs_up: f32,
    /// Quanto MC e ALA da linha 3 sobem.
    pub mids_up: (f32, f32),
    /// Quanto PE e PD da ultima linha recuam (ficam atras do CA).
    pub wings_back: f32,
    /// Quanto o zagueiro do eixo (linha de 3) recua.
    pub center_back_down: f32,
    /// Corredor do MC e do CA fora do eixo (o resto e igual nas telas).
    pub inner: (f32, f32),
    /// Corredores pela coluna da grade, da primeira a ultima, no lugar dos
    /// da funcao: o minicampo da gaveta (MEI no corredor do MC).
    pub lanes: Option<(f32, f32)>,
}

/// Campo em pe da Tatica e da substituicao, como o `pitch_v` do prototipo
/// (`08-tatica`): goleiro a 0,9 da altura, zaga perto de 0,73 com os laterais
/// 4 acima, CA a 0,2 e pontas 6 atras dele. MC a 35/65 (dentro de todas as
/// faixas) para dois nomes vizinhos do 5-3-2 caberem; CA a 40/60.
pub const TACTICS: Spread = Spread {
    keeper: 10.0,
    rows: (14.0, 80.0),
    backs_up: 4.0,
    mids_up: (0.0, 0.0),
    wings_back: 6.0,
    center_back_down: 0.0,
    inner: (35.0, 40.0),
    lanes: None,
};

/// O minicampo da gaveta "Editar time" (270 x 400 do prototipo, decisao 10
/// de 16/12/2026): as profundidades da Tatica num campo mais baixo e os
/// corredores pela coluna da grade, de 15 a 85% (com 5 colunas, a cada
/// 17,5%: as etiquetas de 46 px com a fonte de 12 px nao se cobrem nas 8
/// formacoes; `gaveta_sem_sobreposicao_nas_formacoes`).
pub const DRAWER: Spread = Spread {
    keeper: 8.0,
    // 15% (60 px) entre as linhas: a camisa, o nome e a linha de condicao
    // somam 59 px
    rows: (11.0, 86.0),
    backs_up: 0.0,
    mids_up: (0.0, 0.0),
    wings_back: 0.0,
    center_back_down: 0.0,
    inner: (35.0, 40.0),
    lanes: Some((15.0, 85.0)),
};

/// Campo deitado ao vivo, como o `LIVE_433` do prototipo: linhas em
/// `25 + 8,5 * row`, goleiro a 8, laterais 10 acima da zaga (o prototipo
/// usa 12; com 10 o LE nao toca o ALA espelhado do 4-4-2) e pontas 4 atras
/// do CA. O MC e o ALA da linha 3 sobem 2,5 e 2 (o prototipo usa 55 no MC;
/// 53 cabe tambem nas faixas do 4-4-2 e do 5-3-2) para nao cair em cima do
/// MC espelhado do rival.
pub const LIVE: Spread = Spread {
    keeper: 8.0,
    rows: (25.0, 67.5),
    backs_up: 10.0,
    mids_up: (2.5, 2.0),
    wings_back: 4.0,
    // o ZAG do eixo a 28 (faixa 21-40) nao toca o CA rival, que fica a 32,5
    center_back_down: 5.5,
    inner: (38.0, 42.0),
    lanes: None,
};

impl Spread {
    /// `(corredor, profundidade)` da funcao `pos` na celula `(row, col)` de
    /// uma grade `(linhas, colunas)`; `None` e o gol.
    pub fn spot(&self, pos: &str, cell: Option<(u8, u8)>, grid: (u8, u8)) -> Vec2 {
        match cell {
            Some((r, c)) => self.at(pos, f32::from(r), f32::from(c), grid),
            None => Vec2::new(50.0, self.keeper),
        }
    }

    /// Como [`Spread::spot`], com linha e coluna fracionarias.
    fn at(&self, pos: &str, row: f32, col: f32, grid: (u8, u8)) -> Vec2 {
        let last_row = f32::from(grid.0.max(2) - 1);
        let last_col = f32::from(grid.1.max(1) - 1);
        let row = row.min(last_row);
        let center = (col * 2.0 - last_col).abs() < 0.01;
        let mut d = self.rows.0 + row * (self.rows.1 - self.rows.0) / last_row;
        d += match pos {
            "LE" | "LD" => self.backs_up,
            "MC" if row == 3.0 => self.mids_up.0,
            "ALA" if row == 3.0 => self.mids_up.1,
            "PE" | "PD" if row == last_row => -self.wings_back,
            "ZAG" if center => -self.center_back_down,
            _ => 0.0,
        };
        // o corredor do lado esquerdo; a direita e o espelho
        let edge = col == 0.0 || col == last_col;
        let left = match pos {
            _ if center => 50.0,
            "LE" | "LD" => 14.0,
            "ALA" => 17.0,
            // o prototipo ao vivo usa 20; 21 cabe na faixa do 3-4-3
            "PE" | "PD" => 21.0,
            "ZAG" => 29.0,
            "VOL" => 40.0,
            "CA" => self.inner.1,
            _ if edge => 17.0,
            _ => self.inner.0,
        };
        let lane = if col * 2.0 > last_col {
            100.0 - left
        } else {
            left
        };
        let lane = match self.lanes {
            Some((a, b)) => a + col * (b - a) / last_col.max(1.0),
            None => lane,
        };
        Vec2::new(lane, d)
    }
}

/// Distancia minima entre os centros de dois discos do mesmo time, em px da
/// tela: o disco de 26 px e 2 px de folga (era 4% da largura de 720 px).
pub const GAP_PX: f32 = 28.0;

/// Um ponto do modelo (deitado: `x` de gol a gol, `y` do alto da tela) no
/// campo desenhado. Em pe (celular, `64-m-ao-vivo`) os eixos trocam: o
/// mandante ataca para cima e a esquerda dele fica a esquerda da tela
/// (`live_xy(vertical=True)` do prototipo).
pub fn on_screen(v: Vec2, vertical: bool) -> Vec2 {
    if vertical {
        Vec2::new(v.y, 100.0 - v.x)
    } else {
        v
    }
}

/// O campo de referencia do prototipo ao vivo, em px (720 x 410).
const VIEW: Vec2 = Vec2::new(720.0, 410.0);

/// A grande area: `d` ate 15, `y` entre 22 e 78 (como desenhada na tela).
const AREA_D: f32 = 15.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Goal,
    /// Gol contra (P3, FR-64): o rival cruza e o defensor desvia para o
    /// proprio gol. `slot` e quem fez contra.
    OwnGoal,
    Shot,
    Penalty,
    Corner,
    Offside,
    Save,
    Tackle,
    Foul,
    Throw,
}

#[derive(Clone, Copy, Debug)]
struct Act {
    kind: Kind,
    slot: Slot,
    assist: Option<Slot>,
}

pub struct Pitch {
    ids: [Vec<u32>; 2],
    role: [Vec<Role>; 2],
    /// A celula de cada disco, ja espelhada para o visitante e com a postura.
    shape: [Vec<Vec2>; 2],
    grid: (u8, u8),
    posture: [f32; 2],
    pub pos: [Vec<Vec2>; 2],
    pub label: [Vec<String>; 2],
    pub gone: BTreeSet<Slot>,
    /// Quem tem amarelo (o disco mostra o cartao).
    pub booked: BTreeSet<Slot>,
    pub carrier: Slot,
    /// Para onde o portador corre.
    spot: Vec2,
    pub ball: Vec2,
    /// Lances do motor ainda nao encenados.
    pending: VecDeque<Act>,
    /// Passes do lance em curso: quem recebe e onde.
    plan: VecDeque<(Slot, Vec2)>,
    step: f32,
    step_in: f32,
    /// Chute do lance em curso: destino da bola e quanto falta para ela sair do pe.
    shot: Option<(Vec2, f32)>,
    /// O ultimo chute: o escanteio sai do lado dele.
    last_shot_y: Option<f32>,
    /// Bola parada (escanteio, penalti, lateral, falta): a bola espera ali.
    dead: Option<Vec2>,
    /// Escanteio ou penalti armado: o proximo chute sai sem troca de passes.
    set_piece: bool,
    pass_in: f32,
    rolls: u32,
    /// Tamanho do campo na tela, em px, nos eixos do modelo (`x` o
    /// comprimento): a folga entre discos e medida nele.
    view: Vec2,
}

impl Pitch {
    /// `teams[lado]`: os titulares; `grid`: `(linhas, colunas)` da grade tatica.
    pub fn new(teams: [Vec<Member>; 2], grid: (u8, u8)) -> Self {
        let mut p = Self {
            ids: [Vec::new(), Vec::new()],
            role: [Vec::new(), Vec::new()],
            shape: [Vec::new(), Vec::new()],
            grid: (grid.0.max(2), grid.1.max(1)),
            posture: [0.0; 2],
            pos: [Vec::new(), Vec::new()],
            label: [Vec::new(), Vec::new()],
            gone: BTreeSet::new(),
            booked: BTreeSet::new(),
            carrier: (0, 0),
            spot: Vec2::splat(50.0),
            ball: Vec2::splat(50.0),
            pending: VecDeque::new(),
            plan: VecDeque::new(),
            step: 0.3,
            step_in: 0.0,
            shot: None,
            last_shot_y: None,
            dead: None,
            set_piece: false,
            pass_in: 0.8,
            rolls: 7,
            view: VIEW,
        };
        for (side, mut team) in teams.into_iter().enumerate() {
            // goleiro primeiro: a tela pinta o disco 0 de outra cor
            team.sort_by_key(|m| (Role::of(&m.pos) != Role::Gk, m.cell, m.id));
            for m in team {
                p.ids[side].push(m.id);
                p.role[side].push(Role::of(&m.pos));
                p.label[side].push(m.num);
                p.shape[side].push(Vec2::ZERO);
                p.place(side, p.ids[side].len() - 1, m.cell, &m.pos);
            }
        }
        p.pos = p.shape.clone();
        p.kickoff(0);
        p
    }

    /// Reposiciona um lado pela escalacao e postura de agora (troca, formacao
    /// ou postura mudadas ao vivo).
    pub fn set_team(&mut self, side: usize, team: &[Member], posture: f32) {
        self.posture[side] = posture;
        for m in team {
            let i = match self.ids[side].iter().position(|&id| id == m.id) {
                Some(i) => i,
                // quem entrou fica com o disco de quem ja nao esta na lista
                None => match (0..self.ids[side].len()).find(|&i| {
                    !self.gone.contains(&(side, i))
                        && !team.iter().any(|t| t.id == self.ids[side][i])
                }) {
                    Some(i) => i,
                    None => continue,
                },
            };
            self.ids[side][i] = m.id;
            self.role[side][i] = Role::of(&m.pos);
            if !m.num.is_empty() {
                self.label[side][i].clone_from(&m.num);
            }
            self.place(side, i, m.cell, &m.pos);
        }
    }

    /// O lugar de base do disco: a funcao espalhada por [`LIVE`], mais a
    /// postura.
    fn place(&mut self, side: usize, i: usize, cell: Option<(u8, u8)>, pos: &str) {
        let (rows, cols) = (f32::from(self.grid.0), f32::from(self.grid.1));
        let role = self.role[side][i];
        let v = if role == Role::Gk {
            LIVE.spot(pos, None, self.grid)
        } else {
            // sem celula: a linha do setor e o corredor da posicao
            let (row, col) = cell.map_or_else(
                || {
                    let row = [0.0, 1.0, (rows - 1.0) / 2.0, rows - 1.0][role.sector()];
                    let col = match pos {
                        "LE" | "PE" => 0.0,
                        "LD" | "PD" => cols - 1.0,
                        _ => (cols - 1.0) / 2.0,
                    };
                    (row, col)
                },
                |(r, c)| (f32::from(r), f32::from(c)),
            );
            let v = LIVE.at(pos, row, col, self.grid);
            Vec2::new(v.x, v.y + self.posture[side])
        };
        // a esquerda de quem ataca para a direita e o alto da tela
        let lane = if side == 0 { v.x } else { 100.0 - v.x };
        self.shape[side][i] = Vec2::new(depth(side, v.y), lane);
    }

    /// O tamanho do campo desenhado, em px, nos eixos do modelo (`x` o
    /// comprimento, de gol a gol; no campo em pe e a altura da tela). Os
    /// discos tem tamanho fixo em px: num campo menor que o de referencia, a
    /// mesma distancia em % os encostaria.
    pub fn set_view(&mut self, view: Vec2) {
        if view.x > 1.0 && view.y > 1.0 {
            self.view = view;
        }
    }

    pub fn is_keeper(&self, s: Slot) -> bool {
        self.role_of(s) == Some(Role::Gk)
    }

    fn role_of(&self, s: Slot) -> Option<Role> {
        self.role[s.0].get(s.1).copied()
    }

    fn sector_of(&self, s: Slot) -> usize {
        self.role_of(s).map_or(2, Role::sector)
    }

    fn slot_of(&self, id: u32) -> Option<Slot> {
        (0..2).find_map(|side| {
            self.ids[side]
                .iter()
                .position(|&x| x == id)
                .map(|i| (side, i))
        })
    }

    fn roll(&mut self, n: u32) -> u32 {
        // LCG de apresentacao; nada aqui afeta o resultado
        self.rolls = self.rolls.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (self.rolls >> 16) % n.max(1)
    }

    fn at(&self, s: Slot) -> Vec2 {
        self.pos[s.0].get(s.1).copied().unwrap_or(self.ball)
    }

    /// Profundidade de um ponto para quem ataca pelo lado.
    fn d_of(side: usize, p: Vec2) -> f32 {
        if side == 0 { p.x } else { 100.0 - p.x }
    }

    /// Um lance narrado pelo motor.
    pub fn on_event(
        &mut self,
        kind: &str,
        player: Option<u32>,
        other: Option<u32>,
        sent_off: bool,
    ) {
        let slot = player.and_then(|id| self.slot_of(id));
        if kind == "substituicaoFeita" {
            if let (Some(s), Some(entra)) = (slot, other) {
                self.ids[s.0][s.1] = entra;
                self.booked.remove(&s);
            }
            return;
        }
        let Some(s) = slot else { return };
        if kind == "cartaoAmarelo" {
            self.booked.insert(s);
            return;
        }
        if sent_off || kind == "cartaoVermelho" {
            // o expulso sai do campo na hora e de todo lance que viria
            self.gone.insert(s);
            self.plan.retain(|(p, _)| *p != s);
            self.pending.retain(|a| a.slot != s);
            if self.carrier == s {
                self.give_to_rival(s.0);
            }
            return;
        }
        let kind = match kind {
            "golMarcado" => Kind::Goal,
            "golContraMarcado" => Kind::OwnGoal,
            "chuteDado" => Kind::Shot,
            "penaltiMarcado" => Kind::Penalty,
            "escanteioConquistado" => Kind::Corner,
            "impedimentoMarcado" => Kind::Offside,
            "defesaDificilFeita" => Kind::Save,
            "desarmeFeito" => Kind::Tackle,
            "faltaCometida" => Kind::Foul,
            "lateralRevertido" => Kind::Throw,
            _ => return,
        };
        let assist = other
            .and_then(|id| self.slot_of(id))
            .filter(|a| a.0 == s.0 && *a != s);
        if matches!(kind, Kind::Goal | Kind::OwnGoal) {
            // o gol vem logo: o chute do mesmo autor vira ele, o resto cai
            self.pending
                .retain(|a| a.kind == Kind::Penalty && a.slot == s);
            self.plan.clear();
            self.shot = None;
        }
        if self.pending.len() > 4 {
            self.pending.pop_front();
        }
        self.pending.push_back(Act {
            kind,
            slot: s,
            assist,
        });
    }

    fn alive(&self, side: usize) -> impl Iterator<Item = usize> + '_ {
        (0..self.pos[side].len()).filter(move |&i| !self.gone.contains(&(side, i)))
    }

    fn nearest(&self, side: usize, p: Vec2, ok: impl Fn(Role) -> bool) -> Option<Slot> {
        self.alive(side)
            .filter(|&i| ok(self.role[side][i]))
            .min_by(|&a, &b| {
                let da = self.pos[side][a].distance_squared(p);
                let db = self.pos[side][b].distance_squared(p);
                da.total_cmp(&db)
            })
            .map(|i| (side, i))
    }

    fn give_to_rival(&mut self, side: usize) {
        if let Some(s) = self.nearest(1 - side, self.ball, |r| r != Role::Gk) {
            self.carrier = s;
            self.spot = self.at(s);
        }
    }

    /// Onde a funcao do jogador finaliza, no referencial do campo.
    fn finish_spot(&mut self, s: Slot) -> Vec2 {
        let (side, i) = s;
        let lane = self.shape[side][i].y;
        let top = lane < 50.0;
        let flank = |near: f32, r: f32| if top { near + r } else { 100.0 - near - r };
        let (d, y) = match self.role[side][i] {
            // goleiro nunca sai da area em jogada
            Role::Gk => (10.0, 50.0),
            Role::Back => (81.0 + self.roll(3) as f32, flank(23.0, self.roll(5) as f32)),
            Role::Wide => (84.0 + self.roll(4) as f32, flank(28.0, self.roll(6) as f32)),
            Role::Mid => (77.0 + self.roll(6) as f32, 36.0 + self.roll(28) as f32),
            Role::Fw => (86.0 + self.roll(6) as f32, 40.0 + self.roll(20) as f32),
            Role::Cb => (89.0 + self.roll(4) as f32, 42.0 + self.roll(16) as f32),
        };
        Vec2::new(depth(side, d), y)
    }

    /// A bandeirinha de escanteio do lado `top` para quem ataca por `side`.
    fn flag(side: usize, top: bool) -> Vec2 {
        Vec2::new(depth(side, 99.5), if top { 1.0 } else { 99.0 })
    }

    /// A troca de passes ate o autor `k`: setores vizinhos, cada passe para o
    /// companheiro mais proximo do proximo receptor.
    fn chain(&mut self, k: Slot, assist: Option<Slot>) -> Vec<(Slot, Vec2)> {
        let side = k.0;
        let finish = self.finish_spot(k);
        if self.set_piece {
            self.set_piece = false;
            return vec![(
                k,
                if self.role_of(k) == Some(Role::Cb) {
                    finish
                } else {
                    self.at(k)
                },
            )];
        }
        if self.role_of(k) == Some(Role::Cb) {
            // zagueiro na area so em bola parada: escanteio e cruzamento
            let top = self.shape[side][k.1].y < 50.0;
            let flag = Self::flag(side, top);
            let taker = assist
                .filter(|a| !matches!(self.role_of(*a), Some(Role::Gk | Role::Cb)))
                .or_else(|| self.nearest(side, flag, |r| !matches!(r, Role::Gk | Role::Cb)));
            return match taker {
                Some(t) => vec![(t, flag), (k, finish)],
                None => vec![(k, finish)],
            };
        }
        let mut chain = vec![(k, finish)];
        if let Some(a) = assist.filter(|a| !self.gone.contains(a)) {
            let feed = self.feed_spot(a, finish);
            chain.insert(0, (a, feed));
        }
        while chain.len() < 3 {
            let next = chain[0].0;
            let (ns, np) = (self.sector_of(next), chain[0].1);
            let pick = self
                .alive(side)
                .map(|i| (side, i))
                .filter(|c| !chain.iter().any(|(s, _)| s == c))
                .filter(|&c| {
                    let cs = self.sector_of(c);
                    cs >= 1 && (cs == ns || cs + 1 == ns)
                })
                // um setor abaixo primeiro, depois o mais perto
                .min_by(|&a, &b| {
                    let ka = (self.sector_of(a) == ns, self.at(a).distance_squared(np));
                    let kb = (self.sector_of(b) == ns, self.at(b).distance_squared(np));
                    ka.0.cmp(&kb.0).then(ka.1.total_cmp(&kb.1))
                });
            let Some(c) = pick else { break };
            let base = self.shape[side][c.1];
            let d = (Self::d_of(side, base) + 14.0).min(74.0);
            chain.insert(0, (c, Vec2::new(depth(side, d), base.y)));
        }
        chain
    }

    /// De onde o garcom serve o autor: pelo lado, da linha de fundo; pelo meio,
    /// da meia-lua.
    fn feed_spot(&mut self, a: Slot, finish: Vec2) -> Vec2 {
        let side = a.0;
        let lane = self.shape[side][a.1].y;
        match self.role_of(a) {
            Some(Role::Back | Role::Wide) => {
                Vec2::new(depth(side, 88.0), if lane < 50.0 { 12.0 } else { 88.0 })
            }
            _ => {
                let d = (Self::d_of(side, finish) - 8.0).min(80.0);
                Vec2::new(depth(side, d), 50.0 + (lane - 50.0) * 0.5)
            }
        }
    }

    /// Encena o proximo lance da fila.
    fn start(&mut self, act: Act) {
        let s = act.slot;
        let side = s.0;
        self.plan.clear();
        self.shot = None;
        self.dead = None;
        match act.kind {
            Kind::Goal | Kind::Shot => {
                let chain = self.chain(s, act.assist);
                let origin = chain.last().map_or(self.ball, |c| c.1);
                self.step = if act.kind == Kind::Goal {
                    0.3
                } else {
                    self.step
                };
                self.plan.extend(chain);
                let goal = if act.kind == Kind::Goal {
                    Vec2::new(depth(side, 101.0), 46.0 + self.roll(8) as f32)
                } else {
                    // pra fora ou na mao do goleiro, do lado de onde saiu
                    Vec2::new(
                        depth(side, 100.0),
                        if origin.y < 50.0 { 41.0 } else { 59.0 },
                    )
                };
                self.last_shot_y = Some(goal.y);
                self.shot = Some((goal, 0.35));
            }
            Kind::OwnGoal => {
                // o cruzamento do rival da linha de fundo, o desvio do
                // defensor na pequena area e a bola no gol dele
                let rival = 1 - side;
                let spot = Vec2::new(depth(side, 7.0), 44.0 + self.roll(12) as f32);
                if let Some(a) = self.nearest(rival, spot, |r| r != Role::Gk) {
                    let flank = if spot.y < 50.0 { 14.0 } else { 86.0 };
                    self.plan
                        .push_back((a, Vec2::new(depth(rival, 88.0), flank)));
                }
                self.plan.push_back((s, spot));
                self.step = 0.3;
                let net = Vec2::new(depth(side, -1.0), 47.0 + self.roll(6) as f32);
                self.shot = Some((net, 0.35));
            }
            Kind::Penalty => {
                let mark = Vec2::new(depth(side, 89.0), 50.0);
                self.set_piece = true;
                self.dead = Some(mark);
                self.plan.push_back((s, mark));
            }
            Kind::Corner => {
                // do lado por onde a bola saiu
                let y = self.last_shot_y.take().unwrap_or(self.ball.y);
                let flag = Self::flag(side, y < 50.0);
                let taker = self
                    .nearest(side, flag, |r| !matches!(r, Role::Gk | Role::Cb))
                    .unwrap_or(s);
                self.set_piece = true;
                self.dead = Some(flag);
                self.plan.push_back((taker, flag));
            }
            Kind::Offside => {
                // um passo alem do penultimo defensor rival
                let mut line: Vec<f32> = self
                    .alive(1 - side)
                    .map(|i| Self::d_of(side, self.pos[1 - side][i]))
                    .collect();
                line.sort_by(|a, b| b.total_cmp(a));
                let d = line.get(1).copied().unwrap_or(70.0) + 2.0;
                let spot = Vec2::new(depth(side, d.clamp(52.0, 90.0)), self.shape[side][s.1].y);
                self.plan.push_back((s, spot));
                // tiro livre indireto do rival, de onde estava o impedido
                if let Some(r) = self.nearest(1 - side, spot, |r| r != Role::Gk) {
                    self.plan.push_back((r, spot));
                }
            }
            Kind::Save => {
                let y = 45.0 + self.roll(10) as f32;
                self.plan.push_back((s, Vec2::new(depth(side, 4.0), y)));
            }
            Kind::Tackle => self.plan.push_back((s, self.ball)),
            Kind::Foul => {
                // o lance e de quem fez a falta: o rival cobra dali
                if let Some(r) = self.nearest(1 - side, self.ball, |r| r != Role::Gk) {
                    self.dead = Some(self.ball);
                    self.plan.push_back((r, self.ball));
                }
            }
            Kind::Throw => {
                let edge = Vec2::new(self.ball.x, if self.ball.y < 50.0 { 1.0 } else { 99.0 });
                let t = self.nearest(side, edge, |r| r != Role::Gk).unwrap_or(s);
                self.dead = Some(edge);
                self.plan.push_back((t, edge));
            }
        }
        self.step_in = 0.0;
    }

    /// Passe entre os lances: para um companheiro proximo do mesmo setor ou
    /// de um vizinho; as vezes o rival intercepta.
    fn next_pass(&mut self) {
        let (side, _) = self.carrier;
        self.set_piece = false;
        self.dead = None;
        if self.roll(5) == 0 {
            self.give_to_rival(side);
            return;
        }
        let here = self.at(self.carrier);
        let cs = self.sector_of(self.carrier);
        let me = self.carrier;
        let mut options: Vec<(f32, usize)> = self
            .alive(side)
            .filter(|&i| (side, i) != me)
            .filter(|&i| {
                let s = self.role[side][i].sector();
                // so a defesa recua para o goleiro
                s.abs_diff(cs) <= 1 && (s > 0 || cs == 1)
            })
            .map(|i| {
                let p = self.pos[side][i];
                // a frente pesa menos: o time procura avancar
                let back = ((here.x - p.x) * dir(side)).max(0.0);
                (p.distance(here) + back, i)
            })
            .collect();
        options.sort_by(|a, b| a.0.total_cmp(&b.0));
        options.truncate(3);
        if options.is_empty() {
            return;
        }
        let pick = options[self.roll(options.len() as u32) as usize].1;
        self.carrier = (side, pick);
        let p = self.at(self.carrier);
        self.spot = Vec2::new(p.x + dir(side) * 6.0, p.y);
    }

    /// O goleiro em jogada fica na propria area.
    fn keep_in_area(&self, s: Slot, p: Vec2) -> Vec2 {
        if !self.is_keeper(s) {
            return p;
        }
        let d = Self::d_of(s.0, p).clamp(1.0, AREA_D - 1.0);
        Vec2::new(depth(s.0, d), p.y.clamp(24.0, 76.0))
    }

    /// Avanca a animacao `dt` segundos; `pass_every` e o ritmo dos passes.
    pub fn tick(&mut self, dt: f32, t: f32, pass_every: f32) {
        if !self.plan.is_empty() {
            self.step_in -= dt;
            if self.step_in <= 0.0
                && let Some((s, spot)) = self.plan.pop_front()
            {
                if self.dead != Some(spot) {
                    self.dead = None;
                }
                self.carrier = s;
                self.spot = spot;
                self.step_in = self.step;
                self.pass_in = pass_every;
            }
        } else if self.shot.is_some() {
            // o chute sai quando o autor chega ao lugar do lance
            let near = self.at(self.carrier).distance(self.spot) < 2.5;
            if let Some((_, delay)) = &mut self.shot {
                *delay -= if near { dt } else { dt * 0.25 };
            }
        } else if let Some(act) = self.pending.pop_front() {
            self.step = (pass_every * 0.5).clamp(0.12, 0.3);
            self.start(act);
        } else {
            self.pass_in -= dt;
            if self.pass_in <= 0.0 {
                self.next_pass();
                self.pass_in = pass_every * (0.7 + self.roll(8) as f32 * 0.1);
            }
            // portador conduz para frente, sem entrar na area sem lance
            let cs = self.carrier.0;
            let d = (Self::d_of(cs, self.spot) + dt * 3.0).min(80.0);
            self.spot.x = depth(cs, d);
        }
        let cs = self.carrier.0;
        let shift = Vec2::new((self.ball.x - 50.0) * 0.35, (self.ball.y - 50.0) * 0.22);
        let presser = self.nearest(1 - cs, self.ball, |r| r != Role::Gk);
        for side in 0..2 {
            for i in 0..self.pos[side].len() {
                let s = (side, i);
                let base = self.shape[side][i];
                let k = (i as f32) * 1.7 + side as f32 * 0.9;
                let wob = Vec2::new((t * 0.9 + k).sin() * 1.2, (t * 1.1 + k).cos() * 1.6);
                let planned = self.plan.iter().find(|(p, _)| *p == s).map(|(_, v)| *v);
                let want = if s == self.carrier {
                    self.spot
                } else if let Some(v) = planned {
                    v
                } else if Some(s) == presser {
                    self.ball - Vec2::new(dir(side) * 3.0, 0.0)
                } else if self.is_keeper(s) {
                    base + Vec2::new(shift.x * 0.12, shift.y * 0.5) + wob * 0.3
                } else {
                    let push = if side == cs { dir(side) * 5.0 } else { 0.0 };
                    let p = base + shift + Vec2::new(push, 0.0) + wob;
                    // sem lance, ninguem fica alem da marca do penalti
                    let d = Self::d_of(side, p).clamp(6.0, 88.0);
                    Vec2::new(depth(side, d), p.y)
                };
                let want = self.keep_in_area(s, want);
                let speed = if s == self.carrier { 4.0 } else { 2.4 };
                let k = 1.0 - (-speed * dt).exp();
                let p = &mut self.pos[side][i];
                *p = p.lerp(want.clamp(Vec2::splat(1.0), Vec2::splat(99.0)), k);
            }
        }
        self.separate();
        let foot = self.at(self.carrier) + Vec2::new(dir(cs) * 1.8, 1.2);
        let (target, speed) = match self.shot {
            Some((goal, delay)) if delay <= 0.0 && self.plan.is_empty() => (goal, 7.0),
            _ => (self.dead.unwrap_or(foot), 9.0),
        };
        self.ball = self.ball.lerp(target, 1.0 - (-speed * dt).exp());
        // a bola chegou ao destino do chute: o goleiro rival repoe; no gol ela
        // fica na rede ate a saida no meio
        if let Some((goal, delay)) = self.shot
            && (0.0..=100.0).contains(&goal.x)
            && delay < -1.2
            && self.ball.distance(goal) < 3.0
        {
            self.shot = None;
            if let Some(gk) = self.nearest(1 - cs, goal, |r| r == Role::Gk) {
                self.carrier = gk;
                self.spot = self.shape[gk.0][gk.1];
                self.pass_in = 1.0;
            }
        }
    }

    /// Anti-sobreposicao: discos vivos do mesmo time a menos de [`GAP_PX`]
    /// se afastam, medidos em px do campo desenhado ([`Pitch::set_view`]).
    /// Repete ate nenhum par ficar perto: um passe so, um empurrao recriava
    /// outro encontro com um terceiro disco; e o goleiro volta para a area a
    /// cada passe, para a trava da area nao o jogar de novo sobre o zagueiro.
    fn separate(&mut self) {
        // % do campo para px da tela
        let scale = self.view / 100.0;
        for _ in 0..24 {
            let mut worst = 0.0f32;
            for side in 0..2 {
                let alive: Vec<usize> = self.alive(side).collect();
                for (k, &a) in alive.iter().enumerate() {
                    for &b in &alive[k + 1..] {
                        let delta = (self.pos[side][b] - self.pos[side][a]) * scale;
                        let dist = delta.length();
                        if dist >= GAP_PX {
                            continue;
                        }
                        worst = worst.max(GAP_PX - dist);
                        // empate exato: um para cada lado do corredor
                        let away = if dist > 1e-3 { delta / dist } else { Vec2::Y };
                        // um pouco alem da folga, para o passe seguinte fechar
                        let push = away * (GAP_PX + 0.1 - dist) * 0.5 / scale;
                        // o portador e o goleiro mandam: so o outro sai
                        let fixed = |s: Slot| s == self.carrier || self.is_keeper(s);
                        if fixed((side, a)) {
                            self.pos[side][b] += push * 2.0;
                        } else if fixed((side, b)) {
                            self.pos[side][a] -= push * 2.0;
                        } else {
                            self.pos[side][a] -= push;
                            self.pos[side][b] += push;
                        }
                    }
                }
                for i in alive {
                    self.pos[side][i] = self.keep_in_area((side, i), self.pos[side][i]);
                }
            }
            if worst < 0.01 {
                break;
            }
        }
    }

    /// Saida de bola no meio campo (inicio ou depois de um gol): todos no
    /// proprio campo e quem sofreu o gol sai jogando.
    pub fn kickoff(&mut self, conceded: usize) {
        for side in 0..2 {
            for i in 0..self.pos[side].len() {
                let b = self.shape[side][i];
                let d = Self::d_of(side, b).min(46.0);
                self.pos[side][i] = Vec2::new(depth(side, d), b.y);
            }
        }
        self.ball = Vec2::splat(50.0);
        self.shot = None;
        self.plan.clear();
        self.pending.clear();
        self.set_piece = false;
        self.dead = None;
        self.last_shot_y = None;
        // o atacante mais centralizado
        let kicker = self
            .alive(conceded)
            .filter(|&i| self.role[conceded][i] != Role::Gk)
            .max_by(|&a, &b| {
                let k = |i: usize| {
                    let p = self.shape[conceded][i];
                    Self::d_of(conceded, p) - (p.y - 50.0).abs()
                };
                k(a).total_cmp(&k(b))
            });
        if let Some(i) = kicker {
            self.carrier = (conceded, i);
            self.spot = Vec2::new(depth(conceded, 49.0), 50.0);
            self.pos[conceded][i] = self.spot;
        }
        self.pass_in = 1.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    /// 4-3-3 classico da grade do pack (`row`, `col`).
    const F433: [(&str, (u8, u8)); 10] = [
        ("ZAG", (1, 1)),
        ("ZAG", (1, 3)),
        ("LD", (1, 4)),
        ("LE", (1, 0)),
        ("VOL", (2, 2)),
        ("MC", (3, 1)),
        ("MC", (3, 3)),
        ("PD", (5, 4)),
        ("PE", (5, 0)),
        ("CA", (5, 2)),
    ];

    /// 4-4-2.
    const F442: [(&str, (u8, u8)); 10] = [
        ("ZAG", (1, 1)),
        ("ZAG", (1, 3)),
        ("LD", (1, 4)),
        ("LE", (1, 0)),
        ("ALA", (3, 0)),
        ("MC", (3, 1)),
        ("MC", (3, 3)),
        ("ALA", (3, 4)),
        ("CA", (5, 1)),
        ("CA", (5, 3)),
    ];

    fn team(base: u32, f: &[(&str, (u8, u8))]) -> Vec<Member> {
        let mut v = vec![Member {
            id: base,
            pos: "GOL".into(),
            num: "1".into(),
            cell: None,
        }];
        v.extend(f.iter().enumerate().map(|(i, (p, c))| Member {
            id: base + 1 + i as u32,
            pos: (*p).into(),
            num: (i + 2).to_string(),
            cell: Some(*c),
        }));
        v
    }

    fn pitch() -> Pitch {
        Pitch::new([team(100, &F433), team(200, &F433)], (6, 5))
    }

    fn run(p: &mut Pitch, secs: f32) {
        for i in 0..(secs / DT) as usize {
            p.tick(DT, i as f32 * DT, 1.0);
        }
    }

    /// Encena o lance e devolve de onde o chute saiu e os receptores.
    fn shot_from(p: &mut Pitch) -> (Vec2, Vec<Slot>) {
        let mut chain = Vec::new();
        for i in 0..600 {
            if chain.last() != Some(&p.carrier) {
                chain.push(p.carrier);
            }
            if let Some((_, d)) = p.shot
                && d <= 0.0
                && p.plan.is_empty()
            {
                return (p.spot, chain);
            }
            p.tick(DT, i as f32 * DT, 1.0);
        }
        panic!("o chute nao saiu");
    }

    fn slot(p: &Pitch, id: u32) -> Slot {
        p.slot_of(id).unwrap()
    }

    #[test]
    fn discos_seguem_a_formacao_e_a_postura() {
        let p = Pitch::new([team(100, &F433), team(200, &F442)], (6, 5));
        // mandante: LD embaixo (direita de quem ataca para a direita), na defesa
        let ld = p.shape[0][slot(&p, 103).1];
        assert!(ld.y > 80.0 && ld.x < 50.0, "{ld:?}");
        // o CA do 4-3-3 no centro, a frente do meio
        let ca = p.shape[0][slot(&p, 110).1];
        assert!((ca.y - 50.0).abs() < 1.0 && ca.x > 55.0, "{ca:?}");
        // visitante espelhado: o LD dele fica em cima, perto do gol da direita
        let ld2 = p.shape[1][slot(&p, 203).1];
        assert!(ld2.y <= 21.0 && ld2.x > 50.0, "{ld2:?}");
        // 4-4-2: dois centroavantes fora do corredor central
        for id in [209, 210] {
            let y = p.shape[1][slot(&p, id).1].y;
            assert!((y - 50.0).abs() > 5.0, "{y}");
        }
        // a postura ofensiva adianta o bloco
        let mut q = pitch();
        let antes = q.shape[0][slot(&q, 101).1].x;
        q.set_team(0, &team(100, &F433), posture_shift(&PostureDto::Ofensiva));
        assert!(q.shape[0][slot(&q, 101).1].x > antes + 3.0);
    }

    #[test]
    fn troca_de_formacao_ao_vivo_reposiciona() {
        let mut p = pitch();
        let antes = p.shape[0][slot(&p, 105).1];
        p.set_team(0, &team(100, &F442), 0.0);
        // o 105 era VOL no 4-3-3 e virou ALA esquerdo
        let depois = p.shape[0][slot(&p, 105).1];
        assert!(
            depois.y <= 21.0 && antes.y > 40.0,
            "{antes:?} -> {depois:?}"
        );
        assert_eq!(p.role[0][slot(&p, 105).1], Role::Back);
    }

    #[test]
    fn nenhum_lateral_finaliza_pelo_corredor_central() {
        for seed in 0..40 {
            for (side, id) in [(0, 103), (0, 104), (1, 203), (1, 204)] {
                let mut p = pitch();
                p.rolls = seed;
                p.on_event("chuteDado", Some(id), None, false);
                let (from, _) = shot_from(&mut p);
                assert!((from.y - 50.0).abs() > 18.0, "lateral no meio: {from:?}");
                let d = Pitch::d_of(side, from);
                assert!((78.0..=86.0).contains(&d), "fora da entrada da area: {d}");
                // e do proprio lado
                let lane = p.shape[side][slot(&p, id).1].y;
                assert_eq!(from.y < 50.0, lane < 50.0);
            }
        }
    }

    #[test]
    fn atacante_finaliza_pelo_centro_apos_passes_entre_setores_vizinhos() {
        for seed in 0..20 {
            let mut p = pitch();
            p.rolls = seed;
            p.on_event("golMarcado", Some(110), Some(107), false);
            let (from, chain) = shot_from(&mut p);
            assert!((from.y - 50.0).abs() < 12.0 && from.x > 84.0, "{from:?}");
            // o primeiro e quem tinha a bola antes do lance
            let chain: Vec<_> = chain.into_iter().skip(1).filter(|s| s.0 == 0).collect();
            assert!(chain.len() >= 3, "{chain:?}");
            assert_eq!(chain[chain.len() - 2], slot(&p, 107), "o garcom passa");
            for w in chain.windows(2) {
                assert!(
                    p.sector_of(w[0]).abs_diff(p.sector_of(w[1])) <= 1,
                    "{chain:?}"
                );
            }
            run(&mut p, 2.0);
            assert!(p.ball.x > 99.0, "bola em {:?}", p.ball);
        }
    }

    #[test]
    fn zagueiro_so_finaliza_na_area_de_bola_parada() {
        let mut p = pitch();
        p.on_event("chuteDado", Some(101), None, false);
        let (from, chain) = shot_from(&mut p);
        assert!(from.x > 88.0 && (from.y - 50.0).abs() < 10.0, "{from:?}");
        // a bola veio da bandeirinha
        let taker = chain[chain.len() - 2];
        assert_ne!(p.role_of(taker), Some(Role::Cb));
        assert!(p.plan.is_empty());
    }

    #[test]
    fn goleiro_nunca_sai_da_area() {
        let mut p = pitch();
        p.on_event("defesaDificilFeita", Some(200), None, false);
        for i in 0..3600 {
            p.tick(DT, i as f32 * DT, 0.5);
            for (side, team) in p.pos.iter().enumerate() {
                let gk = team[0];
                assert!(Pitch::d_of(side, gk) <= AREA_D + 0.5, "{gk:?}");
            }
        }
    }

    #[test]
    fn regras_visiveis_no_lugar_certo() {
        // escanteio do lado do chute
        let mut p = pitch();
        p.on_event("chuteDado", Some(109), None, false);
        p.on_event("escanteioConquistado", Some(109), None, false);
        shot_from(&mut p);
        let y = p.shot.unwrap().0.y;
        for i in 0..600 {
            if p.pending.is_empty() && p.plan.is_empty() && p.shot.is_none() {
                break;
            }
            p.tick(DT, i as f32 * DT, 1.0);
        }
        run(&mut p, 0.6);
        assert!(
            p.ball.x > 95.0 && (p.ball.y < 5.0) == (y < 50.0),
            "{:?}",
            p.ball
        );

        // impedimento perto do penultimo defensor
        let mut p = pitch();
        run(&mut p, 1.0);
        let mut line: Vec<f32> = p.pos[1].iter().map(|v| v.x).collect();
        line.sort_by(|a, b| b.total_cmp(a));
        p.on_event("impedimentoMarcado", Some(110), None, false);
        p.tick(DT, 0.0, 1.0);
        p.tick(DT, 0.0, 1.0);
        assert!((p.spot.x - (line[1] + 2.0).clamp(52.0, 90.0)).abs() < 1.0);

        // lateral na linha lateral mais proxima
        let mut p = pitch();
        p.ball = Vec2::new(40.0, 80.0);
        p.on_event("lateralRevertido", Some(105), None, false);
        p.tick(DT, 0.0, 1.0);
        p.tick(DT, 0.0, 1.0);
        assert_eq!(p.spot.y, 99.0);
    }

    /// P3 (FR-64): no gol contra a bola entra no gol de quem fez contra,
    /// depois do cruzamento do rival.
    #[test]
    fn gol_contra_entra_no_proprio_gol() {
        let mut p = pitch();
        // 103 e do mandante (lado 0), que defende o gol de x = 0
        p.on_event("golContraMarcado", Some(103), None, false);
        run(&mut p, 2.5);
        assert!(p.ball.x < 1.0, "bola em {:?}", p.ball);
    }

    #[test]
    fn saida_no_meio_depois_do_gol() {
        let mut p = pitch();
        p.on_event("golMarcado", Some(110), None, false);
        run(&mut p, 2.0);
        p.kickoff(1);
        assert_eq!(p.ball, Vec2::splat(50.0));
        assert_eq!(p.carrier.0, 1);
        assert_eq!(p.role_of(p.carrier), Some(Role::Fw));
        for v in &p.pos[0] {
            assert!(v.x <= 50.0, "{v:?}");
        }
        for v in &p.pos[1] {
            assert!(v.x >= 50.0, "{v:?}");
        }
    }

    #[test]
    fn substituto_herda_o_disco_e_expulso_some() {
        let mut p = pitch();
        p.on_event("substituicaoFeita", Some(205), Some(299), false);
        p.on_event("chuteDado", Some(299), None, false);
        run(&mut p, 0.1);
        assert_eq!(p.carrier.0, 1);
        p.on_event("cartaoVermelho", Some(103), None, true);
        assert_eq!(p.gone.len(), 1);
        // na sincronia ao vivo o 299 segue no mesmo disco
        let s = slot(&p, 299);
        let mut t = team(200, &F433);
        t[5].id = 299;
        p.set_team(1, &t, 0.0);
        assert_eq!(slot(&p, 299), s);
    }

    /// Cada formacao do pack de exemplo, como a grade a ve: `(posicao,
    /// (row, col))` dos 10 de linha, mais o tamanho da grade.
    fn pack_formations() -> Vec<(String, Vec<(String, (u8, u8))>, (u8, u8))> {
        let c = crate::career::Career::new(1, "campo").unwrap();
        let w = &c.session.sim_state().world;
        let mut out = Vec::new();
        for rs in w.regras.values() {
            let t = &rs.tatica;
            let grid = (t.grade.len() as u8, t.grade[0].len() as u8);
            for f in &t.formacoes {
                let cells = f
                    .celulas
                    .iter()
                    .map(|c| {
                        let pos = t.grade[usize::from(c.row)][usize::from(c.col)];
                        (format!("{pos:?}").to_uppercase(), (c.row, c.col))
                    })
                    .collect();
                out.push((f.id.0.clone(), cells, grid));
            }
        }
        assert!(out.len() >= 8, "o pack de exemplo tem 8 formacoes");
        out
    }

    /// Faixa real (p10-p90) de uma funcao numa formacao, em % do campo no
    /// referencial de quem ataca: `x` 0 = propria linha de fundo, `y` 0 =
    /// lateral esquerda (o contrario de [`Spread`]). Fonte: StatsBomb, 708
    /// jogos (`Docs/formacoes-referencia.md`, §7).
    struct Faixa {
        pos: &'static str,
        /// `(row, col)` da grade do pack; `None` = goleiro.
        cel: Option<(u8, u8)>,
        x: (u8, u8),
        y: (u8, u8),
    }

    const fn fx(pos: &'static str, cel: Option<(u8, u8)>, x: (u8, u8), y: (u8, u8)) -> Faixa {
        Faixa { pos, cel, x, y }
    }

    const GOL: Faixa = fx("GOL", None, (5, 11), (47, 55));

    /// A §7 do documento. O 4-3-3 e o classico: o MC de `(3, 3)` leva a faixa
    /// do MC de `(3, 1)` espelhada (o documento media o 4-3-3 antigo, com MEI).
    const REFERENCIA: &[(&str, &[Faixa])] = &[
        (
            "4-3-3",
            &[
                GOL,
                fx("ZAG", Some((1, 1)), (26, 42), (25, 38)),
                fx("ZAG", Some((1, 3)), (26, 41), (59, 74)),
                fx("LD", Some((1, 4)), (39, 61), (81, 91)),
                fx("LE", Some((1, 0)), (38, 62), (9, 18)),
                fx("VOL", Some((2, 2)), (37, 53), (41, 59)),
                fx("MC", Some((3, 1)), (45, 61), (25, 46)),
                fx("MC", Some((3, 3)), (45, 61), (54, 75)),
                fx("PD", Some((5, 4)), (50, 71), (59, 86)),
                fx("PE", Some((5, 0)), (53, 71), (16, 45)),
                fx("CA", Some((5, 2)), (57, 73), (38, 59)),
            ],
        ),
        (
            "4-4-2",
            &[
                GOL,
                fx("ZAG", Some((1, 1)), (25, 41), (27, 41)),
                fx("ZAG", Some((1, 3)), (27, 40), (58, 73)),
                fx("LD", Some((1, 4)), (38, 56), (81, 91)),
                fx("LE", Some((1, 0)), (36, 55), (10, 19)),
                fx("ALA", Some((3, 0)), (48, 65), (15, 39)),
                fx("MC", Some((3, 1)), (39, 54), (35, 58)),
                fx("MC", Some((3, 3)), (41, 54), (44, 68)),
                fx("ALA", Some((3, 4)), (49, 67), (65, 84)),
                fx("CA", Some((5, 1)), (57, 72), (38, 59)),
                fx("CA", Some((5, 3)), (57, 71), (41, 63)),
            ],
        ),
        (
            "4-2-3-1",
            &[
                GOL,
                fx("ZAG", Some((1, 1)), (27, 40), (26, 41)),
                fx("ZAG", Some((1, 3)), (27, 41), (60, 75)),
                fx("LD", Some((1, 4)), (40, 58), (81, 91)),
                fx("LE", Some((1, 0)), (40, 59), (10, 19)),
                fx("VOL", Some((2, 1)), (41, 55), (33, 55)),
                fx("VOL", Some((2, 3)), (41, 56), (44, 67)),
                fx("PE", Some((4, 0)), (53, 69), (15, 41)),
                fx("MEI", Some((4, 2)), (52, 67), (35, 62)),
                fx("PD", Some((4, 4)), (53, 69), (60, 85)),
                fx("CA", Some((5, 2)), (59, 74), (39, 61)),
            ],
        ),
        (
            "3-5-2",
            &[
                GOL,
                fx("ZAG", Some((1, 1)), (26, 44), (16, 32)),
                fx("ZAG", Some((1, 2)), (21, 39), (42, 59)),
                fx("ZAG", Some((1, 3)), (27, 45), (69, 86)),
                fx("ALA", Some((2, 0)), (37, 63), (9, 19)),
                fx("ALA", Some((2, 4)), (39, 63), (83, 91)),
                fx("VOL", Some((2, 2)), (36, 53), (41, 59)),
                fx("MC", Some((3, 1)), (41, 60), (25, 48)),
                fx("MC", Some((3, 3)), (43, 62), (52, 77)),
                fx("CA", Some((5, 1)), (51, 70), (29, 55)),
                fx("CA", Some((5, 3)), (51, 72), (40, 69)),
            ],
        ),
        (
            "5-3-2",
            &[
                GOL,
                fx("LE", Some((1, 0)), (37, 63), (9, 19)),
                fx("ZAG", Some((1, 1)), (26, 44), (16, 32)),
                fx("ZAG", Some((1, 2)), (21, 39), (42, 59)),
                fx("ZAG", Some((1, 3)), (27, 45), (69, 86)),
                fx("LD", Some((1, 4)), (39, 63), (83, 91)),
                fx("MC", Some((3, 1)), (41, 60), (25, 48)),
                fx("MC", Some((3, 2)), (36, 53), (41, 59)),
                fx("MC", Some((3, 3)), (43, 62), (52, 77)),
                fx("CA", Some((5, 1)), (51, 70), (29, 55)),
                fx("CA", Some((5, 3)), (51, 72), (40, 69)),
            ],
        ),
        (
            "4-5-1",
            &[
                GOL,
                fx("ZAG", Some((1, 1)), (23, 37), (26, 39)),
                fx("ZAG", Some((1, 3)), (23, 38), (60, 76)),
                fx("LD", Some((1, 4)), (34, 58), (79, 91)),
                fx("LE", Some((1, 0)), (37, 57), (10, 21)),
                fx("VOL", Some((2, 2)), (36, 51), (41, 59)),
                fx("ALA", Some((3, 0)), (50, 67), (15, 40)),
                fx("MC", Some((3, 1)), (44, 60), (30, 50)),
                fx("MC", Some((3, 3)), (43, 62), (44, 72)),
                fx("ALA", Some((3, 4)), (51, 70), (60, 85)),
                fx("CA", Some((5, 2)), (57, 73), (39, 59)),
            ],
        ),
        (
            "4-1-4-1",
            &[
                GOL,
                fx("ZAG", Some((1, 1)), (24, 37), (26, 39)),
                fx("ZAG", Some((1, 3)), (23, 38), (60, 76)),
                fx("LD", Some((1, 4)), (35, 58), (80, 91)),
                fx("LE", Some((1, 0)), (37, 56), (10, 21)),
                fx("VOL", Some((2, 2)), (36, 51), (42, 59)),
                fx("PE", Some((4, 0)), (49, 68), (15, 40)),
                fx("MC", Some((3, 1)), (46, 60), (29, 50)),
                fx("MC", Some((3, 3)), (43, 62), (46, 72)),
                fx("PD", Some((4, 4)), (51, 70), (63, 86)),
                fx("CA", Some((5, 2)), (57, 74), (39, 58)),
            ],
        ),
        (
            "3-4-3",
            &[
                GOL,
                fx("ZAG", Some((1, 1)), (27, 46), (16, 32)),
                fx("ZAG", Some((1, 2)), (24, 40), (39, 63)),
                fx("ZAG", Some((1, 3)), (26, 49), (69, 83)),
                fx("ALA", Some((3, 0)), (39, 61), (8, 20)),
                fx("MC", Some((3, 1)), (42, 57), (35, 58)),
                fx("MC", Some((3, 3)), (40, 57), (44, 69)),
                fx("ALA", Some((3, 4)), (40, 65), (80, 91)),
                fx("PE", Some((5, 0)), (49, 71), (21, 49)),
                fx("CA", Some((5, 2)), (54, 73), (41, 61)),
                fx("PD", Some((5, 4)), (50, 67), (54, 80)),
            ],
        ),
    ];

    fn inside(v: f32, (a, b): (u8, u8)) -> bool {
        (f32::from(a)..=f32::from(b)).contains(&v)
    }

    /// A tabela casa com o pack: mesmas formacoes, celulas e funcoes.
    #[test]
    fn referencia_e_a_do_pack() {
        let pack = pack_formations();
        assert_eq!(pack.len(), REFERENCIA.len());
        for (id, faixas) in REFERENCIA {
            let (_, cells, _) = pack
                .iter()
                .find(|(f, _, _)| f == id)
                .unwrap_or_else(|| panic!("{id} fora do pack"));
            let mut a: Vec<_> = cells.iter().map(|(p, c)| (p.as_str(), *c)).collect();
            let mut b: Vec<_> = faixas
                .iter()
                .filter_map(|f| f.cel.map(|c| (f.pos, c)))
                .collect();
            a.sort_unstable();
            b.sort_unstable();
            assert_eq!(a, b, "{id}");
        }
    }

    /// Ao vivo (postura 0), cada funcao fica dentro da faixa real em
    /// profundidade e corredor.
    #[test]
    fn ao_vivo_cada_funcao_na_faixa_real() {
        for (id, faixas) in REFERENCIA {
            for f in *faixas {
                let v = LIVE.spot(f.pos, f.cel, (6, 5));
                assert!(inside(v.y, f.x), "{id} {} prof. {}", f.pos, v.y);
                assert!(inside(v.x, f.y), "{id} {} corredor {}", f.pos, v.x);
            }
        }
    }

    /// Na Tatica (campo em pe, 470 x 680 px como no prototipo): o corredor
    /// de cada funcao na faixa real, as linhas na ordem GOL < zaga <=
    /// laterais < volante < meias <= pontas <= CA, e nenhuma camisa ou nome
    /// cobre outro.
    #[test]
    fn tatica_corredor_ordem_e_sem_sobreposicao() {
        for (id, faixas) in REFERENCIA {
            let spots: Vec<(&str, Vec2)> = faixas
                .iter()
                .map(|f| (f.pos, TACTICS.spot(f.pos, f.cel, (6, 5))))
                .collect();
            for (f, (_, v)) in faixas.iter().zip(&spots) {
                assert!(inside(v.x, f.y), "{id} {} corredor {}", f.pos, v.x);
            }
            let line = |set: &[&str]| -> Option<(f32, f32)> {
                let d: Vec<f32> = spots
                    .iter()
                    .filter(|(p, _)| set.contains(p))
                    .map(|(_, v)| v.y)
                    .collect();
                (!d.is_empty()).then(|| {
                    let lo = d.iter().copied().fold(f32::MAX, f32::min);
                    let hi = d.iter().copied().fold(f32::MIN, f32::max);
                    (lo, hi)
                })
            };
            // `true`: a linha seguinte pode empatar com a anterior
            let order: [(&[&str], bool); 7] = [
                (&["GOL"], false),
                (&["ZAG"], false),
                (&["LE", "LD"], true),
                (&["VOL"], false),
                (&["MC", "MEI"], false),
                (&["PE", "PD"], true),
                (&["CA", "SA"], true),
            ];
            let mut prev: Option<f32> = None;
            for (set, tie) in order {
                let Some((lo, hi)) = line(set) else { continue };
                if let Some(p) = prev {
                    assert!(
                        if tie { lo >= p } else { lo > p },
                        "{id}: {set:?} fora de ordem"
                    );
                }
                prev = Some(hi);
            }
            // campo grande (470 x 680): camisa de 44 x 40, nome de ate 68 x
            // 18 px (8 letras; a etiqueta abraca o nome) a 4 px dela e a
            // linha "92% · 74" (ate 64 x 15) logo abaixo.
            let desktop = |v: Vec2| {
                let (cx, top) = (v.x * 4.7, (100.0 - v.y) * 6.8 - 32.0);
                [
                    (cx - 22.0, top, cx + 22.0, top + 40.0),
                    (cx - 34.0, top + 44.0, cx + 34.0, top + 62.0),
                    (cx - 32.0, top + 62.0, cx + 32.0, top + 77.0),
                ]
            };
            // campo compacto (Tatica a 1000 px, 325 x 470, camisa de 30) e
            // celular/gaveta ao vivo no celular (312 x 452, camisa de 28): etiquetas de
            // ate 46 px, o nome 1 px abaixo da camisa e a linha logo depois
            let compact = |w: f32, h: f32, s: f32| {
                move |v: Vec2| {
                    let half = s * 48.0 / 44.0 / 2.0;
                    let (cx, top) = (
                        v.x * w / 100.0,
                        (100.0 - v.y) * h / 100.0 - (s + 24.0) / 2.0,
                    );
                    [
                        (cx - half, top, cx + half, top + s),
                        (cx - 23.0, top + s + 1.0, cx + 23.0, top + s + 16.0),
                        (cx - 23.0, top + s + 16.0, cx + 23.0, top + s + 29.0),
                    ]
                }
            };
            let (c1000, phone) = (compact(325.0, 470.0, 30.0), compact(312.0, 452.0, 28.0));
            let hit = |a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)| {
                a.0 < b.2 && b.0 < a.2 && a.1 < b.3 && b.1 < a.3
            };
            let looks: [(&str, &dyn Fn(Vec2) -> [(f32, f32, f32, f32); 3]); 3] =
                [("1440", &desktop), ("1000", &c1000), ("360", &phone)];
            for (tela, rects) in looks {
                for (i, (pa, a)) in spots.iter().enumerate() {
                    for (pb, b) in &spots[i + 1..] {
                        for ra in rects(*a) {
                            for rb in rects(*b) {
                                assert!(!hit(ra, rb), "{id} ({tela}): {pa} e {pb} se cobrem");
                            }
                        }
                    }
                }
            }
        }
    }

    /// A gaveta ao vivo (decisao 10): no minicampo de 276 x 400 px, camisa
    /// de 30 e etiquetas de 46 px (fonte de 12), nenhuma camisa ou etiqueta
    /// cobre outra nas formacoes do pack.
    #[test]
    fn gaveta_sem_sobreposicao_nas_formacoes() {
        let (w, h, s) = (276.0, 400.0, 30.0);
        let rects = |v: Vec2| {
            let half = s * 48.0 / 44.0 / 2.0;
            let (cx, top) = (
                v.x * w / 100.0,
                (100.0 - v.y) * h / 100.0 - (s + 24.0) / 2.0,
            );
            [
                (cx - half, top, cx + half, top + s),
                (cx - 23.0, top + s + 1.0, cx + 23.0, top + s + 16.0),
                (cx - 23.0, top + s + 16.0, cx + 23.0, top + s + 29.0),
            ]
        };
        let hit = |a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)| {
            a.0 < b.2 && b.0 < a.2 && a.1 < b.3 && b.1 < a.3
        };
        for (id, cells, grid) in pack_formations() {
            let mut spots: Vec<(String, Vec2)> = cells
                .iter()
                .map(|(pos, cel)| (pos.clone(), DRAWER.spot(pos, Some(*cel), grid)))
                .collect();
            spots.push(("GOL".into(), DRAWER.spot("GOL", None, grid)));
            for (i, (pa, a)) in spots.iter().enumerate() {
                // a camisa e as etiquetas dentro do campo
                for r in rects(*a) {
                    assert!(r.1 >= 0.0 && r.3 <= h, "{id}: {pa} fora do campo {r:?}");
                }
                for (pb, b) in &spots[i + 1..] {
                    for ra in rects(*a) {
                        for rb in rects(*b) {
                            assert!(!hit(ra, rb), "{id}: {pa} {a} e {pb} {b} se cobrem");
                        }
                    }
                }
            }
        }
    }

    /// Ao vivo (720 x 410 px), o mesmo esquema dos dois lados: os 22 discos
    /// de 26 px nao se tocam, e cada lado fica no lugar certo.
    #[test]
    fn ao_vivo_dois_times_sem_sobreposicao_e_lados() {
        for (id, cells, grid) in pack_formations() {
            let p = Pitch::new(
                [team(100, &as_ref(&cells)), team(200, &as_ref(&cells))],
                grid,
            );
            let all: Vec<(usize, Vec2)> = (0..2)
                .flat_map(|side| p.shape[side].iter().map(move |v| (side, *v)))
                .collect();
            for side in 0..2 {
                for (i, v) in p.shape[side].iter().enumerate() {
                    let k = p.ids[side][i] - (side as u32 + 1) * 100;
                    let pos = if k == 0 {
                        "GOL"
                    } else {
                        cells[k as usize - 1].0.as_str()
                    };
                    // a esquerda de quem ataca: em cima no mandante, embaixo no visitante
                    let top = v.y < 50.0;
                    match pos {
                        "LE" | "PE" => assert_eq!(top, side == 0, "{id}: {pos} lado {side}"),
                        "LD" | "PD" => assert_eq!(top, side == 1, "{id}: {pos} lado {side}"),
                        "GOL" => assert!(Pitch::d_of(side, *v) < AREA_D, "{id}: goleiro"),
                        _ => {}
                    }
                }
            }
            for (i, (sa, a)) in all.iter().enumerate() {
                for (sb, b) in &all[i + 1..] {
                    let px = ((*a - *b) * VIEW / 100.0).length();
                    assert!(
                        px >= 28.0,
                        "{id}: discos {sa}/{sb} a {px:.0} px em {a:?} {b:?}"
                    );
                }
            }
        }
    }

    /// A menor distancia, em px do campo `view`, entre dois discos vivos do
    /// mesmo time, com o par.
    fn closest(p: &Pitch, view: Vec2) -> (f32, Slot, Slot) {
        let mut best = (f32::MAX, (0, 0), (0, 0));
        for side in 0..2 {
            let alive: Vec<_> = p.alive(side).collect();
            for (k, &a) in alive.iter().enumerate() {
                for &b in &alive[k + 1..] {
                    let d = ((p.pos[side][a] - p.pos[side][b]) * view / 100.0).length();
                    if d < best.0 {
                        best = (d, (side, a), (side, b));
                    }
                }
            }
        }
        best
    }

    /// Uma partida inteira de lances sorteados (gols, chutes, escanteios,
    /// faltas, laterais, impedimentos, defesas, cartoes e trocas), cada
    /// quadro conferido: nenhum par do mesmo time se toca em movimento, no
    /// campo de referencia nem nos campos menores do compacto e do celular.
    #[test]
    fn discos_do_mesmo_time_nunca_se_tocam_em_movimento() {
        const KINDS: [&str; 10] = [
            "golMarcado",
            "golContraMarcado",
            "chuteDado",
            "escanteioConquistado",
            "faltaCometida",
            "lateralRevertido",
            "impedimentoMarcado",
            "defesaDificilFeita",
            "desarmeFeito",
            "penaltiMarcado",
        ];
        for view in [
            Vec2::new(720.0, 410.0),
            Vec2::new(560.0, 300.0),
            Vec2::new(340.0, 200.0),
        ] {
            for seed in 0..6u32 {
                let mut p = Pitch::new([team(100, &F433), team(200, &F442)], (6, 5));
                p.set_view(view);
                let mut r = seed.wrapping_mul(2_654_435_761).wrapping_add(1);
                let mut roll = |n: u32| {
                    r = r.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                    (r >> 16) % n
                };
                // 90 minutos a 1,5 s cada, a 30 quadros por segundo
                let dt = 1.0 / 30.0;
                for frame in 0..(135.0 / dt) as usize {
                    if frame % 20 == 0 {
                        let side = roll(2);
                        let id = 100 * (side + 1) + roll(11);
                        let other = 100 * (side + 1) + roll(11);
                        let kind = KINDS[roll(KINDS.len() as u32) as usize];
                        p.on_event(kind, Some(id), Some(other), false);
                        if kind == "golMarcado" && roll(2) == 0 {
                            p.kickoff(1 - side as usize);
                        }
                    }
                    p.tick(dt, frame as f32 * dt, 0.8);
                    let (d, a, b) = closest(&p, view);
                    assert!(
                        d >= GAP_PX - 0.05,
                        "{view}: seed {seed}, quadro {frame}: {a:?} e {b:?} a {d:.1} px"
                    );
                }
            }
        }
    }

    fn as_ref(cells: &[(String, (u8, u8))]) -> Vec<(&str, (u8, u8))> {
        cells.iter().map(|(p, c)| (p.as_str(), *c)).collect()
    }
}
