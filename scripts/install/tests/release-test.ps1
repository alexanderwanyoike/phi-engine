# Installs the release files of a workflow run on a Windows computer with no Rust, and uses phi as
# a new developer does. Item 9 of the "Install Phi with one command" HLDD gives the steps.
#
# Usage: pwsh release-test.ps1 <release folder> <packed phi-engine package> <web-engine folder>
param(
    [Parameter(Mandatory)][string]$Release,
    [Parameter(Mandatory)][string]$Package,
    [Parameter(Mandatory)][string]$Engine
)
$ErrorActionPreference = 'Stop'

$Release = (Resolve-Path -LiteralPath $Release).Path
$Package = (Resolve-Path -LiteralPath $Package).Path
$Engine = (Resolve-Path -LiteralPath $Engine).Path
$work = Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid())
New-Item -ItemType Directory -Path $work | Out-Null

function Write-Step([string]$Text) { Write-Output "== $Text" }
function Get-Sha256([string]$Path) { (Get-FileHash -Algorithm SHA256 -LiteralPath $Path).Hash.ToLowerInvariant() }
# Runs a program and stops the test when it fails, because PowerShell does not stop for an exit code.
function Invoke-Checked([string]$Program, [string[]]$Arguments) {
    & $Program @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Program $($Arguments -join ' ') gave exit code $LASTEXITCODE." }
}

Write-Step 'The computer has no Rust and no Bun'
# The runner image puts Rust and Bun in the home folder, so the test removes them from PATH.
$env:Path = ($env:Path -split ';' | Where-Object { $_ -notmatch '\\\.(cargo|rustup|bun)(\\|$)' }) -join ';'
foreach ($tool in 'cargo', 'rustc', 'wasm-bindgen', 'wasm-opt', 'bun') {
    $found = Get-Command $tool -ErrorAction SilentlyContinue
    if ($found) { throw "$tool is on PATH at $($found.Source)." }
}

