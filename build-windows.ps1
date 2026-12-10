# Windows 本地一键打包（在这台 Windows 机器上跑）
# 用法：右键“使用 PowerShell 运行”，或在 PowerShell 里执行  .\build-windows.ps1
$ErrorActionPreference = "Stop"

Write-Host "== 1/3 检查 Rust ==" -ForegroundColor Cyan
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Host "未检测到 Rust，开始安装 rustup（一路回车即可）..." -ForegroundColor Yellow
    Invoke-WebRequest -Uri "https://win.rustup.rs/x86_64" -OutFile "$env:TEMP\rustup-init.exe"
    & "$env:TEMP\rustup-init.exe" -y --profile minimal
    $env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
}

Write-Host "== 2/3 安装 Tauri CLI ==" -ForegroundColor Cyan
if (-not (Get-Command npm -ErrorAction SilentlyContinue)) {
    throw "未检测到 Node.js，请先安装 Node 20+：https://nodejs.org/"
}
npm install

Write-Host "== 3/3 开始构建 ==" -ForegroundColor Cyan
npm run tauri build

$bundle = "src-tauri\target\release\bundle\nsis"
if (Test-Path $bundle) {
    Write-Host "构建完成，安装包在：$bundle" -ForegroundColor Green
    Get-ChildItem $bundle -Filter *.exe | ForEach-Object { Write-Host "  -> $($_.FullName)" }
} else {
    throw "没有找到产物目录 $bundle，请把上面的报错贴给我。"
}
