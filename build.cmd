@echo off
setlocal
pushd "%~dp0" || exit /b 1
if defined ACCORA_TOOLS if exist "%ACCORA_TOOLS%\cargo\bin\cargo.exe" (
    set "CARGO_HOME=%ACCORA_TOOLS%\cargo"
    set "RUSTUP_HOME=%ACCORA_TOOLS%\rustup"
    set "CARGO_TARGET_DIR=%ACCORA_TOOLS%\target"
    set "PATH=%ACCORA_TOOLS%\cargo\bin;%ACCORA_TOOLS%\git\cmd;%PATH%"
)
set "CARGO_INCREMENTAL=0"
if /i "%~1"=="test" (
    cargo test --offline --locked --jobs 2 -- --include-ignored
) else if /i "%~1"=="release" (
    cargo build --release --offline --locked --jobs 2
) else (
    cargo build --offline --locked --jobs 2
)
set "RESULT=%ERRORLEVEL%"
popd
exit /b %RESULT%
