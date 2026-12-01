//! Gerador deterministico de PNGs padrao (escudo 60x60 e camisa 55x55) em Rust
//! puro, usado como fallback quando um clube importado do Brasfoot nao possui
//! PNG proprio de escudo ou camisa.

/// Gera um escudo padrao `60x60` RGBA em PNG usando `cor1` e `cor2` (`#rrggbb`).
pub fn generate_shield_png(cor1: &str, cor2: &str) -> Vec<u8> {
    let c1 = parse_hex_rgb(cor1, [0x1b, 0x2a, 0x49]);
    let c2 = parse_hex_rgb(cor2, [0xff, 0xff, 0xff]);
    let border = darken(c1, 35);
    let w = 60usize;
    let h = 60usize;
    let mut rgba = vec![0u8; w * h * 4];

    for y in 0..h {
        for x in 0..w {
            let (inside, on_border) = shield_mask(x as i32, y as i32);
            if !inside {
                continue;
            }
            let color = if on_border {
                border
            } else if y < 18 {
                c1
            } else if y < 21 {
                c2
            } else if ((x / 8) % 2) == 0 {
                c1
            } else {
                c2
            };
            put_px(&mut rgba, w, x, y, color);
        }
    }
    encode_png_rgba(w as u32, h as u32, &rgba)
}

/// Gera uma camisa padrao `55x55` RGBA em PNG usando `primary` e `secondary`.
/// `kit_num`: `1` = listrada/faixa com `primary` dominante; `2` = limpa com detalhes.
pub fn generate_jersey_png(primary: &str, secondary: &str, kit_num: u8) -> Vec<u8> {
    let c1 = parse_hex_rgb(primary, [0x1b, 0x2a, 0x49]);
    let c2 = parse_hex_rgb(secondary, [0xff, 0xff, 0xff]);
    let outline = darken(c1, 45);
    let w = 55usize;
    let h = 55usize;
    let mut rgba = vec![0u8; w * h * 4];

    for y in 0..h {
        for x in 0..w {
            let xi = x as i32;
            let yi = y as i32;
            let inside = jersey_inside(xi, yi);
            if !inside {
                continue;
            }
            let on_edge = !jersey_inside(xi - 1, yi)
                || !jersey_inside(xi + 1, yi)
                || !jersey_inside(xi, yi - 1)
                || !jersey_inside(xi, yi + 1);
            let on_collar = (yi <= 11) && (21..=33).contains(&xi);
            let on_cuff = (22..=25).contains(&yi) && !(15..=39).contains(&xi);
            let on_pattern = (kit_num == 1 && (15..=39).contains(&xi) && ((xi - 15) / 5) % 2 == 1)
                || (kit_num == 2 && (24..=30).contains(&yi));
            let color = if on_edge {
                outline
            } else if on_collar || on_cuff || on_pattern {
                c2
            } else {
                c1
            };
            put_px(&mut rgba, w, x, y, color);
        }
    }
    encode_png_rgba(w as u32, h as u32, &rgba)
}

fn shield_mask(x: i32, y: i32) -> (bool, bool) {
    if !(4..=55).contains(&y) {
        return (false, false);
    }
    let dx = (x - 29).abs();
    let half_w = if y < 30 {
        22
    } else {
        // Afunila suavemente de y=30 (w=22) ate y=55 (w=0)
        let t = y - 30;
        let rem = 25 - t;
        (22 * rem * rem + 312) / 625
    };
    let inside = dx <= half_w;
    let on_border = inside && (y <= 6 || dx >= (half_w - 2).max(0));
    (inside, on_border)
}

