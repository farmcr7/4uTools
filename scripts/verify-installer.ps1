# Disposable hosted Windows user profile only. Never invoke on a developer PC.
param([ValidateSet("nsis", "msi")][string]$Format = "nsis")
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:QA_RUNNER -ne 'github-hosted' -or $env:RUNNER_OS -ne 'Windows') {
    throw 'Requires a disposable hosted Windows machine'
}
$install = Join-Path $env:LOCALAPPDATA '4uTools'
$data = Join-Path $env:LOCALAPPDATA 'com.fourutools.desktop'
$db = Join-Path $data 'metadata.sqlite3'
$client = Join-Path $install 'fourutools.exe'
$uninstall = Join-Path $install 'uninstall.exe'
if ($Format -eq 'msi') {
    $install = Join-Path $env:RUNNER_TEMP 'fourutools-msi'
    $client = Join-Path $install 'fourutools.exe'
    $setups = @(Get-ChildItem -LiteralPath 'src-tauri/target/release/bundle/msi' -Filter '*.msi' -File)
} else {
    $setups = @(Get-ChildItem -LiteralPath 'src-tauri/target/release/bundle/nsis' -Filter '*-setup.exe' -File)
}
if ($setups.Count -ne 1 -or (Test-Path -LiteralPath $install) -or (Test-Path -LiteralPath $data) -or
    (Test-Path -LiteralPath 'HKCU:\Software\fourutools\4uTools')) {
    throw 'Expected one installer and an unused profile'
}
$candidate = $setups[0].FullName
if ($Format -eq 'msi') {
    & "$PSScriptRoot/check-msi.ps1" -Path $candidate
} else {
    $template = Get-Content -Raw -LiteralPath 'src-tauri/target/release/nsis/x64/installer.nsi'
    if (!$template.Contains('!define ALLOWDOWNGRADES "false"') -or !$template.Contains('$(silentDowngrades)')) {
        throw 'Missing NSIS downgrade policy'
    }
}
$exeHash = node scripts/windows-payload.mjs $Format 'src-tauri/target/release/fourutools.exe'
if ($LASTEXITCODE -ne 0 -or $exeHash -notmatch '^[a-f0-9]{64}
$candidateHash = (Get-FileHash $candidate).Hash
Write-Output "Candidate $($setups[0].Name) $($setups[0].Length) bytes SHA256 $candidateHash"
$version = (Get-Content -Raw package.json | ConvertFrom-Json).version
# Exercise installer version rules with identical application payloads.
node node_modules/@tauri-apps/cli/tauri.js bundle --config src-tauri/tauri.review.conf.json --config '{"version":"0.8.9"}' --bundles $Format --ci
if ($LASTEXITCODE -ne 0 -or (Get-FileHash $candidate).Hash -ne $candidateHash) { throw 'Fixture build damaged candidate' }
$old = $candidate.Replace("_$($version)_", '_0.8.9_')
if ($old -eq $candidate -or !(Test-Path -LiteralPath $old)) { throw 'Fixture package missing' }
function Assert-InstalledVersion([string]$Expected) {
    $keys = if ($Format -eq 'nsis') {
        'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\4uTools'
    } else {
        'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*'
    }
    if ((Get-FileHash -LiteralPath $client).Hash -ne $exeHash) { throw 'Installed executable differs from candidate' }
    $entries = @(Get-ItemProperty -Path $keys | Where-Object DisplayName -eq '4uTools')
    if ($entries.Count -ne 1 -or $entries[0].DisplayVersion -ne $Expected) { throw "Expected installed version $Expected" }
}
function Invoke-EvaluationInstaller([string]$Path, [switch]$Repair, [switch]$Reject) {
    $arguments = '/S'
    if ($Format -eq 'msi') {
        $package = $Path
        if ($Path -eq $uninstall) {
            $package = $candidate
            $arguments = "/x `"$package`" /qn /norestart"
        } elseif ($Repair) {
            $arguments = "/fa `"$package`" /qn /norestart"
        } else {
            $arguments = "/i `"$package`" /qn /norestart INSTALLDIR=`"$install`""
        }
        $Path = Join-Path $env:SystemRoot 'System32\msiexec.exe'
    }
    if ($Reject -and $Format -eq 'msi') {
        $log = Join-Path $env:RUNNER_TEMP 'fourutools-downgrade.log'
        $arguments += " /L*v `"$log`""
    }
    $child = Start-Process -FilePath $Path -ArgumentList $arguments -WindowStyle Hidden -PassThru
    if (-not $child.WaitForExit(180000)) { throw 'Installer exceeded deadline' }
    if ($Reject) {
        if ($Format -eq 'msi' -and !(Select-String -Quiet -LiteralPath $log -Pattern 'WIX_DOWNGRADE_DETECTED property')) {
            throw 'Windows Installer did not detect the higher installed version'
        }
        $allowed = if ($Format -eq 'msi') { 1603,1638 } else { 1,2 }
        if ($child.ExitCode -notin $allowed) { throw "Unexpected downgrade result $($child.ExitCode)" }
    } elseif ($child.ExitCode -ne 0) { throw "Installer failed $($child.ExitCode)" }
}
function Test-EvaluationLaunch {
    $process = Start-Process -FilePath $client -WindowStyle Hidden -PassThru
    for ($i = 0; $i -lt 90; $i++) {
        $process.Refresh()
        if ($process.HasExited) { throw 'Application stopped during startup' }
        if ($process.MainWindowHandle -ne 0 -and (Test-Path -LiteralPath $db)) { break }
        Start-Sleep -Seconds 1
    }
    if ($process.MainWindowHandle -eq 0 -or -not $process.Responding) { throw 'Window not responding' }
    if (-not $process.CloseMainWindow() -or -not $process.WaitForExit(30000) -or $process.ExitCode -ne 0) {
        throw 'Application shutdown failed'
    }
    if (-not (Test-Path -LiteralPath $db)) { throw 'Missing local database' }
}
Invoke-EvaluationInstaller $old
Assert-InstalledVersion '0.8.9'
Test-EvaluationLaunch
$digest = (Get-FileHash -LiteralPath $db).Hash
Invoke-EvaluationInstaller $candidate
Assert-InstalledVersion $version
Invoke-EvaluationInstaller $old -Reject
Assert-InstalledVersion $version
if ((Get-FileHash -LiteralPath $db).Hash -ne $digest) { throw 'Version changes altered metadata' }
Write-Output "$Format upgrade succeeded and the older fixture failed. Version and installed executable stayed intact."
if ((Get-FileHash -LiteralPath (Join-Path $install 'LICENSE.txt')).Hash -ne (Get-FileHash -LiteralPath 'LICENSE').Hash) {
    throw 'Installed first-party license does not match the repository'
}
if ((Get-FileHash -LiteralPath (Join-Path $install 'THIRD-PARTY-NOTICES.txt')).Hash -ne (Get-FileHash -LiteralPath 'src-tauri/target/release/review/RUNTIME-NOTICES.txt').Hash) {
    throw 'Installed review notices differ'
}
Test-EvaluationLaunch
# Same-version reinstall and ordinary uninstall must preserve the metadata.
$digest = (Get-FileHash -LiteralPath $db).Hash
Invoke-EvaluationInstaller $candidate -Repair
Assert-InstalledVersion $version
if ((Get-FileHash -LiteralPath $db).Hash -ne $digest) { throw 'Reinstallation altered metadata' }
Test-EvaluationLaunch
$digest = (Get-FileHash -LiteralPath $db).Hash
Invoke-EvaluationInstaller $uninstall
for ($i = 0; $i -lt 30 -and (Test-Path -LiteralPath $client); $i++) { Start-Sleep -Seconds 1 }
if ((Test-Path -LiteralPath $client) -or (Get-FileHash -LiteralPath $db).Hash -ne $digest) {
    throw 'Uninstall left the client or changed user metadata'
}
Write-Output "$Format installed, launched, repaired or reinstalled, relaunched and uninstalled. Metadata retained.") { throw 'Missing expected payload hash' }
$candidateHash = (Get-FileHash $candidate).Hash
Write-Output "Candidate $($setups[0].Name) $($setups[0].Length) bytes SHA256 $candidateHash"
$version = (Get-Content -Raw package.json | ConvertFrom-Json).version
# Exercise installer version rules with identical application payloads.
node node_modules/@tauri-apps/cli/tauri.js bundle --config src-tauri/tauri.review.conf.json --config '{"version":"0.8.9"}' --bundles $Format --ci
if ($LASTEXITCODE -ne 0 -or (Get-FileHash $candidate).Hash -ne $candidateHash) { throw 'Fixture build damaged candidate' }
$old = $candidate.Replace("_$($version)_", '_0.8.9_')
if ($old -eq $candidate -or !(Test-Path -LiteralPath $old)) { throw 'Fixture package missing' }
function Assert-InstalledVersion([string]$Expected) {
    $keys = if ($Format -eq 'nsis') {
        'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\4uTools'
    } else {
        'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*'
    }
    if ((Get-FileHash -LiteralPath $client).Hash -ne $exeHash) { throw 'Installed executable differs from candidate' }
    $entries = @(Get-ItemProperty -Path $keys | Where-Object DisplayName -eq '4uTools')
    if ($entries.Count -ne 1 -or $entries[0].DisplayVersion -ne $Expected) { throw "Expected installed version $Expected" }
}
function Invoke-EvaluationInstaller([string]$Path, [switch]$Repair, [switch]$Reject) {
    $arguments = '/S'
    if ($Format -eq 'msi') {
        $package = $Path
        if ($Path -eq $uninstall) {
            $package = $candidate
            $arguments = "/x `"$package`" /qn /norestart"
        } elseif ($Repair) {
            $arguments = "/fa `"$package`" /qn /norestart"
        } else {
            $arguments = "/i `"$package`" /qn /norestart INSTALLDIR=`"$install`""
        }
        $Path = Join-Path $env:SystemRoot 'System32\msiexec.exe'
    }
    if ($Reject -and $Format -eq 'msi') {
        $log = Join-Path $env:RUNNER_TEMP 'fourutools-downgrade.log'
        $arguments += " /L*v `"$log`""
    }
    $child = Start-Process -FilePath $Path -ArgumentList $arguments -WindowStyle Hidden -PassThru
    if (-not $child.WaitForExit(180000)) { throw 'Installer exceeded deadline' }
    if ($Reject) {
        if ($Format -eq 'msi' -and !(Select-String -Quiet -LiteralPath $log -Pattern 'WIX_DOWNGRADE_DETECTED property')) {
            throw 'Windows Installer did not detect the higher installed version'
        }
        $allowed = if ($Format -eq 'msi') { 1603,1638 } else { 1,2 }
        if ($child.ExitCode -notin $allowed) { throw "Unexpected downgrade result $($child.ExitCode)" }
    } elseif ($child.ExitCode -ne 0) { throw "Installer failed $($child.ExitCode)" }
}
function Test-EvaluationLaunch {
    $process = Start-Process -FilePath $client -WindowStyle Hidden -PassThru
    for ($i = 0; $i -lt 90; $i++) {
        $process.Refresh()
        if ($process.HasExited) { throw 'Application stopped during startup' }
        if ($process.MainWindowHandle -ne 0 -and (Test-Path -LiteralPath $db)) { break }
        Start-Sleep -Seconds 1
    }
    if ($process.MainWindowHandle -eq 0 -or -not $process.Responding) { throw 'Window not responding' }
    if (-not $process.CloseMainWindow() -or -not $process.WaitForExit(30000) -or $process.ExitCode -ne 0) {
        throw 'Application shutdown failed'
    }
    if (-not (Test-Path -LiteralPath $db)) { throw 'Missing local database' }
}
Invoke-EvaluationInstaller $old
Assert-InstalledVersion '0.8.9'
Test-EvaluationLaunch
$digest = (Get-FileHash -LiteralPath $db).Hash
Invoke-EvaluationInstaller $candidate
Assert-InstalledVersion $version
Invoke-EvaluationInstaller $old -Reject
Assert-InstalledVersion $version
if ((Get-FileHash -LiteralPath $db).Hash -ne $digest) { throw 'Version changes altered metadata' }
Write-Output "$Format upgrade succeeded and the older fixture failed. Version and installed executable stayed intact."
if ((Get-FileHash -LiteralPath (Join-Path $install 'LICENSE.txt')).Hash -ne (Get-FileHash -LiteralPath 'LICENSE').Hash) {
    throw 'Installed first-party license does not match the repository'
}
if ((Get-FileHash -LiteralPath (Join-Path $install 'THIRD-PARTY-NOTICES.txt')).Hash -ne (Get-FileHash -LiteralPath 'src-tauri/target/release/review/RUNTIME-NOTICES.txt').Hash) {
    throw 'Installed review notices differ'
}
Test-EvaluationLaunch
# Same-version reinstall and ordinary uninstall must preserve the metadata.
$digest = (Get-FileHash -LiteralPath $db).Hash
Invoke-EvaluationInstaller $candidate -Repair
Assert-InstalledVersion $version
if ((Get-FileHash -LiteralPath $db).Hash -ne $digest) { throw 'Reinstallation altered metadata' }
Test-EvaluationLaunch
$digest = (Get-FileHash -LiteralPath $db).Hash
Invoke-EvaluationInstaller $uninstall
for ($i = 0; $i -lt 30 -and (Test-Path -LiteralPath $client); $i++) { Start-Sleep -Seconds 1 }
if ((Test-Path -LiteralPath $client) -or (Get-FileHash -LiteralPath $db).Hash -ne $digest) {
    throw 'Uninstall left the client or changed user metadata'
}
Write-Output "$Format installed, launched, repaired or reinstalled, relaunched and uninstalled. Metadata retained."
