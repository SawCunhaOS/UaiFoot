#Requires -Version 5.1
<#
.SYNOPSIS
    Configura uma maquina Windows 10/11 nova para desenvolver o UaiFoot
    (Rust/WASM, ferramentas do CI e o host Bevy em game/).

.PARAMETER SkipWinget
    Pula a instalacao de pre-requisitos via winget (Rustup).
#>
[CmdletBinding()]
param(
    [switch]$SkipWinget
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

$ExpectedWasmBindgen = Get-PinnedVersion (Join-Path $RepoRoot 'game/Cargo.toml') 'wasm-bindgen\s*=\s*"=([^"]+)"' '0.2.130'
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
        Write-Host "Nota: o Rust no Windows requer Microsoft C++ Build Tools (Desktop development with C++)." -ForegroundColor Yellow
    } else {
        Write-Warning "winget nao encontrado. Instale manualmente Rustup e VS C++ Build Tools."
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

Write-Step "Concluido! Rode os portoes basicos para validar:"
Write-Host "  cargo fmt --all -- --check"
Write-Host "  cargo clippy --workspace --all-targets -- -D warnings"
Write-Host "  cargo test --workspace"
Write-Host "  cargo deny check"
