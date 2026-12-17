//! Frente UM (13ª rodada): as ações dos modais e fluxos que não têm tela
//! própria no `Action` de sempre. Ficam num enum só ([`Acao`]) para a frente
//! não disputar linhas do `Action` com as outras.
//!
//! - Itens 9, 10, 12 e 14 da 4.3: cursos do técnico, auxiliar e entrosamento
//!   (`cursos_view` do motor); o desenho fica em `screens/carreira.rs`.
//! - G12 (E14): os "+" por atributo, Aplicar e Desfazer na Carreira.
//! - Tela 80: comparar até 3 jogadores.
//!
//! Tudo o que é dinheiro aqui sai do patrimônio do técnico, nunca do caixa
//! do clube (regra da seção "Técnico, cursos e auxiliar" da 4.3).

use uaifoot_core::{CursoTecnico, Money, PerfilAuxiliar, UserCommand};
use uaifoot_engine::views::CursosView;

use crate::Game;
use crate::career::{Career, Res};

/// Quantos jogadores o Comparar mostra lado a lado (tela 80).
pub const MAX_COMPARAR: usize = 3;

/// O estado de tela da frente UM (fora do save), no `Game`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Estado {
    /// G11: o rascunho da proposta de compra aberta no modal.
    pub proposta: Option<Proposta>,
}

/// G11: a proposta em montagem (tela 41).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proposta {
    pub jogador: u32,
    /// O valor ao clube.
    pub valor: Money,
    /// `1` = à vista.
    pub parcelas: u8,
    /// O salário mensal oferecido ao atleta.
    pub salario: Money,
    /// Os anos de contrato oferecidos (`proposta::ANOS`).
    pub anos: u8,
}

/// O que o técnico faz nas telas da frente UM.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Acao {
    /// Inscreve no curso (a licença chega aqui pela confirmação 71c).
    Curso(CursoTecnico),
    /// Contrata (ou troca) o auxiliar.
    Auxiliar(PerfilAuxiliar),
    /// G12: "+" no atributo de índice `i` (ordem de `AtributosTecnico::todos`,
    /// a liderança por último). Só muda o rascunho da tela.
    Ponto(usize),
    /// G12: apaga o rascunho dos "+".
    PontosDesfazer,
    /// G12: manda o rascunho para a fila (vale no próximo dia).
    PontosAplicar,
    /// Tela 80: abre o Comparar com os marcados.
    CompararAbrir,
    /// Tela 80: desmarca todos e fecha.
    CompararLimpar,
    /// G11: abre a proposta de compra do atleta, no pedido do clube.
    PropostaAbrir(u32),
    /// G11: − (`-1`) ou + (`1`) um passo no valor ao clube.
    PropostaValor(i8),
    /// G11: as parcelas (`1` = à vista).
    PropostaParcelas(u8),
    /// G11: − (`-1`) ou + (`1`) um passo no salário ao atleta.
    PropostaSalario(i8),
    /// G11: os anos de contrato ao atleta.
    PropostaAnos(u8),
    /// G11: manda a proposta para a fila do mercado.
    PropostaEnviar,
}

/// O que um curso tem hoje na tela: o estado que decide o botão.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EstadoCurso {
    /// A inscrição passa: o botão "Inscrever" fica ativo.
    Livre,
    /// Já na fila do dia: começa amanhã.
    NaFila,
    /// Em andamento, até o dia.
    EmAndamento(uaifoot_core::Date),
    /// Recusado hoje, com o motivo (o botão fica desabilitado com ele).
    Recusado(uaifoot_core::RecusaCurso),
}

impl Career {
    /// Itens 9 a 12 e 14: cursos, auxiliar e entrosamento do técnico.
    pub fn cursos(&self) -> CursosView {
        uaifoot_engine::views::cursos_view(&self.session.sim_state().world)
    }

    /// O estado do `curso` hoje, já contando os pedidos na fila: o mesmo
    /// ensaio do motor ao receber o pedido, para a tela desabilitar antes do
    /// clique o que seria recusado.
    pub fn estado_curso(&self, curso: CursoTecnico) -> EstadoCurso {
        let w = &self.session.sim_state().world;
        let fila = &w.comandos_do_usuario;
        let licenca = curso == CursoTecnico::Licenca;
        if fila.iter().any(|c| {
            *c == UserCommand::Curso(curso) || (licenca && *c == UserCommand::InscreverCurso)
        }) {
            return EstadoCurso::NaFila;
        }
        let andamento = if licenca {
            w.patrimonio.curso.map(|c| c.conclusao)
        } else {
            w.patrimonio
                .cursos
                .em_andamento
                .iter()
                .find(|c| c.curso == curso)
                .map(|c| c.conclusao)
        };
        if let Some(d) = andamento {
            return EstadoCurso::EmAndamento(d);
        }
        let outras = uaifoot_core::despesas_na_fila(w, fila);
        match uaifoot_core::career::cursos::checar_curso(w, curso, outras) {
            Ok(_) => EstadoCurso::Livre,
            Err(e) => EstadoCurso::Recusado(recusa(e)),
        }
    }

