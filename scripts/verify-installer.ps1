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
function Invoke-EvaluationInstaller([string]$Path) {
    $arguments = '/S'
    if ($Format -eq 'msi') {
        $package = $setups[0].FullName
        if ($Path -eq $uninstall) {
            $arguments = "/x `"$package`" /qn /norestart"
        } elseif (Test-Path -LiteralPath $client) {
            $arguments = "/fa `"$package`" /qn /norestart"
        } else {
            $arguments = "/i `"$package`" /qn /norestart INSTALLDIR=`"$install`""
        }
        $Path = Join-Path $env:SystemRoot 'System32\msiexec.exe'
    }
    $child = Start-Process -FilePath $Path -ArgumentList $arguments -WindowStyle Hidden -PassThru
    if (-not $child.WaitForExit(180000) -or $child.ExitCode -ne 0) {
        throw 'Installer did not exit successfully'
    }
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
Invoke-EvaluationInstaller $setups[0].FullName
if ((Get-FileHash -LiteralPath (Join-Path $install 'LICENSE.txt')).Hash -ne (Get-FileHash -LiteralPath 'LICENSE').Hash) {
    throw 'Installed first-party license does not match the repository'
}
if ((Get-FileHash -LiteralPath (Join-Path $install 'THIRD-PARTY-NOTICES.txt')).Hash -ne (Get-FileHash -LiteralPath 'src-tauri/target/release/review/RUNTIME-NOTICES.txt').Hash) {
    throw 'Installed review notices differ'
}
Test-EvaluationLaunch
# Same-version reinstall and ordinary uninstall must preserve the metadata.
$digest = (Get-FileHash -LiteralPath $db).Hash
Invoke-EvaluationInstaller $setups[0].FullName
if ((Get-FileHash -LiteralPath $db).Hash -ne $digest) { throw 'Reinstallation altered metadata' }
Test-EvaluationLaunch
$digest = (Get-FileHash -LiteralPath $db).Hash
Invoke-EvaluationInstaller $uninstall
for ($i = 0; $i -lt 30 -and (Test-Path -LiteralPath $client); $i++) { Start-Sleep -Seconds 1 }
if ((Test-Path -LiteralPath $client) -or (Get-FileHash -LiteralPath $db).Hash -ne $digest) {
    throw 'Uninstall left the client or changed user metadata'
}
Write-Output "$Format installed, launched, repaired or reinstalled, relaunched and uninstalled. Metadata retained."
