#Requires -Version 5.1
<#
.SYNOPSIS
    Configura uma maquina Windows 10/11 nova para desenvolver o UaiFoot
    (Rust/WASM, ferramentas do CI, Node/pnpm, Tauri 2 e opcionalmente E2E).

.PARAMETER SkipWinget
    Pula a instalacao de pre-requisitos via winget (Rustup, Node LTS, VS Build Tools, WebView2).

.PARAMETER WithE2E
    Instala tambem tauri-driver e browsers do Playwright (quando app/ui existir).

.PARAMETER WithTauriCli
    Instala globalmente o cargo-tauri (tauri-cli v2).
#>
[CmdletBinding()]
param(
    [switch]$SkipWinget,
    [switch]$WithE2E,
    [switch]$WithTauriCli
)

$ErrorActionPreference = 'Stop'

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$RepoRoot  = Resolve-Path (Join-Path $ScriptDir '..')

function Get-PinnedVersion {
    param([string]$File, [string]$Pattern, [string]$Fallback)
    if (Test-Path $File) {
        $match = Select-String -Path $File -Pattern $Pattern | Select-Object -First 1
        if ($match -and $match.Matches.Count -gt 0) {
            return $match.Matches[0].Groups[1].Value
        }
    }
    return $Fallback
}

$ExpectedWasmBindgen = Get-PinnedVersion (Join-Path $RepoRoot 'Cargo.toml') 'wasm-bindgen\s*=\s*"=([^"]+)"' '0.2.130'
$ExpectedCargoDeny   = Get-PinnedVersion (Join-Path $RepoRoot '.github/workflows/ci.yml') 'cargo-deny@([0-9.]+)' '0.22.2'

function Write-Step([string]$Msg) {
    Write-Host "`n==> $Msg" -ForegroundColor Cyan
}

# 1. Pre-requisitos via winget
if (-not $SkipWinget) {
    if (Get-Command winget -ErrorAction SilentlyContinue) {
        Write-Step "Verificando pre-requisitos via winget"
        if (-not (Get-Command rustup -ErrorAction SilentlyContinue)) {
            winget install --id Rustlang.Rustup -e --accept-source-agreements --accept-package-agreements
        }
        if (-not (Get-Command node -ErrorAction SilentlyContinue)) {
            winget install --id OpenJS.NodeJS.LTS -e --accept-source-agreements --accept-package-agreements
        }
        Write-Host "Nota: Tauri 2 no Windows requer Microsoft C++ Build Tools (Desktop development with C++) e Edge WebView2 Runtime." -ForegroundColor Yellow
    } else {
        Write-Warning "winget nao encontrado. Instale manualmente Rustup, Node 22 LTS, VS C++ Build Tools e WebView2."
    }
}

# Garante cargo no PATH na sessao atual
$CargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
if ((Test-Path $CargoBin) -and ($env:PATH -notlike "*$CargoBin*")) {
    $env:PATH = "$CargoBin;$env:PATH"
}

# 2. Rust toolchain (usa rust-toolchain.toml)
Write-Step "Instalando toolchain Rust definida em rust-toolchain.toml"
Push-Location $RepoRoot
try {
    rustup toolchain install
} finally {
    Pop-Location
}

# 3. Ferramentas Cargo pinadas ao CI
Write-Step "Instalando cargo-deny ($ExpectedCargoDeny) e wasm-bindgen-cli ($ExpectedWasmBindgen)"
cargo install cargo-deny --version "=$ExpectedCargoDeny" --locked
cargo install wasm-bindgen-cli --version "=$ExpectedWasmBindgen" --locked

if ($WithTauriCli) {
    Write-Step "Instalando tauri-cli v2"
    cargo install tauri-cli --version "^2" --locked
}

if ($WithE2E) {
    Write-Step "Instalando tauri-driver"
    cargo install tauri-driver --locked
}

# 4. pnpm
Write-Step "Verificando pnpm"
if (-not (Get-Command pnpm -ErrorAction SilentlyContinue)) {
    npm install -g pnpm
} else {
    Write-Host "pnpm $(pnpm --version) ja instalado."
}

# 5. Dependencias da UI (quando app/ui existir)
$UiPkg = Join-Path $RepoRoot 'app\ui\package.json'
if (Test-Path $UiPkg) {
    Write-Step "Instalando dependencias de app/ui com pnpm"
    pnpm --dir (Join-Path $RepoRoot 'app\ui') install
    if ($WithE2E) {
        Write-Step "Instalando browsers do Playwright"
        pnpm --dir (Join-Path $RepoRoot 'app\ui') exec playwright install
    }
}

Write-Step "Concluido! Rode os portoes basicos para validar:"
Write-Host "  cargo fmt --all -- --check"
Write-Host "  cargo clippy --workspace --all-targets -- -D warnings"
Write-Host "  cargo test --workspace"
Write-Host "  cargo deny check"
