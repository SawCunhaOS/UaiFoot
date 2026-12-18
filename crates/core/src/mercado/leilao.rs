//! Story 19.1 (AD-21): o leilão de atletas. Com a janela aberta, um clube da
//! IA de elenco cheio põe um atleta em leilão; usuário e IA dão lances até o
//! prazo e o maior lance leva o atleta pelo fluxo normal de transferência.

use serde::{Deserialize, Serialize};

use super::ofertas::{
    JanelasDoDia, TipoOferta, exigencia, orcamento, transfer_ban, validar_contratacao,
    valor_de_mercado,
};
use super::sistema::{cmd, evento, evento_transferencia, forca_media};
use super::{Assunto, Aviso, ComandoMercado, EventoMercado, Transferencia, regras};
use crate::gestao::{clube_do_usuario, financas};
use crate::{
    ClubId, Command, Date, EventPriority, Money, PlayerId, Sampling, SeedTree, SystemTag, World,
};

const PROPOSITO_ABRIR: u32 = 3;
const PROPOSITO_LANCE: u32 = 4;

/// Um leilão aberto.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Leilao {
    pub id: u32,
    pub jogador: PlayerId,
    pub vendedor: ClubId,
    pub lance_minimo: Money,
    /// O maior lance até agora e quem o deu.
    pub lider: Option<(ClubId, Money)>,
    /// O dia em que fecha (com o lance do próprio dia).
    pub prazo: Date,
}

impl Leilao {
    /// O menor lance aceito agora: o mínimo ou o líder mais o incremento.
    pub fn proximo_lance(&self, world: &World) -> Money {
        // saturado: so muda o resultado onde a conta exata estouraria o i64
        // (antes, panico em debug e volta em release); lances reais nao chegam la
        let passo = (self
            .lance_minimo
            .0
            .saturating_mul(i64::from(regras(world).leilao_incremento_bps))
            / 10_000)
            .max(100);
        self.lider
            .map_or(self.lance_minimo, |(_, v)| Money(v.0.saturating_add(passo)))
    }

    /// Dias até o fechamento (`0`: fecha hoje).
    pub fn dias_restantes(&self, hoje: Date) -> i32 {
        self.prazo.days_since(hoje).max(0)
    }
}

/// O leilão do atleta, se houver.
pub fn do_jogador(world: &World, jogador: PlayerId) -> Option<&Leilao> {
    world.mercado.leiloes.iter().find(|l| l.jogador == jogador)
}

/// O lance de `clube` cabe? Para o usuário e para a IA.
pub fn validar_lance(
    world: &World,
    leilao: u32,
    clube: ClubId,
    valor: Money,
) -> Result<(), crate::CoreError> {
    let invalido = |motivo| Err(crate::CoreError::AcaoInvalida { motivo });
    let Some(l) = world.mercado.leiloes.iter().find(|l| l.id == leilao) else {
        return invalido("leilão encerrado");
    };
    if l.vendedor == clube {
        return invalido("o atleta é do seu clube");
    }
    if l.lider.is_some_and(|(c, _)| c == clube) {
        return invalido("seu lance já lidera");
    }
    if valor < l.proximo_lance(world) {
        return invalido("lance abaixo do mínimo");
    }
    if valor > orcamento(world, clube) {
        return invalido("acima do orçamento de reforços");
    }
    validar_contratacao(world, clube, l.jogador, false)
}

/// O leilão do dia: fecha os vencidos, dá os lances da IA e talvez abre um.
pub(crate) fn dia(world: &World, seed: u64, out: &mut Vec<Command>) {
    let r = regras(world);
    fechar_vencidos(world, out);
    if !r.leiloes {
        return;
    }
    let ia = ia_clubes(world);
    let janelas = JanelasDoDia::new(world);
    for l in world
        .mercado
        .leiloes
        .iter()
        .filter(|l| l.prazo > world.data)
    {
        lance_ia(world, &janelas, seed, l, &ia, out);
    }
    abrir(world, &janelas, seed, &ia, out);
}

/// Os clubes da IA com mercado (sem o usuário nem os estrangeiros).
fn ia_clubes(world: &World) -> Vec<ClubId> {
    let usuario = clube_do_usuario(world);
    world
        .gestao
        .financas
        .keys()
        .copied()
        .filter(|&c| Some(c) != usuario && !world.clubes_estrangeiros.contains(&c))
        .collect()
}

/// No prazo o maior lance leva o atleta; quem venceu sendo o usuário recebe o
/// aviso na Caixa. Lance que não cabe mais (orçamento, janela) cai.
fn fechar_vencidos(world: &World, out: &mut Vec<Command>) {
    let usuario = clube_do_usuario(world);
    for l in world
        .mercado
        .leiloes
        .iter()
        .filter(|l| l.prazo <= world.data)
    {
        out.push(cmd(ComandoMercado::FecharLeilao { leilao: l.id }));
        let Some((comprador, valor)) = l.lider else {
            continue;
        };
        let segue = world
            .mercado
            .contratos
            .get(&l.jogador)
            .is_some_and(|k| k.clube == l.vendedor);
        let ok = segue
            && validar_contratacao(world, comprador, l.jogador, false).is_ok()
            && orcamento(world, comprador) >= valor;
        if Some(comprador) == usuario {
            let aviso = if ok {
                Aviso::LeilaoVencido
            } else {
                Aviso::Cancelada
            };
            out.push(cmd(ComandoMercado::AbrirItem {
                assunto: Assunto::Aviso {
                    jogador: l.jogador,
                    clube: l.vendedor,
                    aviso,
                },
                opcoes: 1,
                padrao: 0,
                urgente: false,
            }));
        }
        if !ok {
            continue;
        }
        let termos = exigencia(world, l.jogador, comprador);
        out.push(cmd(ComandoMercado::Transferir(Box::new(Transferencia {
            jogador: l.jogador,
            de: Some(l.vendedor),
            para: comprador,
            tipo: TipoOferta::Compra,
            valor,
            parcelas: 1,
            bonus: Money::ZERO,
            revenda_bps: 0,
            termos,
        }))));
        evento_transferencia(
            world,
            out,
            l.jogador,
            Some(l.vendedor),
            comprador,
            valor,
            TipoOferta::Compra,
        );
    }
}

