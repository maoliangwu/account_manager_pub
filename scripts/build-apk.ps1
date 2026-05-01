# 生成调试 APK（需已安装 Android Studio，并完成首次打开时的 SDK 下载）
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$node = "C:\Program Files\nodejs"
if (Test-Path $node) {
  $env:Path = "$node;$env:Path"
}

$jbr = "C:\Program Files\Android\Android Studio\jbr"
if (Test-Path $jbr) {
  $env:JAVA_HOME = $jbr
}

$sdk = Join-Path $env:LOCALAPPDATA "Android\Sdk"
if (Test-Path $sdk) {
  $env:ANDROID_HOME = $sdk
}

if (-not $env:JAVA_HOME) {
  Write-Error "未找到 JAVA_HOME。请安装 Android Studio，或在系统环境变量中设置 JAVA_HOME 后重试。"
}

Set-Location (Join-Path $root "android")
& .\gradlew.bat assembleDebug
Write-Host ""
Write-Host "调试 APK 路径: android\app\build\outputs\apk\debug\app-debug.apk"
