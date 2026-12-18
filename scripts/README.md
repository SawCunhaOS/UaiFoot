# Scripts de configuração de ambiente — UaiFoot

Scripts para preparar máquinas novas (Linux e Windows) com todas as ferramentas usadas pelo workspace Rust, pelo WebAssembly e pelo host Bevy (`game/`).

As versões pinadas (`rust-toolchain.toml`, `wasm-bindgen` em `game/Cargo.toml` e `cargo-deny` em `.github/workflows/ci.yml`) são lidas automaticamente do repositório pelos próprios scripts.

## Arquivos

| Script | Plataforma | O que faz |
| :--- | :--- | :--- |
| `check-env.sh` | Linux | Diagnóstico **somente leitura** de Rust, WASM, `cargo-deny` e bibliotecas de sistema do Bevy. |
| `setup-linux.sh` | Ubuntu / Debian | Instala pacotes `apt` do Bevy, toolchain Rust, `cargo-deny`, `wasm-bindgen-cli` (versão exata) e valida no final. |
| `setup-windows.ps1` | Windows 10 / 11 | Configura Rustup/toolchain, `cargo-deny` e `wasm-bindgen-cli`. |
| `build-web.sh` | Linux | Gera o build web do jogo Bevy (`game/`, wasm32 + WebGL2, pack de exemplo embutido) em `game/target/web/`, pronto para servir. |
| `pack-release.sh` | Linux / Git Bash | Baixa o pack de dados reais da release (`UAIFOOT_PACK_URL`), confere o SHA-256 e a atribuição `licencas.txt`; recusa pack do Brasfoot. |
| `gates.sh` | Linux | Roda os portões do CI (workspace e `game/`) com saída resumida e limpa `target/` e `game/target/` quando passam de `UAIFOOT_TARGET_MAX_GB` (padrão 25). |

## Uso rápido

### Linux (Ubuntu / Debian)

```bash
# 1. Conferir o que já está instalado (sem alterar nada)
./scripts/check-env.sh

# 2. Instalar tudo para desenvolver (motor + WASM + Bevy)
./scripts/setup-linux.sh

# Opções úteis:
./scripts/setup-linux.sh --skip-apt        # pula pacotes de sistema (sem sudo)
```

### Windows (PowerShell)

```powershell
# Instalação padrão
.\scripts\setup-windows.ps1

# Pulando winget (caso já tenha o Rustup instalado)
.\scripts\setup-windows.ps1 -SkipWinget
```

> **Pré-requisito no Windows:** Microsoft C++ Build Tools (*Desktop development with C++*).

## Jogo no desktop

```bash
cargo run --manifest-path game/Cargo.toml
```

## Jogo Bevy no navegador (`game/`, AD-29)

```bash
# Gera game/target/web/ (index.html, uaifoot.js, uaifoot_bg.wasm, assets/)
./scripts/build-web.sh

# Gera e serve em http://localhost:8000
./scripts/build-web.sh --serve

# Ou sirva a pasta com qualquer servidor estático
cd game/target/web && python3 -m http.server 8000
```

- Requer o alvo `wasm32-unknown-unknown` (já em `rust-toolchain.toml`) e o `wasm-bindgen-cli` na versão exata de `game/Cargo.toml` (`cargo install wasm-bindgen-cli --version =0.2.130 --locked`). Com `wasm-opt` (binaryen) no `PATH`, o wasm sai menor.
- Entra no build o pack fictício de `data/sample` ou, com `UAIFOOT_PACK=<arquivo>`, o pack de dados reais do `data-builder build` (Wikidata e football.json). Nunca embuta um pack derivado de dados de terceiros (Brasfoot); na release, o `pack-release.sh` recusa.
- `--release X.Y.Z` gera em `<out>/vX.Y.Z/` e faz `<out>/index.html` redirecionar para ela, mantendo as outras versões que já estiverem em `<out>` (AD-13).
- Os saves ficam no IndexedDB do navegador. Em Saves, "Exportar" baixa o `.uaifoot` e "Importar" abre o seletor de arquivos.
- O roteiro de playtest também roda no navegador, pelo endereço: `http://localhost:8000/#script=w:3+k:Enter+w:1`.
- PWA: `manifest.webmanifest` e `sw.js` (em `game/web/`) deixam instalar no celular e abrir sem rede; cada build troca a versão do cache.
- Tamanho (15/12/2026, sem `wasm-opt`): `uaifoot_bg.wasm` com 46 MB, 10 MB com gzip (o que o GitHub Pages entrega). O pack de exemplo embutido responde por ~4 MB do wasm.
- No CI (`.github/workflows/web.yml`), PR e push na `main` só compilam. A release (`release.yml`) publica no GitHub Pages em `/vX.Y.Z/`, remontando as versões anteriores a partir do `uaifoot-X.Y.Z-web.tar.gz` de cada GitHub Release.