Write-Step 'Install phi with install.ps1 from a local server'
# The test changes the served archives later, so it serves a copy.
$served = Join-Path $work 'served'
Copy-Item -Recurse -LiteralPath $Release -Destination $served
$listener = [Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback, 0)
$listener.Start()
$port = $listener.LocalEndpoint.Port
$listener.Stop()
$server = Start-Process -FilePath python -ArgumentList '-m', 'http.server', $port, '--bind', '127.0.0.1' -WorkingDirectory $served -PassThru -WindowStyle Hidden
try {
    foreach ($attempt in 1..50) {
        try { Invoke-WebRequest -UseBasicParsing "http://127.0.0.1:$port/sha256.sum" | Out-Null; break } catch { Start-Sleep -Milliseconds 100 }
    }
    $installDir = Join-Path $work 'Phi\bin'
    $phi = Join-Path $installDir 'phi.exe'
    function Invoke-Installer([string]$Output) {
        # With Stop, the error output of the child shell would stop this script, so only its exit code tells if the install failed.
        $ErrorActionPreference = 'Continue'
        $env:PHI_DOWNLOAD_URL = "http://127.0.0.1:$port"
        $env:PHI_INSTALL_DIR = $installDir
        $shell = (Get-Process -Id $PID).Path
        & $shell -NoProfile -Command "irm 'http://127.0.0.1:$port/install.ps1' | iex" *> $Output
        $LASTEXITCODE
    }
    $status = Invoke-Installer (Join-Path $work 'install.txt')
    Get-Content -LiteralPath (Join-Path $work 'install.txt')
    if ($status -ne 0) { throw "install.ps1 gave exit code $status." }

    Write-Step 'phi --version gives the release version'
    $version = (Select-String -LiteralPath (Join-Path $Release 'install.ps1') -Pattern '^\s*\$phiVersion = ''(.*)''$').Matches[0].Groups[1].Value
    $reported = & $phi --version
    if ($reported -ne "phi $version") { throw "phi --version gives '$reported', not 'phi $version'." }

    $templates = & $phi new --list | Where-Object { $_.Trim() } | ForEach-Object { ($_.Trim() -split '\s+')[0] }
    if (-not $templates) { throw 'phi new --list gave no templates.' }

    Write-Step 'A build without Bun gives the Bun message'
    # phi build --web checks Bun first, with the same message as phi run, and needs no GPU adapter.
    $noBun = Join-Path $work 'no-bun'
    Invoke-Checked $phi @('new', $noBun, '--template', @($templates)[0])
    $noBunText = Join-Path $work 'no-bun.txt'
    $ErrorActionPreference = 'Continue'
    & $phi build --web $noBun --out (Join-Path $work 'no-bun-web') *> $noBunText
    $buildStatus = $LASTEXITCODE
    $ErrorActionPreference = 'Stop'
    if ($buildStatus -eq 0) { throw 'phi build --web passed with no Bun.' }
    if (-not (Select-String -Quiet -LiteralPath $noBunText -SimpleMatch 'Phi needs Bun')) { throw "No Bun message: $(Get-Content -Raw $noBunText)" }

    Write-Step 'Install Bun with its official command'
    Invoke-Checked powershell @('-NoProfile', '-c', 'irm bun.sh/install.ps1|iex')
    $env:Path = "$HOME\.bun\bin;$env:Path"
    Invoke-Checked bun @('--version')

    foreach ($template in $templates) {
        $project = Join-Path $work "projects\$template"
        Write-Step "phi new with the $template template"
        Invoke-Checked $phi @('new', $project, '--template', $template)
        Push-Location $project
        try {
            # The SDK of this release is not on npm yet, so the project uses the packed SDK.
            $manifest = Get-Content -Raw package.json | ConvertFrom-Json
            $manifest.dependencies.PSObject.Properties.Remove('phi-engine')
            $manifest | ConvertTo-Json -Depth 20 | Set-Content -Encoding utf8NoBOM package.json
            Invoke-Checked yarn @('install', '--frozen-lockfile')
            Invoke-Checked yarn @('add', '--silent', '--offline', "phi-engine@file:$Package")
        } finally { Pop-Location }

        Write-Step "A headless phi run of the $template project"
        $runText = Join-Path $work 'run.txt'
        $shot = Join-Path $work "$template.png"
        $ErrorActionPreference = 'Continue'
        & $phi run $project --screenshot $shot --frames 60 *> $runText
        $runStatus = $LASTEXITCODE
        $ErrorActionPreference = 'Stop'
        if ($runStatus -eq 0) {
            if (-not (Test-Path $shot) -or (Get-Item $shot).Length -eq 0) { throw 'phi run wrote no screenshot.' }
        } elseif (Select-String -Quiet -LiteralPath $runText -SimpleMatch 'no compatible GPU adapter found') {
            Write-Output 'SKIP: the headless phi run, because this runner has no GPU adapter.'
        } else {
            Get-Content -LiteralPath $runText
            throw "phi run failed for the $template project."
        }

        Write-Step "phi build --web of the $template project has the engine files of this release"
        $web = Join-Path $work "web-$template"
        Invoke-Checked $phi @('build', '--web', $project, '--out', $web)
        foreach ($file in 'phi_web_bg.wasm', 'full\phi_web_bg.wasm', 'basic\phi_web_bg.wasm') {
            if ((Get-Sha256 (Join-Path $web $file)) -ne (Get-Sha256 (Join-Path $Engine $file))) {
                throw "$file of the web build is not the $file of the web-engine job."
            }
        }
    }

    Write-Step 'A changed archive fails the checksum and leaves the old phi'
    $before = Get-Sha256 $phi
    foreach ($archive in Get-ChildItem -LiteralPath $served -Filter 'phi_cli-*') {
        [IO.File]::AppendAllText($archive.FullName, 'x')
    }
    $changedText = Join-Path $work 'changed.txt'
    $status = Invoke-Installer $changedText
    if ($status -ne 1) { throw "The installer gave exit code $status for a changed archive: $(Get-Content -Raw $changedText)" }
    if (-not (Select-String -Quiet -LiteralPath $changedText -SimpleMatch 'The SHA-256 of phi_cli-')) { throw "No checksum message: $(Get-Content -Raw $changedText)" }
    if ((Get-Sha256 $phi) -ne $before) { throw 'The installer changed the old phi.' }

    Write-Output 'All release checks passed.'
} finally {
    Stop-Process -Id $server.Id -ErrorAction SilentlyContinue
    Remove-Item -Recurse -Force -LiteralPath $work -ErrorAction SilentlyContinue
}
# The last installer run fails on purpose, and GitHub Actions exits with its LASTEXITCODE.
exit 0
