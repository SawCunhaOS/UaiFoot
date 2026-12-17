//! FR-55 e fase 6 da seção 5.2: os 17 sons do jogo, arquivos Ogg Vorbis curtos
//! em `assets/sfx/` (feitos no `soundcraft`; a sessão-fonte fica em
//! `Docs/fontes-14c/uaifoot-sfx.session`), tocados pelo `bevy_audio` no
//! desktop e na web (decisão 1 da 5.2: aceita a dependência ALSA no Linux).
//!
//! Quem quer um som chama [`crate::Game::som`]: o pedido entra na fila do
//! `Game` e [`tocar_fila`] o toca no fim do quadro, no volume das
//! Configurações (o da interface ou o da partida, 0 = mudo).

use std::collections::BTreeMap;

use bevy::audio::{AudioPlayer, AudioSource, PlaybackSettings, Volume};
use bevy::prelude::*;

/// Um som do jogo. Os oito primeiros são da interface (volume "Sons da
/// interface"); os outros nove, da partida (volume "Som da partida").
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Sfx {
    /// Qualquer ação sem som próprio (botão, aba, atalho).
    Clique,
    /// O "Confirmar" de um diálogo de confirmação.
    Confirmar,
    /// Fechar sem fazer: "Cancelar" do diálogo, Voltar.
    Cancelar,
    /// Um erro na faixa de aviso.
    Erro,
    /// Um aviso de sucesso na faixa (toast).
    Toast,
    /// Mensagem nova na Caixa durante o avanço.
    Mensagem,
    /// O avanço parou e mostra o resumo dos dias.
    Avanco,
    /// O clube do usuário foi campeão.
    Conquista,
    /// Início de cada tempo.
    Apito,
    Intervalo,
    /// Fim da partida.
    Fim,
    /// Gol do time do usuário: arpejo que sobe.
    Gol,
    /// Gol do adversário (item 6 de 16/12/2026): duas notas que descem, mais
    /// baixo, para não soar como festa.
    GolAdversario,
    /// Cartão amarelo.
    Cartao,
    CartaoVermelho,
    Substituicao,
    Lesao,
}

impl Sfx {
    /// Todos os sons, na ordem do enum (o teste confere os arquivos de cada).
    pub const TODOS: [Sfx; 17] = [
        Sfx::Clique,
        Sfx::Confirmar,
        Sfx::Cancelar,
        Sfx::Erro,
        Sfx::Toast,
        Sfx::Mensagem,
        Sfx::Avanco,
        Sfx::Conquista,
        Sfx::Apito,
        Sfx::Intervalo,
        Sfx::Fim,
        Sfx::Gol,
        Sfx::GolAdversario,
        Sfx::Cartao,
        Sfx::CartaoVermelho,
        Sfx::Substituicao,
        Sfx::Lesao,
    ];

    /// O nome do arquivo em `assets/sfx/`, sem o `.ogg`.
    pub fn nome(self) -> &'static str {
        match self {
            Self::Clique => "clique",
            Self::Confirmar => "confirmar",
            Self::Cancelar => "cancelar",
            Self::Erro => "erro",
            Self::Toast => "toast",
            Self::Mensagem => "mensagem",
            Self::Avanco => "avanco",
            Self::Conquista => "conquista",
            Self::Apito => "apito",
            Self::Intervalo => "intervalo",
            Self::Fim => "fim",
            Self::Gol => "gol",
            Self::GolAdversario => "gol-adversario",
            Self::Cartao => "cartao",
            Self::CartaoVermelho => "cartao-vermelho",
            Self::Substituicao => "substituicao",
            Self::Lesao => "lesao",
        }
    }

    /// O caminho do asset (relativo a `assets/`).
    pub fn arquivo(self) -> String {
        format!("sfx/{}.ogg", self.nome())
    }

    /// Som da interface (volume "Sons da interface") ou da partida.
    pub fn da_interface(self) -> bool {
        self <= Self::Conquista
    }
}

/// Os sons carregados no início (são ~140 KB ao todo: cabem na memória).
#[derive(Resource)]
pub struct Sons(BTreeMap<Sfx, Handle<AudioSource>>);

/// Carrega os 17 sons.
pub fn carregar(mut commands: Commands, assets: Res<AssetServer>) {
    let mapa = Sfx::TODOS
        .iter()
        .map(|&s| (s, assets.load(s.arquivo())))
        .collect();
    commands.insert_resource(Sons(mapa));
}

