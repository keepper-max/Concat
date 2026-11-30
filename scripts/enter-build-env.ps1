# Dot-source this file before building: . ./scripts/enter-build-env.ps1
# Tool payloads are installed under H:\CodexStorage; no global PATH changes.
param(
    [string]$ToolRoot = 'H:\CodexStorage\tools',
    [string]$BuildRoot = 'H:\CodexStorage\shoumiren-build'
)
$ErrorActionPreference = 'Stop'
$sysroot = Join-Path $ToolRoot 'windows-sdk'
$vc = Get-ChildItem "$sysroot/VC/Tools/MSVC" -Directory | Sort-Object Name -Descending | Select-Object -First 1
$sdk = Get-ChildItem "$sysroot/Windows Kits/10/Include" -Directory | Sort-Object Name -Descending | Select-Object -First 1
$ffmpeg = Get-ChildItem "$ToolRoot/ffmpeg-shoumiren" -Directory | Select-Object -First 1
if (-not $vc -or -not $sdk -or -not $ffmpeg) { throw 'Portable SDK or FFmpeg is missing' }
$llvm = Join-Path $ToolRoot 'llvm-shoumiren/bin'
$cmake = Join-Path $ToolRoot 'cmake-python/cmake/data/bin'
$ninja = Join-Path $ToolRoot 'cmake-python/bin'
$env:CARGO_HOME = Join-Path $ToolRoot 'rust'
$env:RUSTUP_HOME = Join-Path $ToolRoot 'rustup'
$env:CARGO_TARGET_DIR = Join-Path $BuildRoot 'target'
$env:PATH = "$env:CARGO_HOME\bin;$llvm;$cmake;$ninja;$($ffmpeg.FullName)\bin;$ToolRoot\onnxruntime-shoumiren\lib;$env:PATH"
$env:FFMPEG_DIR = $ffmpeg.FullName
$env:LIBCLANG_PATH = $llvm
$env:ORT_LIB_LOCATION = Join-Path $ToolRoot 'onnxruntime-shoumiren/lib'
$env:ORT_PREFER_DYNAMIC_LINK = '1'
$env:CC = 'clang-cl'
$env:CXX = 'clang-cl'
$env:CXXFLAGS = '/EHsc'
$env:AR = 'llvm-lib'
$env:RC = 'llvm-rc'
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER = Join-Path $llvm 'lld-link.exe'
$env:CMAKE_GENERATOR = 'Ninja'
$env:GGML_NATIVE = 'OFF'
$env:GGML_AVX2 = 'OFF'
$env:GGML_FMA = 'OFF'
$env:GGML_F16C = 'OFF'
$env:GGML_BMI2 = 'OFF'
$includeDirs = @("$($vc.FullName)/include", "$($sdk.FullName)/ucrt", "$($sdk.FullName)/shared", "$($sdk.FullName)/um", "$($sdk.FullName)/winrt")
$env:INCLUDE = $includeDirs -join ';'
$env:LIB = @("$($vc.FullName)/lib/x64", "$sysroot/Windows Kits/10/Lib/$($sdk.Name)/um/x64", "$sysroot/Windows Kits/10/Lib/$($sdk.Name)/ucrt/x64") -join ';'
$env:BINDGEN_EXTRA_CLANG_ARGS = ($includeDirs | ForEach-Object { '-isystem "' + $_ + '"' }) -join ' '
$env:TEMP = Join-Path $BuildRoot 'tmp'
$env:TMP = $env:TEMP
New-Item -ItemType Directory -Force -Path $BuildRoot, $env:TEMP | Out-Null
# Cargo's unit-test executables live in debug/deps. App-local runtime DLLs
# must be there too: Windows searches System32 before PATH, and Windows 11
# can carry its own onnxruntime.dll placeholder. Never replace system files.
$testRuntime = Join-Path $env:CARGO_TARGET_DIR 'debug/deps'
New-Item -ItemType Directory -Force -Path $testRuntime | Out-Null
Get-ChildItem -LiteralPath $env:ORT_LIB_LOCATION -Filter '*.dll' -File | ForEach-Object {
    $destination = Join-Path $testRuntime $_.Name
    if (-not (Test-Path -LiteralPath $destination) -or
        (Get-FileHash -LiteralPath $_.FullName).Hash -ne (Get-FileHash -LiteralPath $destination).Hash) {
        Copy-Item -LiteralPath $_.FullName -Destination $destination -Force
    }
}
$rcWrapper = Join-Path $BuildRoot 'rc-utf8.cmd'
# llvm-rc needs /C 65001 even when the generated file has code_page(65001).
# winresource adds this flag on Unix only, so supply it through a local wrapper.
('@"' + (Join-Path $llvm 'llvm-rc.exe') + '" /C 65001 %*') | Set-Content -LiteralPath $rcWrapper -Encoding ascii
$env:RC_PATH = $rcWrapper
$toolchain = Join-Path $BuildRoot 'portable-msvc.cmake'
$compilerPath = $llvm.Replace('\', '/')
@"
set(CMAKE_C_COMPILER "$compilerPath/clang-cl.exe")
set(CMAKE_CXX_COMPILER "$compilerPath/clang-cl.exe")
set(CMAKE_LINKER "$compilerPath/lld-link.exe")
set(CMAKE_RC_COMPILER "$compilerPath/llvm-rc.exe")
set(CMAKE_MT "$compilerPath/llvm-mt.exe")
"@ | Set-Content -LiteralPath $toolchain -Encoding utf8
$env:CMAKE_TOOLCHAIN_FILE = $toolchain
Write-Host "Portable build environment: Rust 1.93.1, LLVM, CMake, Ninja, Windows SDK $($sdk.Name), FFmpeg and ONNX Runtime"
