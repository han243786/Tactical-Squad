@echo off
cd /d "%~dp0"

:: 首次编译
if not exist "target\release\mygame1.exe" (
    echo 正在编译...
    cargo build --release -q
    echo.
)

:: 调整终端尺寸并启动
mode con cols=90 lines=55
target\release\mygame1.exe
pause
