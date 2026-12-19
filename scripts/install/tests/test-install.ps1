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

# The installer changes the user Path, so the test keeps its raw value and puts it back at the end.
function Get-UserPath { (Get-Item -LiteralPath 'HKCU:\Environment').GetValue('Path', $null, 'DoNotExpandEnvironmentNames') }
function Restore-UserPath($Value, [Microsoft.Win32.RegistryValueKind]$Kind) {
    $key = (Get-Item -LiteralPath 'HKCU:\').OpenSubKey('Environment', $true)
    try {
        if ($null -eq $Value) { $key.DeleteValue('Path', $false) } else { $key.SetValue('Path', $Value, $Kind) }
    } finally { $key.Close() }
}
$savedUserPath = Get-UserPath
$savedUserPathKind = [Microsoft.Win32.RegistryValueKind]::ExpandString
if ($null -ne $savedUserPath) { $savedUserPathKind = (Get-Item -LiteralPath 'HKCU:\Environment').GetValueKind('Path') }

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
    # The installs get a Path with no other phi, such as a phi from cargo install on this computer.
    $cleanPath = @($env:Path -split ';' | Where-Object { $_ -and -not (Test-Path -LiteralPath (Join-Path $_ 'phi.exe')) }) -join ';'
    function Invoke-Install([string]$DownloadUrl = "http://127.0.0.1:$port", [switch]$NoModifyPath, [string]$PathStart = '', [string]$NoModifyPathValue = '1') {
        # Windows PowerShell 5.1 makes the error output of a program into an error that stops this script.
        $ErrorActionPreference = 'Continue'
        $env:Path = $PathStart + $cleanPath
        $env:PHI_DOWNLOAD_URL = $DownloadUrl
        $env:PHI_INSTALL_DIR = $installDir
        $env:PHI_NO_MODIFY_PATH = if ($NoModifyPath) { $NoModifyPathValue } else { $null }
        $shell = (Get-Process -Id $PID).Path
        & $shell -NoProfile -File (Join-Path $staged 'install.ps1') *> $output
        $LASTEXITCODE
    }
    $phi = Join-Path $installDir 'phi.exe'

    $version = (Get-Content -LiteralPath (Join-Path $installFolder '../../Cargo.toml') | Select-String -Pattern '^version = "(.*)"$' | Select-Object -First 1).Matches[0].Groups[1].Value
    Test-Check 'the staged installer has the release version' (Select-String -Quiet -LiteralPath (Join-Path $staged 'install.ps1') -SimpleMatch "`$phiVersion = '$version'")

    $status = Invoke-Install 'http://localhost:@example.com'
    Test-Check 'an HTTP address that is not the local server stops the install' ($status -eq 1 -and (Select-String -Quiet -LiteralPath $output -SimpleMatch 'The download address must use HTTPS'))

    function Get-PathEntryCount { @((Get-UserPath) -split ';' | Where-Object { $_.TrimEnd('\') -eq $installDir }).Count }

    $status = Invoke-Install
    Test-Check 'the installer puts phi in PHI_INSTALL_DIR and runs it' ($status -eq 0 -and (Test-Path $phi) -and (Select-String -Quiet -LiteralPath $output -SimpleMatch 'phi 0.0.0-test'))
    Test-Check 'a new install adds the folder once to the user Path' ((Get-PathEntryCount) -eq 1 -and "$(Get-UserPath);".StartsWith("$installDir;") -and (Select-String -Quiet -LiteralPath $output -SimpleMatch 'Open a new terminal'))
    Test-Check 'the installer gives no warning when no other phi is on Path' (-not (Select-String -Quiet -LiteralPath $output -SimpleMatch 'warning'))
    $status = Invoke-Install
    Test-Check 'a second install does not add the folder again' ($status -eq 0 -and (Get-PathEntryCount) -eq 1)

    $cargoBin = Join-Path $work '.cargo\bin'
    New-Item -ItemType Directory -Path $cargoBin | Out-Null
    Copy-Item -LiteralPath (Join-Path $build 'phi.exe') -Destination $cargoBin
    $cargoPhi = Join-Path $cargoBin 'phi.exe'
    $status = Invoke-Install -PathStart "$cargoBin;"
    Test-Check 'with the folder in the user Path, the installer says that only this terminal runs the cargo phi' ($status -eq 0 -and (Select-String -Quiet -LiteralPath $output -SimpleMatch "phi install: This terminal still runs $cargoPhi. A new terminal runs the new phi.") -and -not (Select-String -Quiet -LiteralPath $output -SimpleMatch 'warning'))
    $status = Invoke-Install -PathStart "$cargoBin;$installDir;"
    Test-Check 'the installer warns when its folder is already on the Path after a cargo phi' ($status -eq 0 -and (Select-String -Quiet -LiteralPath $output -SimpleMatch "warning: phi in this terminal is $cargoPhi (phi 0.0.0-test), not the new $phi.") -and (Select-String -Quiet -LiteralPath $output -SimpleMatch 'cargo uninstall phi_cli'))
    $status = Invoke-Install -PathStart "$installDir;$cargoBin;"
    Test-Check 'the installer gives no warning when the new phi comes first on Path' ($status -eq 0 -and -not (Select-String -Quiet -LiteralPath $output -SimpleMatch 'warning'))

    Restore-UserPath $savedUserPath $savedUserPathKind
    $status = Invoke-Install -PathStart "$installDir;"
    Test-Check 'the installer adds the folder to the user Path also when only this terminal has it' ($status -eq 0 -and (Get-PathEntryCount) -eq 1)

    Restore-UserPath $savedUserPath $savedUserPathKind
    $status = Invoke-Install -NoModifyPath -PathStart "$cargoBin;"
    Test-Check 'with PHI_NO_MODIFY_PATH, the installer warns, with the path and the fix, when a cargo phi comes first' ($status -eq 0 -and (Select-String -Quiet -LiteralPath $output -SimpleMatch "warning: phi in this terminal is $cargoPhi (phi 0.0.0-test), not the new $phi.") -and (Select-String -Quiet -LiteralPath $output -SimpleMatch 'cargo uninstall phi_cli'))
    $otherBin = Join-Path $work 'other'
    New-Item -ItemType Directory -Path $otherBin | Out-Null
    Copy-Item -LiteralPath (Join-Path $build 'phi.exe') -Destination $otherBin
    $status = Invoke-Install -NoModifyPath -PathStart "$otherBin;"
    Test-Check 'the installer warns with the path and the fix for another phi on Path' ($status -eq 0 -and (Select-String -Quiet -LiteralPath $output -SimpleMatch "warning: phi in this terminal is $(Join-Path $otherBin 'phi.exe')") -and (Select-String -Quiet -LiteralPath $output -SimpleMatch "Remove the old phi, or put $installDir first on the Path."))
    $status = Invoke-Install -NoModifyPath
    # SetEnvironmentVariable would write the %VAR% entries of the user Path as fixed folders.
    Test-Check 'PHI_NO_MODIFY_PATH leaves the user Path and shows the Settings dialog' ($status -eq 0 -and (Get-UserPath) -eq $savedUserPath -and (Select-String -Quiet -LiteralPath $output -SimpleMatch "To use phi, add $installDir to your user Path") -and (Select-String -Quiet -LiteralPath $output -SimpleMatch 'Edit environment variables for your account') -and -not (Select-String -Quiet -LiteralPath $output -SimpleMatch 'SetEnvironmentVariable'))

    $status = Invoke-Install -NoModifyPath -NoModifyPathValue '0'
    Test-Check 'PHI_NO_MODIFY_PATH=0 changes the user Path' ($status -eq 0 -and (Get-PathEntryCount) -eq 1)
    Restore-UserPath $savedUserPath $savedUserPathKind
    $status = Invoke-Install -NoModifyPath -NoModifyPathValue 'true'
    Test-Check 'PHI_NO_MODIFY_PATH=true leaves the user Path' ($status -eq 0 -and (Get-UserPath) -eq $savedUserPath)

    $before = Get-Sha256 $phi
    Add-Content -LiteralPath (Join-Path $release $archive) -Value 'x' -NoNewline
    $status = Invoke-Install
    Test-Check 'a changed archive fails the checksum and leaves the old phi' ($status -eq 1 -and (Select-String -Quiet -LiteralPath $output -SimpleMatch "SHA-256 of $archive") -and (Get-Sha256 $phi) -eq $before)

    Set-Content -LiteralPath (Join-Path $release 'sha256.sum') -Value ''
    $status = Invoke-Install
    Test-Check 'a missing sha256.sum line stops the install' ($status -eq 1 -and (Select-String -Quiet -LiteralPath $output -SimpleMatch "sha256.sum has no line for $archive"))
} finally {
    Restore-UserPath $savedUserPath $savedUserPathKind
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