    /// O auxiliar escolhido que está na fila (vale amanhã).
    pub fn auxiliar_na_fila(&self) -> Option<PerfilAuxiliar> {
        let w = &self.session.sim_state().world;
        w.comandos_do_usuario.iter().find_map(|c| match c {
            UserCommand::EscolherAuxiliar(p) => Some(*p),
            _ => None,
        })
    }

    /// A contratação do `perfil` passa hoje? `None` = sim; senão, o motivo.
    pub fn recusa_auxiliar(&self, perfil: PerfilAuxiliar) -> Option<uaifoot_core::RecusaCurso> {
        let w = &self.session.sim_state().world;
        let outras = uaifoot_core::despesas_na_fila(w, &w.comandos_do_usuario);
        uaifoot_core::career::cursos::checar_auxiliar(w, perfil, outras)
            .err()
            .map(recusa)
    }

    /// Pede o `curso`; a recusa volta com a frase da tela.
    pub fn inscrever(&mut self, curso: CursoTecnico) -> Res<()> {
        self.session
            .send(UserCommand::Curso(curso))
            .map_err(crate::erros::mensagem)
    }

    /// Contrata (ou troca) o auxiliar.
    pub fn escolher_auxiliar(&mut self, perfil: PerfilAuxiliar) -> Res<()> {
        self.session
            .send(UserCommand::EscolherAuxiliar(perfil))
            .map_err(crate::erros::mensagem)
    }

    /// G12: os sete atributos da ficha (a liderança por último).
    pub fn atributos7(&self) -> Option<[(&'static str, u8); 7]> {
        let w = &self.session.sim_state().world;
        let t = w.tecnicos.get(w.tecnico_do_usuario()?).ok()?;
        Some(t.ficha.as_ref()?.atributos.todos())
    }

    /// G12: os pontos já distribuídos na fila, por atributo.
    pub fn pontos_na_fila(&self) -> [u8; 7] {
        let w = &self.session.sim_state().world;
        let mut out = [0u8; 7];
        for c in &w.comandos_do_usuario {
            if let UserCommand::Carreira(p) = c {
                for (o, v) in out.iter_mut().zip(p.pontos) {
                    *o = o.saturating_add(v);
                }
            }
        }
        out
    }

    /// G12: manda o rascunho para a fila, conferido pelo motor.
    pub fn distribuir_pontos(&mut self, pontos: [u8; 7]) -> Res<()> {
        let w = &self.session.sim_state().world;
        let pedido = uaifoot_engine::views::career::pedido_distribuir_pontos(w, pontos)
            .map_err(crate::erros::mensagem)?;
        self.session
            .send(UserCommand::Carreira(pedido))
            .map_err(crate::erros::mensagem)
    }

    /// O patrimônio do técnico hoje.
    pub fn patrimonio(&self) -> Money {
        self.session.sim_state().world.patrimonio.saldo
    }
}

/// O `RecusaCurso` de um erro do ensaio; outro erro (regras ausentes) vira
/// "sem técnico", como na `cursos_view`.
fn recusa(e: uaifoot_core::CoreError) -> uaifoot_core::RecusaCurso {
    use uaifoot_core::{CoreError as C, RecusaCurso as R};
    match e {
        C::CursoRecusado(r) => r,
        C::SaldoInsuficiente { falta } => R::SemDinheiro { falta },
        _ => R::SemTecnico,
    }
}

/// O nome do curso na lista e nos avisos.
pub fn nome_curso(c: &Career, curso: CursoTecnico) -> String {
    match curso {
        CursoTecnico::Licenca => {
            let prox = c
                .license()
                .and_then(|(l, _, _)| l.proxima())
                .unwrap_or(uaifoot_core::Licenca::Pro);
            trf!("Licença {}", crate::ui::licenca_nome(prox))
        }
        CursoTecnico::Selecoes => tr!("Seleções").into(),
        CursoTecnico::Exterior => tr!("Exterior").into(),
        CursoTecnico::Atributo(a) => {
            let pts = c
                .session
                .sim_state()
                .world
                .regras_carreira()
                .map_or(2, |r| r.cursos.atributo_pontos);
            format!("{} +{pts}", nome_atributo(a.indice()))
        }
        CursoTecnico::Auxiliar => {
            let nivel = c
                .session
                .sim_state()
                .world
                .patrimonio
                .auxiliar
                .map_or(1, |a| a.nivel + 1);
            trf!("Auxiliar · nível {}", nivel)
        }
    }
}

/// O nome do atributo `i` na ordem de `AtributosTecnico::todos`.
pub fn nome_atributo(i: usize) -> &'static str {
    match i {
        0 => tr!("Tática"),
        1 => tr!("Leitura de jogo"),
        2 => tr!("Motivação"),
        3 => tr!("Gestão de elenco"),
        4 => tr!("Desenvolvimento"),
        5 => tr!("Negociação"),
        _ => tr!("Liderança"),
    }
}

