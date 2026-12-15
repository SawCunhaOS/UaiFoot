# Scripts de configuração de ambiente — UaiFoot

Scripts para preparar máquinas novas (Linux e Windows) com todas as ferramentas usadas pelo workspace Rust, WebAssembly, UI React/pnpm, Tauri 2 e testes E2E do Épico 6 em diante.

As versões pinadas (`rust-toolchain.toml`, `wasm-bindgen` em `Cargo.toml` e `cargo-deny` em `.github/workflows/ci.yml`) são lidas automaticamente do repositório pelos próprios scripts.

## Arquivos

| Script | Plataforma | O que faz |
| :--- | :--- | :--- |
| `check-env.sh` | Linux | Diagnóstico **somente leitura** de Rust, WASM, `cargo-deny`, Node, `pnpm`, bibliotecas do Tauri 2 e E2E. |
| `setup-linux.sh` | Ubuntu / Debian | Instala pacotes `apt` do Tauri 2, toolchain Rust, `cargo-deny`, `wasm-bindgen-cli` (versão exata), `pnpm` e valida no final. |
| `setup-windows.ps1` | Windows 10 / 11 | Configura Rustup/toolchain, `cargo-deny`, `wasm-bindgen-cli`, Node/pnpm e (opcionalmente) `tauri-driver` / `tauri-cli`. |
| `build-app.sh` | Linux | Gera os builds da versão **web** (`app/ui/dist/`) e/ou **desktop** (`app/src-tauri/target/<perfil>/uaifoot-desktop`). |
| `run-app.sh` | Linux | Roda a aplicação **web** (`--dev` ou `--preview`) ou **desktop** (`--release`, `--debug` ou `--dev`) localmente para testar. |
| `build-web.sh` | Linux | Gera o build web do jogo Bevy (`game/`, wasm32 + WebGL2, pack de exemplo embutido) em `game/target/web/`, pronto para servir. |
| `gates.sh` | Linux | Roda os portões do CI (workspace e `game/`) com saída resumida e limpa `target/` e `game/target/` quando passam de `UAIFOOT_TARGET_MAX_GB` (padrão 25). |

## Uso rápido

### Linux (Ubuntu / Debian)

```bash
# 1. Conferir o que já está instalado (sem alterar nada)
./scripts/check-env.sh

# 2. Instalar tudo para desenvolver (core + WASM + UI + Tauri 2)
./scripts/setup-linux.sh

# Opções úteis:
./scripts/setup-linux.sh --with-e2e        # inclui webkit2gtk-driver, tauri-driver e Playwright (Story 6.18)
./scripts/setup-linux.sh --with-tauri-cli  # instala também cargo-tauri globalmente
./scripts/setup-linux.sh --skip-apt        # pula pacotes de sistema (sem sudo)
```

### Windows (PowerShell)

```powershell
# Instalação padrão
.\scripts\setup-windows.ps1

# Com suporte a E2E (tauri-driver + Playwright)
.\scripts\setup-windows.ps1 -WithE2E

# Pulando winget (caso já tenha Rustup e Node instalados)
.\scripts\setup-windows.ps1 -SkipWinget
```

> **Pré-requisitos no Windows para o Tauri 2:** Microsoft C++ Build Tools (*Desktop development with C++*) e Microsoft Edge WebView2 Runtime (já presente no Windows 11).

## Build e execução local (Web e Desktop)

```bash
# Gerar versão web e desktop (release)
./scripts/build-app.sh

# Gerar apenas web ou apenas desktop (ou copiar saídas para uma pasta)
./scripts/build-app.sh web
./scripts/build-app.sh desktop --debug
./scripts/build-app.sh --out-dir target/release-artifacts

# Rodar para testar no navegador (dev com HMR ou preview do build)
./scripts/run-app.sh web
./scripts/run-app.sh web --preview

# Rodar para testar no desktop (binário compilado ou modo dev com HMR)
./scripts/run-app.sh desktop
./scripts/run-app.sh desktop --dev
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

- Requer o alvo `wasm32-unknown-unknown` (já em `rust-toolchain.toml`) e o `wasm-bindgen-cli` na versão exata de `Cargo.toml` (`cargo install wasm-bindgen-cli --version =0.2.130 --locked`). Com `wasm-opt` (binaryen) no `PATH`, o wasm sai menor.
- Só o pack fictício de `data/sample` entra no build. Nunca embuta um pack derivado de dados de terceiros.
- Os saves ficam no IndexedDB do navegador. Em Saves, "Exportar" baixa o `.uaifoot` e "Importar" abre o seletor de arquivos.
- O roteiro de playtest também roda no navegador, pelo endereço: `http://localhost:8000/#script=w:3+k:Enter+w:1`.
- PWA: `manifest.webmanifest` e `sw.js` (em `game/web/`) deixam instalar no celular e abrir sem rede; cada build troca a versão do cache.
- Tamanho (15/12/2026, sem `wasm-opt`): `uaifoot_bg.wasm` com 46 MB, 10 MB com gzip (o que o GitHub Pages entrega). O pack de exemplo embutido responde por ~4 MB do wasm.
- No CI (`.github/workflows/web.yml`), o PR só compila; o push na `main` publica no GitHub Pages.
