//! Fase 6 da 5.2: os icones e os sons existem onde o jogo, o manifest do PWA
//! e o service worker os procuram. Um arquivo que some (ou um nome que muda
//! de um lado so) falha aqui, sem janela nem rede.

use std::path::Path;

const GAME: &str = env!("CARGO_MANIFEST_DIR");

/// Largura e altura de um PNG, lidas do cabecalho IHDR.
fn png_tamanho(path: &Path) -> Option<(u32, u32)> {
    let b = std::fs::read(path).ok()?;
    if b.get(..8)? != b"\x89PNG\r\n\x1a\n" {
        return None;
    }
    let w = u32::from_be_bytes(b.get(16..20)?.try_into().ok()?);
    let h = u32::from_be_bytes(b.get(20..24)?.try_into().ok()?);
    Some((w, h))
}

#[test]
fn todo_icone_da_interface_existe_em_64_px() {
    for n in crate::ui::ICONS {
        let p = Path::new(GAME).join(format!("assets/icons/{n}.png"));
        assert_eq!(png_tamanho(&p), Some((64, 64)), "{}", p.display());
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn icone_da_janela_decodifica() {
    let (rgba, w, h) = crate::icone_rgba().unwrap_or_default();
    assert_eq!((w, h), (256, 256));
    assert_eq!(rgba.len(), 256 * 256 * 4);
}

#[test]
fn manifest_aponta_para_icones_do_tamanho_declarado() {
    let txt = std::fs::read_to_string(Path::new(GAME).join("web/manifest.webmanifest"))
        .unwrap_or_default();
    let m: serde_json::Value = serde_json::from_str(&txt).unwrap_or_default();
    let icons = m["icons"].as_array().cloned().unwrap_or_default();
    let mut propositos = Vec::new();
    for i in &icons {
        let src = i["src"].as_str().unwrap_or_default();
        let p = Path::new(GAME).join("web").join(src);
        assert!(p.is_file(), "manifest aponta para {src}, que não existe");
        if let Some((w, h)) = png_tamanho(&p) {
            assert_eq!(
                i["sizes"].as_str(),
                Some(format!("{w}x{h}").as_str()),
                "{src}"
            );
        }
        propositos.push(i["purpose"].as_str().unwrap_or("any").to_owned());
    }
    // o Chrome pede 192 e 512 para instalar, e o maskable para o Android
    for s in ["192x192", "512x512"] {
        assert!(icons.iter().any(|i| i["sizes"] == s), "falta o {s}");
    }
    assert!(propositos.iter().any(|p| p == "maskable"));
}

/// Tudo o que o service worker guarda existe no build (ou e gerado nele), e
/// todo icone e som do jogo esta na lista (sem ele, o jogo sem rede fica mudo
/// ou sem icone).
#[test]
fn sw_guarda_todos_os_assets() {
    let sw = std::fs::read_to_string(Path::new(GAME).join("web/sw.js")).unwrap_or_default();
    let lista: Vec<&str> = sw
        .split("const FILES = [")
        .nth(1)
        .and_then(|r| r.split("];").next())
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.trim().strip_prefix('"')?.strip_suffix("\","))
        .collect();
    // o build-web.sh gera estes tres
    let gerados = ["./", "uaifoot.js", "uaifoot_bg.wasm"];
    for f in &lista {
        if gerados.contains(f) {
            continue;
        }
        let p = match f.strip_prefix("assets/") {
            Some(a) => Path::new(GAME).join("assets").join(a),
            None => Path::new(GAME).join("web").join(f),
        };
        assert!(p.is_file(), "sw.js guarda {f}, que não existe");
    }
    for n in crate::ui::ICONS {
        let f = format!("assets/icons/{n}.png");
        assert!(lista.contains(&f.as_str()), "sw.js sem {f}");
    }
    for s in crate::audio::Sfx::TODOS {
        let f = format!("assets/{}", s.arquivo());
        assert!(lista.contains(&f.as_str()), "sw.js sem {f}");
    }
}
