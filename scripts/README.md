# Scripts de configuração de ambiente — UaiFoot

Scripts para preparar máquinas novas (Linux e Windows) com todas as ferramentas usadas pelo workspace Rust, WebAssembly, UI React/pnpm, Tauri 2 e testes E2E do Épico 6 em diante.

As versões pinadas (`rust-toolchain.toml`, `wasm-bindgen` em `Cargo.toml` e `cargo-deny` em `.github/workflows/ci.yml`) são lidas automaticamente do repositório pelos próprios scripts.

## Arquivos

| Script | Plataforma | O que faz |
| :--- | :--- | :--- |
| `check-env.sh` | Linux | Diagnóstico **somente leitura** de Rust, WASM, `cargo-deny`, Node, `pnpm`, bibliotecas do Tauri 2 e E2E. |
| `setup-linux.sh` | Ubuntu / Debian | Instala pacotes `apt` do Tauri 2, toolchain Rust, `cargo-deny`, `wasm-bindgen-cli` (versão exata), `pnpm` e valida no final. |
| `setup-windows.ps1` | Windows 10 / 11 | Configura Rustup/toolchain, `cargo-deny`, `wasm-bindgen-cli`, Node/pnpm e (opcionalmente) `tauri-driver` / `tauri-cli`. |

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