/// O nome do perfil do auxiliar.
pub fn nome_perfil(p: PerfilAuxiliar) -> &'static str {
    match p {
        PerfilAuxiliar::Motivador => tr!("Motivador"),
        PerfilAuxiliar::Estrategista => tr!("Estrategista"),
        PerfilAuxiliar::Disciplinador => tr!("Disciplinador"),
    }
}

/// Executa a ação; todo caminho termina num aviso (D4).
pub fn act(g: &mut Game, a: Acao) {
    match a {
        Acao::Curso(curso) => {
            g.confirmar = None;
            let Some(c) = g.career.as_mut() else { return };
            let nome = nome_curso(c, curso);
            let r = c.inscrever(curso);
            g.done(r, trf!("Inscrito em {}: o curso começa amanhã.", nome));
        }
        Acao::Auxiliar(perfil) => {
            let Some(c) = g.career.as_mut() else { return };
            let r = c.escolher_auxiliar(perfil);
            g.done(
                r,
                trf!("{} contratado: começa amanhã.", nome_perfil(perfil)),
            );
        }
        Acao::Ponto(i) => {
            if let Some(v) = g.pontos.get_mut(i) {
                *v = v.saturating_add(1);
            }
            g.dirty = true;
        }
        Acao::PontosDesfazer => {
            g.pontos = [0; 7];
            g.dirty = true;
        }
        Acao::PontosAplicar => {
            let Some(c) = g.career.as_mut() else { return };
            let n: u32 = g.pontos.iter().map(|&v| u32::from(v)).sum();
            let r = c.distribuir_pontos(g.pontos);
            if r.is_ok() {
                g.pontos = [0; 7];
            }
            g.done(r, trf!("{} ponto(s) aplicado(s): valem amanhã.", n));
        }
        Acao::CompararAbrir => {
            g.compare_open = g.compare.len() >= 2;
            g.drawer = None;
            g.dirty = true;
        }
        Acao::CompararLimpar => {
            g.compare.clear();
            g.compare_open = false;
            g.dirty = true;
        }
        Acao::PropostaAbrir(jogador) => {
            let Some(c) = &g.career else { return };
            let w = &c.session.sim_state().world;
            let id = uaifoot_core::PlayerId(jogador);
            let valor = uaifoot_core::mercado::ofertas::pedido_do_clube(w, id);
            // o contrato começa no que o atleta pede
            let pede = c
                .my_club()
                .map(|k| uaifoot_core::mercado::ofertas::exigencia(w, id, k));
            g.um.proposta = Some(Proposta {
                jogador,
                valor,
                parcelas: 1,
                salario: pede.map_or(Money::ZERO, |t| t.salario),
                anos: pede.map_or(3, |t| t.anos).clamp(2, 4),
            });
            g.drawer = None;
            g.dirty = true;
        }
        Acao::PropostaValor(sinal) => {
            let Some(c) = &g.career else { return };
            let Some(r) = g.um.proposta.as_mut() else {
                return;
            };
            let w = &c.session.sim_state().world;
            let pedido = uaifoot_core::mercado::ofertas::pedido_do_clube(
                w,
                uaifoot_core::PlayerId(r.jogador),
            );
            let passo = crate::screens::passo_da_proposta(pedido);
            r.valor = Money((r.valor.0 + i64::from(sinal) * passo).max(0));
            g.dirty = true;
        }
        Acao::PropostaParcelas(n) => {
            if let Some(r) = g.um.proposta.as_mut() {
                r.parcelas = n;
            }
            g.dirty = true;
        }
        Acao::PropostaSalario(sinal) => {
            let Some(c) = &g.career else { return };
            let Some(r) = g.um.proposta.as_mut() else {
                return;
            };
            let w = &c.session.sim_state().world;
            let id = uaifoot_core::PlayerId(r.jogador);
            let pede = c.my_club().map_or(r.salario, |k| {
                uaifoot_core::mercado::ofertas::exigencia(w, id, k).salario
            });
            let passo = crate::screens::passo_da_proposta(pede);
            // o motor recusa salário zero: o − para num passo
            r.salario = Money((r.salario.0 + i64::from(sinal) * passo).max(passo));
            g.dirty = true;
        }
        Acao::PropostaAnos(n) => {
            if let Some(r) = g.um.proposta.as_mut() {
                r.anos = n;
            }
            g.dirty = true;
        }
        Acao::PropostaEnviar => {
            let Some(r) = g.um.proposta.clone() else {
                return;
            };
            let Some(c) = &g.career else { return };
            let pedido = crate::screens::pedido_da_proposta(&c.session.sim_state().world, &r);
            g.handle(crate::Action::Mercado(pedido));
            // a recusa deixa o modal aberto para ajustar
            if g.toast.as_ref().is_some_and(|t| t.1.is_finite()) {
                g.um.proposta = None;
            }
        }
    }
}
