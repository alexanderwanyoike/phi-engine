# Tests install.ps1 with a fixture release on a local HTTP server.
# Usage: pwsh scripts/install/tests/test-install.ps1
$ErrorActionPreference = 'Stop'

$tests = $PSScriptRoot
$installFolder = Split-Path -Parent $tests
$work = Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid())
New-Item -ItemType Directory -Path $work | Out-Null
$script:failures = 0

function Test-Check([string]$Description, [bool]$Passed) {
    if ($Passed) { Write-Output "ok: $Description" } else { Write-Output "FAIL: $Description"; $script:failures++ }
}

function Get-Sha256([string]$Path) { (Get-FileHash -Algorithm SHA256 -LiteralPath $Path).Hash.ToLowerInvariant() }

$target = ((rustc -vV) | Where-Object { $_ -like 'host: *' }) -replace '^host: ', ''
$archive = "phi_cli-$target.zip"
$release = Join-Path $work 'release'
$build = Join-Path $work "build/phi_cli-$target"
$distrib = Join-Path $work 'distrib'
$staged = Join-Path $work 'staged'
New-Item -ItemType Directory -Path $release, $build, $distrib, $staged | Out-Null

rustc -O -o (Join-Path $build 'phi.exe') (Join-Path $tests 'fake_phi.rs')
if ($LASTEXITCODE -ne 0) { throw 'rustc could not build the stand-in phi.' }
Compress-Archive -Path $build -DestinationPath (Join-Path $release $archive)
function Write-ChecksumFile { Set-Content -LiteralPath (Join-Path $release 'sha256.sum') -Value "$(Get-Sha256 (Join-Path $release $archive))  $archive" }
Write-ChecksumFile
Set-Content -LiteralPath (Join-Path $distrib 'x86_64-unknown-linux-gnu-dist-manifest.json') -Value '{"systems":{"build":{"build_environment":{"linux":{"glibc_version":{"major":2,"series":17}}}}}}'

Push-Location $staged
try {
    bash (Join-Path $installFolder 'stage.sh').Replace('\', '/') $distrib.Replace('\', '/')
    if ($LASTEXITCODE -ne 0) { throw 'stage.sh failed.' }
} finally { Pop-Location }

$listener = [Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback, 0)
$listener.Start()
$port = $listener.LocalEndpoint.Port
$listener.Stop()
$server = Start-Process -FilePath python -ArgumentList '-m', 'http.server', $port, '--bind', '127.0.0.1' -WorkingDirectory $release -PassThru -WindowStyle Hidden
try {
    foreach ($attempt in 1..50) {
        try { Invoke-WebRequest -UseBasicParsing "http://127.0.0.1:$port/sha256.sum" | Out-Null; break } catch { Start-Sleep -Milliseconds 100 }
    }

    $installDir = Join-Path $work 'Phi\bin'
    $output = Join-Path $work 'out.txt'
    function Invoke-Install([string]$DownloadUrl = "http://127.0.0.1:$port") {
        # Windows PowerShell 5.1 makes the error output of a program into an error that stops this script.
        $ErrorActionPreference = 'Continue'
        $env:PHI_DOWNLOAD_URL = $DownloadUrl
        $env:PHI_INSTALL_DIR = $installDir
        $shell = (Get-Process -Id $PID).Path
        & $shell -NoProfile -File (Join-Path $staged 'install.ps1') *> $output
        $LASTEXITCODE
    }
    $phi = Join-Path $installDir 'phi.exe'

    $version = (Get-Content -LiteralPath (Join-Path $installFolder '../../Cargo.toml') | Select-String -Pattern '^version = "(.*)"$' | Select-Object -First 1).Matches[0].Groups[1].Value
    Test-Check 'the staged installer has the release version' (Select-String -Quiet -LiteralPath (Join-Path $staged 'install.ps1') -SimpleMatch "`$phiVersion = '$version'")

    $status = Invoke-Install 'http://localhost:@example.com'
    Test-Check 'an HTTP address that is not the local server stops the install' ($status -eq 1 -and (Select-String -Quiet -LiteralPath $output -SimpleMatch 'The download address must use HTTPS'))

    $status = Invoke-Install
    Test-Check 'the installer puts phi in PHI_INSTALL_DIR and runs it' ($status -eq 0 -and (Test-Path $phi) -and (Select-String -Quiet -LiteralPath $output -SimpleMatch 'phi 0.0.0-test'))
    Test-Check 'the installer shows the PATH help when the folder is not on PATH' (Select-String -Quiet -LiteralPath $output -SimpleMatch "SetEnvironmentVariable('Path', '$installDir;'")

    $before = Get-Sha256 $phi
    Add-Content -LiteralPath (Join-Path $release $archive) -Value 'x' -NoNewline
    $status = Invoke-Install
    Test-Check 'a changed archive fails the checksum and leaves the old phi' ($status -eq 1 -and (Select-String -Quiet -LiteralPath $output -SimpleMatch "SHA-256 of $archive") -and (Get-Sha256 $phi) -eq $before)

    Set-Content -LiteralPath (Join-Path $release 'sha256.sum') -Value ''
    $status = Invoke-Install
    Test-Check 'a missing sha256.sum line stops the install' ($status -eq 1 -and (Select-String -Quiet -LiteralPath $output -SimpleMatch "sha256.sum has no line for $archive"))
} finally {
    Stop-Process -Id $server.Id -ErrorAction SilentlyContinue
    Remove-Item -Recurse -Force -LiteralPath $work -ErrorAction SilentlyContinue
}

if ($script:failures -ne 0) {
    Write-Output "$($script:failures) checks failed."
    exit 1
}
Write-Output 'All installer checks passed.'
# The step of the CI shell ends with the exit code of the last program, which was a failed install.
exit 0
