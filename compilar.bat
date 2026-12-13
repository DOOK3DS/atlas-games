@echo off
cd /d "%~dp0"

echo.
echo ============================================
echo   Arena Console - Compilador Automatico
echo ============================================
echo.
echo Diretorio: %CD%
echo.

where cargo >nul 2>&1
if errorlevel 1 goto instalar_rust
echo [1/3] Rust ja esta instalado.
echo.
goto compilar

:instalar_rust
echo [1/3] Rust nao encontrado. Instalando (toolchain GNU)...
echo.

powershell -NoProfile -ExecutionPolicy Bypass -Command "Invoke-WebRequest -Uri 'https://win.rustup.rs/x86_64' -OutFile '%TEMP%\rustup-init.exe' -UseBasicParsing"

if not exist "%TEMP%\rustup-init.exe" (
    echo ERRO: Falha ao baixar rustup-init.exe
    echo.
    pause
    exit /b 1
)

echo Instalando Rust com toolchain GNU...
"%TEMP%\rustup-init.exe" -y --default-toolchain stable-gnu --profile default

set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"

echo.
echo Rust instalado com sucesso!
echo.

:compilar
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"

where cargo >nul 2>&1
if errorlevel 1 (
    echo ERRO: cargo nao encontrado. Reinicie o terminal.
    echo.
    pause
    exit /b 1
)

echo [2/3] Compilando o servidor e a linha de comando (modo release)...
echo.
cargo build --release -p arena-cli

if errorlevel 1 (
    echo.
    echo ERRO: Falha na compilacao.
    echo Verifique os erros acima.
    echo.
    pause
    exit /b 1
)

echo.
echo [3/3] Compilacao concluida com sucesso!
echo.
echo Executavel em: target\release\arena.exe
echo.

if exist "target\release\arena.exe" (
    copy /Y "target\release\arena.exe" "arena.exe" >nul 2>&1
    echo Copiado para: arena.exe
)

echo.
echo A janela (Tauri) se compila a parte, com o Node.js instalado:
echo   cd ui ^&^& npm install ^&^& npm run tauri build
echo.
pause