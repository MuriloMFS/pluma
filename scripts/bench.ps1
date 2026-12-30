<#
.SYNOPSIS
  Benchmark de memória: abre os mesmos sites em cada browser (perfil temporário e isolado)
  e mede a memória privada (private footprint) de toda a árvore de processos.

.EXAMPLE
  .\scripts\bench.ps1                       # Pluma, Chrome e Edge, 45 s de espera
  .\scripts\bench.ps1 -Browsers pluma -Wait 60

.NOTES
  - Sites ao vivo variam (anúncios, testes A/B). Para o CI do plano, trocar por páginas
    gravadas (Web Page Replay). Rode 3x e use a mediana.
  - Feche os outros browsers antes: a medição é da árvore de processos de cada um, mas a
    pressão de memória do sistema muda o comportamento do Pluma (de propósito).
  - Requer: cargo build --release -p pluma; cargo build --release -p memory-probe --examples; Node 22+.
#>
param(
    [string[]]$Browsers = @('pluma', 'chrome', 'edge'),
    [int]$Wait = 45,
    [string]$TargetDir = ''
)

$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
if (-not $TargetDir) {
    $TargetDir = (cargo metadata --format-version 1 --no-deps --manifest-path "$root\Cargo.toml" | ConvertFrom-Json).target_directory
}
$pluma = Join-Path $TargetDir 'release\pluma.exe'
$measure = Join-Path $TargetDir 'release\examples\measure.exe'
foreach ($f in $pluma, $measure) { if (-not (Test-Path $f)) { throw "Não encontrado: $f (compile em release antes)" } }

$sites = @(
    'https://pt.wikipedia.org/wiki/Brasil',
    'https://www.uol.com.br/',
    'https://g1.globo.com/',
    'https://www.youtube.com/',
    'https://github.com/rust-lang/rust',
    'https://www.mercadolivre.com.br/',
    'https://stackoverflow.com/questions/tagged/rust',
    'https://www.bbc.com/news',
    'https://www.reddit.com/r/brasil/',
    'https://www.terra.com.br/'
)

function Measure-Tree([int]$ProcessId) {
    $out = & $measure $ProcessId | Select-Object -Last 1
    # formato: "<pid> <processos> <privada> MiB <ws> MiB"
    $parts = ($out -split '\s+') | Where-Object { $_ }
    [pscustomobject]@{ Processes = [int]$parts[1]; PrivateMiB = [double]$parts[2] }
}

function Stop-Tree([System.Diagnostics.Process]$p) {
    if (-not $p.HasExited) { $p.CloseMainWindow() | Out-Null; $p.WaitForExit(8000) | Out-Null }
    if (-not $p.HasExited) { & taskkill /PID $p.Id /T /F | Out-Null }
}

$results = @()
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$tmp = Join-Path $env:TEMP "pluma-bench\$stamp"

foreach ($b in $Browsers) {
    $profileDir = Join-Path $tmp $b
    New-Item -ItemType Directory -Force $profileDir | Out-Null
    switch ($b) {
        'pluma' {
            $env:PLUMA_DATA_DIR = $profileDir
            $env:PLUMA_BROWSER_ARGS = '--remote-debugging-port=9333'
            $p = Start-Process $pluma -ArgumentList $sites -PassThru
        }
        'chrome' {
            $exe = "$env:ProgramFiles\Google\Chrome\Application\chrome.exe"
            $p = Start-Process $exe -ArgumentList (@("--user-data-dir=$profileDir", '--no-first-run', '--no-default-browser-check', '--disable-sync') + $sites) -PassThru
        }
        'edge' {
            $exe = "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe"
            $p = Start-Process $exe -ArgumentList (@("--user-data-dir=$profileDir", '--no-first-run', '--no-default-browser-check') + $sites) -PassThru
        }
    }
    Write-Host "[$b] PID $($p.Id) — aguardando $Wait s…"
    Start-Sleep -Seconds $Wait
    $m = Measure-Tree $p.Id
    $results += [pscustomobject]@{ Browser = $b; Cenario = "10 abas carregadas"; Processos = $m.Processes; PrivadaMiB = $m.PrivateMiB }

    if ($b -eq 'pluma') {
        # Estado estável da política: abas inativas dormindo (equivale ao que acontece sozinho após o tempo do perfil).
        $env:PLUMA_CDP_PORT = '9333'
        node (Join-Path $PSScriptRoot 'cdp.mjs') 'Pluma' "post('sleep_inactive'); 1" | Out-Null
        # Service workers dos sites seguem vivos ~30 s depois que a aba dorme.
        Start-Sleep -Seconds 40
        $m = Measure-Tree $p.Id
        $results += [pscustomobject]@{ Browser = $b; Cenario = "inativas dormindo"; Processos = $m.Processes; PrivadaMiB = $m.PrivateMiB }
    }
    Stop-Tree $p
    Start-Sleep -Seconds 3
}
Remove-Item Env:PLUMA_DATA_DIR, Env:PLUMA_BROWSER_ARGS, Env:PLUMA_CDP_PORT -ErrorAction SilentlyContinue

$results | Format-Table -AutoSize
$csv = Join-Path $root "bench-$stamp.csv"
$results | Export-Csv -NoTypeInformation -Encoding utf8 $csv
Write-Host "Resultados: $csv"
Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