/// Um clube da IA interessado cobre o lance: o atleta está na faixa de força
/// do elenco, o lance cabe na verba e o salário na folha. Entre os que
/// querem, dá o lance quem tem mais verba.
fn lance_ia(
    world: &World,
    janelas: &JanelasDoDia,
    seed: u64,
    l: &Leilao,
    ia: &[ClubId],
    out: &mut Vec<Command>,
) {
    let r = regras(world);
    let Ok(p) = world.jogadores.get(l.jogador) else {
        return;
    };
    let forca = financas::forca(world, p);
    let valor = l.proximo_lance(world);
    let mut rng = SeedTree::stream(
        seed,
        SystemTag::Mercado,
        PROPOSITO_LANCE,
        world.data,
        l.id,
        None,
    );
    let rf = financas::regras(world);
    let mut melhor: Option<(Money, ClubId)> = None;
    for &c in ia {
        // o sorteio sai para todos, na ordem dos IDs: o resultado não depende
        // de quem foi filtrado antes
        let quer = rng.chance_bps(r.chance_lance_ia_bps).unwrap_or(false);
        if !quer || c == l.vendedor || l.lider.is_some_and(|(x, _)| x == c) {
            continue;
        }
        if !janelas.aberta(c, world.data) || transfer_ban(world, c) {
            continue;
        }
        let Ok(k) = world.clubes.get(c) else { continue };
        if k.profissionais.len() >= usize::from(r.elenco_maximo) {
            continue;
        }
        let media = forca_media(world, c);
        if forca < media.saturating_sub(2) || forca > media.saturating_add(8) {
            continue;
        }
        let verba = orcamento(world, c);
        let salario = exigencia(world, l.jogador, c).salario;
        let folha = financas::folha(world, &rf, c);
        if verba < valor || folha.0 + salario.0 > financas::teto_folha(world, c).0 {
            continue;
        }
        if melhor.is_none_or(|(v, _)| verba > v) {
            melhor = Some((verba, c));
        }
    }
    if let Some((_, clube)) = melhor {
        out.push(cmd(ComandoMercado::Lance {
            leilao: l.id,
            clube,
            valor,
        }));
    }
}

/// Com a janela aberta, de vez em quando um clube da IA acima do elenco ideal
/// leiloa um atleta de até 31 anos que não esteja em outra negociação.
fn abrir(world: &World, janelas: &JanelasDoDia, seed: u64, ia: &[ClubId], out: &mut Vec<Command>) {
    let r = regras(world);
    if world.mercado.leiloes.len() >= usize::from(r.leiloes_max) {
        return;
    }
    let mut rng = SeedTree::stream(
        seed,
        SystemTag::Mercado,
        PROPOSITO_ABRIR,
        world.data,
        0,
        None,
    );
    if !rng.chance_bps(r.chance_leilao_bps).unwrap_or(false) {
        return;
    }
    let Ok(prazo) = world.data.add_days(i32::from(r.leilao_dias.max(1))) else {
        return;
    };
    let vendedores: Vec<ClubId> = ia
        .iter()
        .copied()
        .filter(|&c| janelas.aberta(c, world.data) && janelas.aberta(c, prazo))
        .filter(|&c| {
            world
                .clubes
                .get(c)
                .is_ok_and(|k| k.profissionais.len() > usize::from(r.elenco_ideal))
        })
        .collect();
    let Ok(n) = u32::try_from(vendedores.len()) else {
        return;
    };
    let Some(&vendedor) = rng.below(n).ok().and_then(|i| vendedores.get(i as usize)) else {
        return;
    };
    let Ok(c) = world.clubes.get(vendedor) else {
        return;
    };
    let livres: Vec<PlayerId> = c
        .profissionais
        .iter()
        .copied()
        .filter(|&j| {
            world
                .jogadores
                .get(j)
                .is_ok_and(|p| p.idade_em(world.data) <= 31)
                && world
                    .mercado
                    .contratos
                    .get(&j)
                    .is_some_and(|k| k.clube == vendedor && k.emprestimo.is_none())
                && !super::ofertas::negociando(&world.mercado, j)
                && !world.mercado.rumores.iter().any(|x| x.jogador == j)
        })
        .collect();
    let Ok(n) = u32::try_from(livres.len()) else {
        return;
    };
    let Some(&jogador) = rng.below(n).ok().and_then(|i| livres.get(i as usize)) else {
        return;
    };
    let minimo = valor_de_mercado(world, jogador).0 * i64::from(r.leilao_minimo_bps) / 10_000;
    out.push(cmd(ComandoMercado::AbrirLeilao(Leilao {
        id: world.mercado.prox_leilao,
        jogador,
        vendedor,
        lance_minimo: Money(minimo.max(100)),
        lider: None,
        prazo,
    })));
    evento(
        out,
        EventPriority::Feed,
        EventoMercado::Leilao {
            clube: vendedor,
            jogador,
        },
    );
}