/// O ganho do volume `0..=100` das Configurações. O nível vai ao quadrado
/// (skill `audio-design`): 30 dá -21 dB, 60 dá -9 dB, 100 dá 0 dB.
pub fn ganho(volume: u32) -> Volume {
    let x = volume.min(100) as f32 / 100.0;
    Volume::Linear(x * x)
}

/// Toca o que entrou na fila do `Game` neste quadro, cada som uma vez só (o
/// avanço instantâneo pode pedir dezenas de "mensagem" num quadro). Som é
/// enfeite: sem o recurso ou no mudo, a fila só esvazia.
pub fn tocar_fila(mut commands: Commands, mut game: ResMut<crate::Game>, sons: Option<Res<Sons>>) {
    if game.sfx.is_empty() {
        return;
    }
    // esvaziar a fila nao e mudanca de tela: nao acorda o redesenho
    let fila = std::mem::take(&mut game.bypass_change_detection().sfx);
    let Some(sons) = sons else { return };
    let mut tocados: Vec<Sfx> = Vec::new();
    for s in fila {
        if tocados.contains(&s) {
            continue;
        }
        tocados.push(s);
        let volume = if s.da_interface() {
            game.prefs.ui_volume
        } else {
            game.prefs.volume
        };
        if volume == 0 {
            continue;
        }
        if let Some(h) = sons.0.get(&s) {
            commands.spawn((
                AudioPlayer(h.clone()),
                PlaybackSettings::DESPAWN.with_volume(ganho(volume)),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ASSETS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets");

    #[test]
    fn todo_som_tem_arquivo_ogg_curto() {
        let mut total = 0;
        for s in Sfx::TODOS {
            let path = format!("{ASSETS}/{}", s.arquivo());
            let bytes = std::fs::read(&path).unwrap_or_default();
            assert_eq!(
                bytes.get(..4),
                Some(&b"OggS"[..]),
                "{path} sumiu ou não é Ogg"
            );
            // som curto: nenhum passa de 16 KB
            assert!(bytes.len() < 16 * 1024, "{path} tem {} bytes", bytes.len());
            total += bytes.len();
        }
        // o build web baixa todos: o conjunto fica abaixo de 200 KB
        assert!(total < 200 * 1024, "os sons somam {total} bytes");
    }

    #[test]
    fn nomes_sao_unicos_e_a_pasta_nao_tem_som_orfao() {
        let mut nomes: Vec<_> = Sfx::TODOS.iter().map(|s| s.nome()).collect();
        nomes.sort_unstable();
        nomes.dedup();
        assert_eq!(nomes.len(), 17);
        let mut na_pasta: Vec<String> = std::fs::read_dir(format!("{ASSETS}/sfx"))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .collect();
        na_pasta.sort_unstable();
        let mut esperados: Vec<String> = nomes.iter().map(|n| format!("{n}.ogg")).collect();
        esperados.sort_unstable();
        assert_eq!(na_pasta, esperados);
    }

    #[test]
    fn interface_e_partida_dividem_os_sons() {
        let ui = Sfx::TODOS.iter().filter(|s| s.da_interface()).count();
        assert_eq!(ui, 8);
        assert!(!Sfx::Apito.da_interface() && Sfx::Clique.da_interface());
    }

    #[test]
    fn volume_zero_e_mudo_e_cem_e_ganho_cheio() {
        assert_eq!(ganho(0), Volume::Linear(0.0));
        assert_eq!(ganho(100), Volume::Linear(1.0));
        assert_eq!(ganho(300), Volume::Linear(1.0));
    }

    /// A fila toca cada som uma vez, no volume certo, e respeita o mudo.
    #[test]
    fn fila_toca_uma_vez_e_respeita_o_mudo() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(crate::Game::new())
            .insert_resource(Sons(
                Sfx::TODOS.iter().map(|&s| (s, Handle::default())).collect(),
            ))
            .add_systems(Update, tocar_fila);
        {
            let mut g = app.world_mut().resource_mut::<crate::Game>();
            g.prefs.ui_volume = 0;
            g.prefs.volume = 100;
            for s in [Sfx::Gol, Sfx::Gol, Sfx::Clique, Sfx::Apito] {
                g.som(s);
            }
        }
        app.update();
        let tocando: Vec<f32> = app
            .world_mut()
            .query::<&PlaybackSettings>()
            .iter(app.world())
            .map(|p| p.volume.to_linear())
            .collect();
        // Gol e Apito (a partida a 100); o clique da interface fica mudo
        assert_eq!(tocando, vec![1.0, 1.0]);
        assert!(app.world().resource::<crate::Game>().sfx.is_empty());
    }
}
