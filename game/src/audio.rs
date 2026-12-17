//! FR-55: sons curtos da partida (apito, intervalo, fim, gol a favor, gol do
//! adversário e cartão),
//! sintetizados aqui mesmo: nenhum arquivo de áudio no repositório nem no
//! wasm. No navegador tocam pelo Web Audio; no desktop, por um WAV temporário
//! entregue ao tocador do sistema (`paplay`/`aplay`, `afplay`, PowerShell),
//! sem puxar ALSA para o build.

/// Um som do jogo.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Sfx {
    Apito,
    Intervalo,
    Fim,
    /// Gol do time do usuário: arpejo que sobe.
    Gol,
    /// Gol do adversário (item 6 de 16/12/2026): duas notas graves que descem,
    /// mais curto e mais baixo, para não soar como festa.
    GolAdversario,
    Cartao,
}

/// Taxa de amostragem dos sons.
pub const TAXA: u32 = 22_050;

impl Sfx {
    // o nome e o WAV so servem ao tocador do desktop
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    fn nome(self) -> &'static str {
        match self {
            Self::Apito => "apito",
            Self::Intervalo => "intervalo",
            Self::Fim => "fim",
            Self::Gol => "gol",
            Self::GolAdversario => "gol-adversario",
            Self::Cartao => "cartao",
        }
    }

    /// Notas `(frequência em Hz, segundos)`; 0 Hz é pausa.
    fn notas(self) -> &'static [(f32, f32)] {
        match self {
            Self::Apito => &[(2_900.0, 0.35)],
            Self::Intervalo => &[(2_900.0, 0.25), (0.0, 0.08), (2_900.0, 0.25)],
            Self::Fim => &[
                (2_900.0, 0.25),
                (0.0, 0.08),
                (2_900.0, 0.25),
                (0.0, 0.08),
                (2_900.0, 0.6),
            ],
            Self::Gol => &[(523.0, 0.12), (659.0, 0.12), (784.0, 0.12), (1_047.0, 0.4)],
            Self::GolAdversario => &[(392.0, 0.16), (294.0, 0.32)],
            Self::Cartao => &[(440.0, 0.12), (330.0, 0.2)],
        }
    }

    /// As amostras em `-1.0..=1.0`, já no `volume` (`0..=100`).
    pub fn amostras(self, volume: u32) -> Vec<f32> {
        // o gol do adversario sai a 60% do volume: contido
        let base = if self == Self::GolAdversario {
            0.3
        } else {
            0.5
        };
        let ganho = volume.min(100) as f32 / 100.0 * base;
        let apito = matches!(self, Self::Apito | Self::Intervalo | Self::Fim);
        let mut out = Vec::new();
        for &(hz, dur) in self.notas() {
            let n = (dur * TAXA as f32) as usize;
            for i in 0..n {
                let t = i as f32 / TAXA as f32;
                // envelope curto nas pontas para nao estalar
                let env = (i.min(n - i) as f32 / 200.0).min(1.0);
                let v = if hz == 0.0 {
                    0.0
                } else if apito {
                    // apito: tom com trinado de 30 Hz
                    let trinado = 1.0 + 0.03 * (std::f32::consts::TAU * 30.0 * t).sin();
                    (std::f32::consts::TAU * hz * trinado * t).sin()
                } else {
                    (std::f32::consts::TAU * hz * t).sin()
                };
                out.push(v * env * ganho);
            }
        }
        out
    }
}

