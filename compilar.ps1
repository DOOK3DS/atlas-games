# ============================================
# Arena Console - Build Script (PowerShell)
# Instala Rust automaticamente se necessario
# e compila o projeto em modo release.
# ============================================

$ErrorActionPreference = "Stop"

$Raiz = $PSScriptRoot
Set-Location $Raiz

Write-Host ""
Write-Host "============================================" -ForegroundColor Cyan
Write-Host "  Arena Console - Compilador Automatico" -ForegroundColor Cyan
Write-Host "============================================" -ForegroundColor Cyan
Write-Host ""

# Verificar se Rust esta instalado
$cargo = Get-Command cargo -ErrorAction SilentlyContinue
if (-not $cargo) {
    Write-Host "[1/3] Rust nao encontrado. Instalando..." -ForegroundColor Yellow
    Write-Host ""

    $rustupUrl = "https://win.rustup.rs/x86_64"
    $rustupPath = "$env:TEMP\rustup-init.exe"

    Write-Host "Baixando rustup-init.exe..."
    Invoke-WebRequest -Uri $rustupUrl -OutFile $rustupPath -UseBasicParsing

    if (-not (Test-Path $rustupPath)) {
        Write-Host "ERRO: Falha ao baixar rustup-init.exe" -ForegroundColor Red
        Write-Host "Verifique sua conexao com a internet."
        Read-Host "Pressione Enter para sair"
        exit 1
    }

    Write-Host "Instalando Rust (isso pode levar alguns minutos)..."
    & $rustupPath -y --default-toolchain stable --profile default

    # Adicionar cargo ao PATH desta sessao
    $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"

    Write-Host ""
    Write-Host "Rust instalado com sucesso!" -ForegroundColor Green
    Write-Host ""
} else {
    Write-Host "[1/3] Rust ja esta instalado." -ForegroundColor Green
    Write-Host ""
}

# Verificar se cargo esta disponivel agora
$cargo = Get-Command cargo -ErrorAction SilentlyContinue
if (-not $cargo) {
    Write-Host "ERRO: cargo nao encontrado mesmo apos instalacao." -ForegroundColor Red
    Write-Host "Reinicie o terminal e tente novamente."
    Read-Host "Pressione Enter para sair"
    exit 1
}

# Compilar
Write-Host "[2/3] Compilando projeto (modo release)..." -ForegroundColor Yellow
Write-Host ""
cargo build --release -p arena-cli

if ($LASTEXITCODE -ne 0) {
    Write-Host ""
    Write-Host "ERRO: Falha na compilacao." -ForegroundColor Red
    Write-Host "Verifique os erros acima."
    Read-Host "Pressione Enter para sair"
    exit 1
}

Write-Host ""
Write-Host "[3/3] Compilacao concluida com sucesso!" -ForegroundColor Green
Write-Host ""
Write-Host "Executavel em: target\release\arena.exe"

# Copiar executavel para a raiz
$exePath = "target\release\arena.exe"
if (Test-Path $exePath) {
    Copy-Item $exePath "arena.exe" -Force
    Write-Host "Copiado para: arena.exe" -ForegroundColor Green
}

Write-Host ""
Read-Host "Pressione Enter para sair"

Write-Host ""
Write-Host "A janela (Tauri) se compila a parte, com o Node.js instalado:" -ForegroundColor Cyan
Write-Host "  cd ui; npm install; npm run tauri build"
