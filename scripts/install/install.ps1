# Installs phi from a GitHub release of Phi Engine, after a check of its SHA-256.
#
#   powershell -c "irm https://github.com/alexanderwanyoike/phi-engine/releases/latest/download/install.ps1 | iex"
#
# The installer adds the folder of phi to the user Path. Set PHI_NO_MODIFY_PATH=1 to change nothing.
# PHI_INSTALL_DIR sets the folder for phi (default %LOCALAPPDATA%\Phi\bin).
# PHI_DOWNLOAD_URL sets the address of the release files (the tests use a local server).

# A script block, so that iex does not change the variables and settings of the user's shell.
& {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'

    # scripts/install/stage.sh writes this value into the release copy of this script.
    $phiVersion = '@PHI_VERSION@'

    $architecture = $env:PROCESSOR_ARCHITECTURE
    if ($env:PROCESSOR_ARCHITEW6432) { $architecture = $env:PROCESSOR_ARCHITEW6432 }
    # Windows on ARM64 runs the x86-64 phi with its x86-64 emulation.
    if ($architecture -notin 'AMD64', 'ARM64') {
        throw "phi install: Phi has no release for the $architecture processor."
    }
    $target = 'x86_64-pc-windows-msvc'

    $baseUrl = $env:PHI_DOWNLOAD_URL
    if (-not $baseUrl) { $baseUrl = "https://github.com/alexanderwanyoike/phi-engine/releases/download/v$phiVersion" }
    # Only the local server of the tests uses HTTP.
    if ($baseUrl -notmatch '^https://' -and $baseUrl -notmatch '^http://(127\.0\.0\.1|localhost):\d+(/|$)') {
        throw "phi install: The download address must use HTTPS: $baseUrl"
    }
    $installDir = $env:PHI_INSTALL_DIR
    if (-not $installDir) { $installDir = Join-Path $env:LOCALAPPDATA 'Phi\bin' }
    $archive = "phi_cli-$target.zip"

    # Windows PowerShell 5.1 does not always allow TLS 1.2.
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

    $work = Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid())
    New-Item -ItemType Directory -Path $work | Out-Null
    try {
        Write-Output "phi install: Downloading Phi $phiVersion for $target"
        $archivePath = Join-Path $work $archive
        $sumPath = Join-Path $work 'sha256.sum'
        Invoke-WebRequest -UseBasicParsing -Uri "$baseUrl/$archive" -OutFile $archivePath
        Invoke-WebRequest -UseBasicParsing -Uri "$baseUrl/sha256.sum" -OutFile $sumPath

        $expected = $null
        foreach ($line in Get-Content -LiteralPath $sumPath) {
            $fields = $line -split '\s+', 2
            if ($fields.Count -eq 2 -and ($fields[1] -eq $archive -or $fields[1] -eq "*$archive")) {
                $expected = $fields[0].ToLowerInvariant()
                break
            }
        }
        if (-not $expected) {
            throw "phi install: sha256.sum has no line for $archive. The installer changed nothing."
        }
        $actual = (Get-FileHash -Algorithm SHA256 -LiteralPath $archivePath).Hash.ToLowerInvariant()
        if ($actual -ne $expected) {
            throw "phi install: The SHA-256 of $archive is $actual, and the release says $expected. The installer changed nothing."
        }

        $files = Join-Path $work 'files'
        Expand-Archive -LiteralPath $archivePath -DestinationPath $files
        $newPhi = Get-ChildItem -LiteralPath $files -Recurse -File -Filter 'phi.exe' | Select-Object -First 1
        if (-not $newPhi) {
            throw "phi install: $archive has no phi.exe. The installer changed nothing."
        }
        $version = & $newPhi.FullName --version
        if ($LASTEXITCODE -ne 0) {
            throw 'phi install: The new phi does not start. The installer changed nothing.'
        }

        New-Item -ItemType Directory -Force -Path $installDir | Out-Null
        $installed = Join-Path $installDir 'phi.exe'
        $staged = Join-Path $installDir 'phi.exe.new'
        # A copy to a new file first, so that a failed write does not damage the old phi.
        try {
            Copy-Item -LiteralPath $newPhi.FullName -Destination $staged -Force
            if (Test-Path -LiteralPath $installed) {
                [IO.File]::Replace($staged, $installed, [NullString]::Value)
            } else {
                Move-Item -LiteralPath $staged -Destination $installed
            }
        } catch {
            Remove-Item -LiteralPath $staged -Force -ErrorAction SilentlyContinue
            throw "phi install: The installer cannot replace $installed ($($_.Exception.Message)). If phi is running, stop it, then run the installer again."
        }
        Write-Output "phi install: Installed $version in $installDir"

        # The raw registry value, as the bun installer reads it, so that an entry such as
        # %USERPROFILE%\bin keeps its variable. [Environment]::SetEnvironmentVariable expands it.
        $environment = (Get-Item -LiteralPath 'HKCU:\').OpenSubKey('Environment', $true)
        try {
            $userPath = $environment.GetValue('Path', $null, 'DoNotExpandEnvironmentNames')
            $entries = @("$userPath" -split ';' | Where-Object { $_ })
            $folder = $installDir.TrimEnd('\')
            $onPath = @(($env:Path -split ';') + $entries | ForEach-Object { $_.TrimEnd('\') }) -contains $folder
            $inUserPath = @($entries | ForEach-Object { $_.TrimEnd('\') }) -contains $folder
            if (-not $onPath) {
                if ($env:PHI_NO_MODIFY_PATH) {
                    Write-Output 'phi install: To use phi, run this command:'
                    $quoted = $installDir.Replace("'", "''")
                    Write-Output "  [Environment]::SetEnvironmentVariable('Path', '$quoted;' + [Environment]::GetEnvironmentVariable('Path', 'User'), 'User')"
                } else {
                    $kind = [Microsoft.Win32.RegistryValueKind]::ExpandString
                    if ($null -ne $userPath) { $kind = $environment.GetValueKind('Path') }
                    $environment.SetValue('Path', (@($installDir) + $entries) -join ';', $kind)
                    # The broadcast of the bun installer tells Explorer to read the user Path again,
                    # so that a new terminal gets it.
                    if (-not ('PhiInstall.NativeMethods' -as [Type])) {
                        Add-Type -Namespace PhiInstall -Name NativeMethods -MemberDefinition '[DllImport("user32.dll", SetLastError = true, CharSet = CharSet.Auto)] public static extern IntPtr SendMessageTimeout(IntPtr hWnd, uint Msg, UIntPtr wParam, string lParam, uint fuFlags, uint uTimeout, out UIntPtr lpdwResult);'
                    }
                    $result = [UIntPtr]::Zero
                    $broadcast = [IntPtr]0xffff
                    $settingChange = 0x1a
                    $abortIfHung = 2
                    [PhiInstall.NativeMethods]::SendMessageTimeout($broadcast, $settingChange, [UIntPtr]::Zero, 'Environment', $abortIfHung, 5000, [ref]$result) | Out-Null
                    $inUserPath = $true
                    Write-Output "phi install: Added $installDir to the user Path."
                }
                Write-Output 'phi install: Open a new terminal to use phi.'
            }
        } finally {
            $environment.Close()
        }

        # The shell of the user runs the first phi on the Path, and it can be an older phi from cargo install.
        # The installer puts the folder first in the user Path, so a new terminal runs the new phi,
        # unless the folder is already on the Path after the other phi, or the other phi is in the
        # machine Path, which comes before the user Path.
        $other = Get-Command phi -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
        $inSessionPath = @($env:Path -split ';' | ForEach-Object { $_.TrimEnd('\') }) -contains $folder
        $otherFolder = if ($other) { (Split-Path -Parent $other.Source).TrimEnd('\') } else { $null }
        $machinePath = @([Environment]::GetEnvironmentVariable('Path', 'Machine') -split ';' | ForEach-Object { $_.TrimEnd('\') })
        if ($other -and $other.Source -ne $installed -and $inUserPath -and -not $inSessionPath -and $machinePath -notcontains $otherFolder) {
            Write-Output "phi install: This terminal still runs $($other.Source). A new terminal runs the new phi."
        } elseif ($other -and $other.Source -ne $installed) {
            $otherVersion = $null
            try { $otherVersion = & $other.Source --version } catch { $otherVersion = $null }
            if (-not $otherVersion) { $otherVersion = 'an unknown version' }
            Write-Output "phi install: warning: phi in this terminal is $($other.Source) ($otherVersion), not the new $installed."
            if ($other.Source -like '*\.cargo\bin\phi.exe') {
                Write-Output 'phi install: warning: To remove the old phi, run: cargo uninstall phi_cli'
            } else {
                Write-Output "phi install: warning: Remove the old phi, or put $installDir first on the Path."
            }
        }
    } finally {
        Remove-Item -Recurse -Force -LiteralPath $work -ErrorAction SilentlyContinue
    }
}