/// O WAV mono de 16 bits das amostras.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub fn wav(amostras: &[f32]) -> Vec<u8> {
    let dados = (amostras.len() * 2) as u32;
    let mut b = Vec::with_capacity(44 + dados as usize);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + dados).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes()); // PCM
    b.extend_from_slice(&1u16.to_le_bytes()); // mono
    b.extend_from_slice(&TAXA.to_le_bytes());
    b.extend_from_slice(&(TAXA * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&dados.to_le_bytes());
    for &a in amostras {
        let v = (a.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16;
        b.extend_from_slice(&v.to_le_bytes());
    }
    b
}

/// Toca o som no `volume` (`0..=100`); 0 é mudo. Falha em silêncio: som é
/// enfeite, nunca trava o jogo.
pub fn tocar(som: Sfx, volume: u32) {
    // os testes nao tocam nada
    if volume == 0 || cfg!(test) {
        return;
    }
    plataforma::tocar(som, volume);
}

#[cfg(target_arch = "wasm32")]
mod plataforma {
    use super::{Sfx, TAXA};

    thread_local! {
        static CTX: Option<web_sys::AudioContext> = web_sys::AudioContext::new().ok();
    }

    pub fn tocar(som: Sfx, volume: u32) {
        CTX.with(|ctx| {
            let Some(ctx) = ctx else { return };
            // o navegador so libera o som depois de um gesto do usuario
            let _ = ctx.resume();
            let a = som.amostras(volume);
            let Ok(buf) = ctx.create_buffer(1, a.len() as u32, TAXA as f32) else {
                return;
            };
            if buf.copy_to_channel(&a, 0).is_err() {
                return;
            }
            let Ok(src) = ctx.create_buffer_source() else {
                return;
            };
            src.set_buffer(Some(&buf));
            if src.connect_with_audio_node(&ctx.destination()).is_ok() {
                let _ = src.start();
            }
        });
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod plataforma {
    use std::process::{Command, Stdio};

    use super::Sfx;

    pub fn tocar(som: Sfx, volume: u32) {
        let path = std::env::temp_dir().join(format!("uaifoot-{}-{volume}.wav", som.nome()));
        if !path.exists() && std::fs::write(&path, super::wav(&som.amostras(volume))).is_err() {
            return;
        }
        // a thread espera o tocador acabar: sem processo zumbi
        std::thread::spawn(move || {
            for (cmd, args) in tocadores(&path) {
                let mut c = Command::new(cmd);
                c.args(&args)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null());
                #[cfg(windows)]
                {
                    use std::os::windows::process::CommandExt;
                    // CREATE_NO_WINDOW: sem piscar um console
                    c.creation_flags(0x0800_0000);
                }
                if let Ok(mut filho) = c.spawn() {
                    let _ = filho.wait();
                    return;
                }
            }
        });
    }

    fn tocadores(path: &std::path::Path) -> Vec<(&'static str, Vec<String>)> {
        let p = path.display().to_string();
        if cfg!(target_os = "windows") {
            let script = format!("(New-Object Media.SoundPlayer '{p}').PlaySync()");
            vec![(
                "powershell",
                vec![
                    "-NoProfile".into(),
                    "-WindowStyle".into(),
                    "Hidden".into(),
                    "-Command".into(),
                    script,
                ],
            )]
        } else if cfg!(target_os = "macos") {
            vec![("afplay", vec![p])]
        } else {
            vec![
                ("paplay", vec![p.clone()]),
                ("pw-play", vec![p.clone()]),
                ("aplay", vec!["-q".into(), p]),
            ]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sons_cabem_no_volume_e_o_wav_tem_cabecalho_certo() {
        for s in [
            Sfx::Apito,
            Sfx::Intervalo,
            Sfx::Fim,
            Sfx::Gol,
            Sfx::GolAdversario,
            Sfx::Cartao,
        ] {
            let a = s.amostras(100);
            assert!(!a.is_empty() && a.len() < TAXA as usize * 2);
            assert!(a.iter().all(|v| v.abs() <= 0.5));
            assert!(s.amostras(0).iter().all(|&v| v == 0.0));
            let w = wav(&a);
            assert_eq!(&w[..4], b"RIFF");
            assert_eq!(w.len(), 44 + a.len() * 2);
        }
    }

    #[test]
    fn gol_do_adversario_soa_diferente_do_nosso() {
        assert_ne!(Sfx::Gol.amostras(100), Sfx::GolAdversario.amostras(100));
        assert_ne!(Sfx::Gol.nome(), Sfx::GolAdversario.nome());
    }
}
