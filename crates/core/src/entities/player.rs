use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use uaifoot_rules::{Attribute, Familiarity, PlayerRulesDef, Position, TraitId};

use crate::{Date, NameId, NationId, Slug};

/// Setor de campo; a ordem e a da declaracao (chave dos indices por setor).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Setor {
    Goleiro,
    Defesa,
    Meio,
    Ataque,
}

impl Setor {
    /// Setor da primeira posicao [`Familiarity::Natural`] na ordem de
    /// [`Position`]; `None` sem posicao natural.
    pub fn natural(posicoes: &BTreeMap<Position, Familiarity>) -> Option<Self> {
        let (&posicao, _) = posicoes.iter().find(|&(_, &f)| f == Familiarity::Natural)?;
        Some(match posicao {
            Position::Gol => Self::Goleiro,
            Position::Zag | Position::Ld | Position::Le | Position::Ala => Self::Defesa,
            Position::Vol | Position::Mc | Position::Mei => Self::Meio,
            Position::Pd | Position::Pe | Position::Sa | Position::Ca => Self::Ataque,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TechnicalAttrs {
    pub finalizacao: u8,
    pub passe: u8,
    pub drible: u8,
    pub cruzamento: u8,
    pub desarme: u8,
    pub cabeceio: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PhysicalAttrs {
    pub velocidade: u8,
    pub resistencia: u8,
    pub forca: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MentalAttrs {
    pub posicionamento: u8,
    pub decisao: u8,
    pub lideranca: u8,
    pub temperamento: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GoalkeeperAttrs {
    pub reflexo: u8,
    pub posicionamento: u8,
    pub saida_do_gol: u8,
}

/// Os atributos base, cada um em `1..=99`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Attributes {
    pub tecnicos: TechnicalAttrs,
    pub fisicos: PhysicalAttrs,
    pub mentais: MentalAttrs,
    pub goleiro: GoalkeeperAttrs,
}

impl Attributes {
    pub fn get(&self, atributo: Attribute) -> u8 {
        match atributo {
            Attribute::Finalizacao => self.tecnicos.finalizacao,
            Attribute::Passe => self.tecnicos.passe,
            Attribute::Drible => self.tecnicos.drible,
            Attribute::Cruzamento => self.tecnicos.cruzamento,
            Attribute::Desarme => self.tecnicos.desarme,
            Attribute::Cabeceio => self.tecnicos.cabeceio,
            Attribute::Velocidade => self.fisicos.velocidade,
            Attribute::Resistencia => self.fisicos.resistencia,
            Attribute::Forca => self.fisicos.forca,
            Attribute::Posicionamento => self.mentais.posicionamento,
            Attribute::Decisao => self.mentais.decisao,
            Attribute::Lideranca => self.mentais.lideranca,
            Attribute::Temperamento => self.mentais.temperamento,
            Attribute::Reflexo => self.goleiro.reflexo,
            Attribute::PosicionamentoGoleiro => self.goleiro.posicionamento,
            Attribute::SaidaDoGol => self.goleiro.saida_do_gol,
        }
    }
}

/// O estado dinamico do atleta.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PlayerState {
    /// 0..=100; sem valor no pack, o inicial vem da seed (`50..=70`).
    pub moral: u8,
    /// 0..=100.
    pub condicao: u8,
    /// 0..=100 (multiplos de 5 quando derivada da forma em meias estrelas).
    pub forma: u8,
    /// Dias que faltam para a lesao sarar; 0 = apto.
    pub lesao: u16,
    /// Jogos que faltam cumprir; 0 = liberado.
    pub suspensao: u8,
    /// Amarelos acumulados desde a ultima suspensao por amarelos.
    // ponytail: um acumulado so; separar por competicao quando elas existirem
    pub amarelos: u8,
    /// Primeiro dia em que a lesao vale; `None` = ja valia na criacao.
    pub lesao_desde: Option<Date>,
    /// Idem, para a suspensao.
    pub suspensao_desde: Option<Date>,
    /// Flag de craque do jogo para o dobro do bicho (sem movimentar caixa no `0.1`).
    pub craque_bicho_dobrado: bool,
    /// Ultima data em que atuou em partida (impede recuperacao fisica no dia do jogo).
    pub atuou_no_dia: Option<Date>,
}

/// Limite de entradas guardadas no historico recente de notas do atleta.
pub const MAX_HISTORICO_NOTAS: usize = 10;

/// Limite maximo da janela circular de notas validas usada na forma recente.
pub const MAX_JANELA_FORMA: usize = 20;

/// Acumulador de notas da temporada e historico recente (em meias estrelas:
/// `1..=20` = `0,5..=10,0`; `None` = `"s/n"`).
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct SeasonRatingStats {
    /// Jogos avaliados na temporada (exclui `"s/n"`).
    pub jogos_avaliados: u16,
    /// Soma das meias estrelas dos jogos avaliados na temporada.
    pub soma_meias_estrelas: u32,
    /// Ultimas notas recebidas (mais recente no fim), limitadas a [`MAX_HISTORICO_NOTAS`].
    pub historico_recente: Vec<Option<u8>>,
    /// Janela fixa das ultimas notas validas (ignora `"s/n"`), limitada a [`MAX_JANELA_FORMA`].
    pub ultimas_notas_validas: Vec<u8>,
}

impl SeasonRatingStats {
    /// Registra uma nota de partida (`None` = `"s/n"` nao altera a media nem a forma).
    pub fn registrar(&mut self, half_stars: Option<u8>) {
        if let Some(hs) = half_stars {
            if self.jogos_avaliados < u16::MAX {
                self.jogos_avaliados += 1;
                self.soma_meias_estrelas = self.soma_meias_estrelas.saturating_add(u32::from(hs));
            }
            if self.ultimas_notas_validas.len() >= MAX_JANELA_FORMA {
                let excedente = self.ultimas_notas_validas.len() + 1 - MAX_JANELA_FORMA;
                self.ultimas_notas_validas.drain(..excedente);
            }
            self.ultimas_notas_validas.push(hs);
        }
        if self.historico_recente.len() >= MAX_HISTORICO_NOTAS {
            let excedente = self.historico_recente.len() + 1 - MAX_HISTORICO_NOTAS;
            self.historico_recente.drain(..excedente);
        }
        self.historico_recente.push(half_stars);
    }

    /// Media das ultimas `janela` notas validas em meias estrelas (`1..=20`),
    /// arredondada ao inteiro mais proximo; `None` se nao houver notas validas.
    pub fn forma_meias_estrelas(&self, janela: u8) -> Option<u8> {
        let n = usize::from(janela).min(self.ultimas_notas_validas.len());
        if n == 0 {
            return None;
        }
        let inicio = self.ultimas_notas_validas.len() - n;
        let slice = self.ultimas_notas_validas.get(inicio..)?;
        let soma: u32 = slice.iter().map(|&v| u32::from(v)).sum();
        let n_u32 = n as u32;
        Some(((soma + n_u32 / 2) / n_u32).clamp(1, 20) as u8)
    }

    /// Zera a conta da temporada na virada (story 10.10): o ganho por jogar
    /// da virada seguinte olha só os jogos dela. Antes nada zerava e os jogos
    /// e a média eram os da carreira. A forma e o histórico atravessam a
    /// virada.
    pub fn nova_temporada(&mut self) {
        self.jogos_avaliados = 0;
        self.soma_meias_estrelas = 0;
    }

    /// Media da temporada em centesimos de ponto (`800` = `8,00`), ou `None` se
    /// houver menos de `min_jogos` jogos avaliados.
    pub fn media_centesimos(&self, min_jogos: u16) -> Option<u16> {
        if self.jogos_avaliados == 0 || self.jogos_avaliados < min_jogos {
            return None;
        }
        let jogos = u64::from(self.jogos_avaliados);
        let numerador = u64::from(self.soma_meias_estrelas) * 50 + jogos / 2;
        u16::try_from(numerador / jogos).ok()
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Player {
    pub origem: Option<Slug>,
    pub nome: NameId,
    /// Nacionalidade.
    pub pais: NationId,
    pub nascimento: Date,
    pub atributos: Attributes,
    /// Oculto, 1..=99: as Views so mostram a faixa.
    pub potencial: u8,
    /// Ate 2, do catalogo das regras.
    pub caracteristicas: Vec<TraitId>,
    /// Posicao ausente vale [`Familiarity::Improvisado`].
    pub posicoes: BTreeMap<Position, Familiarity>,
    pub estado: PlayerState,
    /// Acumulador de notas na temporada e historico recente.
    pub notas_temporada: SeasonRatingStats,
    /// Atua fora do pais (gerado no `new_game`, sem clube do jogo).
    pub no_exterior: bool,
    /// Pendurou as chuteiras na virada: fora de clubes, convocacoes e evolucao.
    pub aposentado: bool,
}

impl Player {
    pub fn familiaridade(&self, posicao: Position) -> Familiarity {
        self.posicoes
            .get(&posicao)
            .copied()
            .unwrap_or(Familiarity::Improvisado)
    }

    pub fn setor(&self) -> Option<Setor> {
        Setor::natural(&self.posicoes)
    }

    /// Idade em anos completos na `data` informada (sem alterar `nascimento`).
    pub fn idade_em(&self, data: Date) -> u8 {
        // uma conversao por data: era ~5% da temporada com seis
        let ((ano, mes, dia), (nasc, mes_n, dia_n)) = (data.ymd(), self.nascimento.ymd());
        let anos = ano.saturating_sub(nasc);
        let antes_aniversario = (mes, dia) < (mes_n, dia_n);
        anos.saturating_sub(i32::from(antes_aniversario))
            .clamp(0, i32::from(u8::MAX)) as u8
    }
}

/// Forca do jogador na posicao, em pontos-base (`0..=10_000`): a media dos
/// atributos pelos pesos da posicao, menos a perda de posicao
/// ([`crate::tactics::posicoes::perda_bps`]: familiaridade e matriz). Posicao
/// sem pesos nas regras vale 0.
pub fn forca_efetiva_posicao(p: &Player, pos: Position, rules: &PlayerRulesDef) -> u16 {
    let soma: u64 = rules.pesos.get(&pos).map_or(0, |pesos| {
        pesos
            .iter()
            .map(|(&atributo, &peso)| u64::from(p.atributos.get(atributo)) * u64::from(peso))
            .sum()
    });
    // com pesos somando 10_000: atributos 1..=99 dao 100..=9_900
    let base_bps = ((soma + 50) / 100).min(10_000);
    let perda = crate::tactics::posicoes::perda_bps(p, pos, rules);
    let fator_bps = u64::from(10_000u16.saturating_sub(perda));
    // base e fator vao ate 10_000, entao o resultado cabe em u16
    ((base_bps * fator_bps + 5_000) / 10_000) as u16
}
