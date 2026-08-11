@echo off
setlocal
for %%I in ("%~dp0..") do set "PROJECT_ROOT=%%~fI"
set "GRADLE_USER_HOME=%PROJECT_ROOT%\.gradle-home"
pushd "%PROJECT_ROOT%"
cargo tauri android build %*
set "EXIT_CODE=%ERRORLEVEL%"
popd
exit /b %EXIT_CODE%