fn jersey_inside(x: i32, y: i32) -> bool {
    if !(5..=50).contains(&y) || !(4..=50).contains(&x) {
        return false;
    }
    // Recorte da gola em V/U no topo central
    if y <= 10 {
        let dx = (x - 27).abs();
        let notch = 7 - (y - 5).max(0);
        if dx < notch {
            return false;
        }
    }
    // Tronco central
    if (15..=39).contains(&x) && (6..=49).contains(&y) {
        return true;
    }
    // Mangas inclinadas (y=7..25)
    if (7..=25).contains(&y) {
        let dx = (x - 27).abs();
        let outer = 13 + ((y - 7) * 10) / 18;
        let inner = if y > 18 { 12 + (y - 18) } else { 12 };
        if dx >= inner && dx <= outer {
            return true;
        }
    }
    false
}

fn put_px(rgba: &mut [u8], width: usize, x: usize, y: usize, rgb: [u8; 3]) {
    let idx = (y * width + x) * 4;
    if let Some(slot) = rgba.get_mut(idx..idx + 4) {
        slot[0] = rgb[0];
        slot[1] = rgb[1];
        slot[2] = rgb[2];
        slot[3] = 255;
    }
}

fn parse_hex_rgb(hex: &str, fallback: [u8; 3]) -> [u8; 3] {
    let Some(s) = hex.strip_prefix('#') else {
        return fallback;
    };
    if s.len() != 6 {
        return fallback;
    }
    let r = u8::from_str_radix(&s[0..2], 16).ok();
    let g = u8::from_str_radix(&s[2..4], 16).ok();
    let b = u8::from_str_radix(&s[4..6], 16).ok();
    match (r, g, b) {
        (Some(r), Some(g), Some(b)) => [r, g, b],
        _ => fallback,
    }
}

fn darken(rgb: [u8; 3], amount: u8) -> [u8; 3] {
    [
        rgb[0].saturating_sub(amount),
        rgb[1].saturating_sub(amount),
        rgb[2].saturating_sub(amount),
    ]
}

/// Codificador PNG RGBA minimo (blocos zlib sem compressao, 100% deterministico).
fn encode_png_rgba(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let mut raw = Vec::with_capacity((width as usize * 4 + 1) * height as usize);
    let stride = width as usize * 4;
    for row in 0..height as usize {
        raw.push(0); // filtro None
        let start = row * stride;
        if let Some(slice) = rgba.get(start..start + stride) {
            raw.extend_from_slice(slice);
        }
    }

    let zlib = zlib_store(&raw);
    let mut out = Vec::with_capacity(zlib.len() + 64);
    out.extend_from_slice(b"\x89PNG\r\n\x1a\n");

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.push(8); // bit depth
    ihdr.push(6); // color type RGBA
    ihdr.push(0); // compression
    ihdr.push(0); // filter
    ihdr.push(0); // interlace
    write_chunk(&mut out, b"IHDR", &ihdr);
    write_chunk(&mut out, b"IDAT", &zlib);
    write_chunk(&mut out, b"IEND", &[]);
    out
}

fn zlib_store(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() + 32);
    out.push(0x78); // CMF: deflate, 32K window
    out.push(0x01); // FLG: no dict, check bits

    let mut offset = 0usize;
    while offset < data.len() {
        let remain = data.len() - offset;
        let len = remain.min(65_535);
        let is_final = u8::from(offset + len == data.len());
        out.push(is_final); // BFINAL + BTYPE=00 (stored)
        let len_u16 = len as u16;
        out.extend_from_slice(&len_u16.to_le_bytes());
        out.extend_from_slice(&(!len_u16).to_le_bytes());
        out.extend_from_slice(&data[offset..offset + len]);
        offset += len;
    }

    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}

fn adler32(data: &[u8]) -> u32 {
    const MOD: u32 = 65_521;
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &byte in data {
        a = (a + u32::from(byte)) % MOD;
        b = (b + a) % MOD;
    }
    (b << 16) | a
}

fn write_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let mut crc = crc32_update(0xFFFF_FFFF, kind);
    crc = crc32_update(crc, data);
    out.extend_from_slice(&(!crc).to_be_bytes());
}

fn crc32_update(mut crc: u32, data: &[u8]) -> u32 {
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    crc
}
