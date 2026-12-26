# Read the installer database without launching the installer.
param([Parameter(Mandatory)][string]$Path)
$ErrorActionPreference = 'Stop'
$file = (Resolve-Path -LiteralPath $Path).Path
$installer = New-Object -ComObject WindowsInstaller.Installer
$db = $installer.OpenDatabase($file, 0)
$view = $db.OpenView('SELECT `FileName`, `FileSize` FROM `File`')
$view.Execute()
$names = @()
while ($row = $view.Fetch()) {
    $names += ($row.StringData(1) -split '\|')[-1]
    if ($row.IntegerData(2) -le 0) { throw 'Empty MSI payload file' }
}
$view.Close()
$expected = @('fourutools.exe', 'LICENSE.txt', 'THIRD-PARTY-NOTICES.txt')
if (($names.Count -ne $expected.Count) -or (Compare-Object -ReferenceObject $expected -DifferenceObject $names -CaseSensitive)) {
    throw 'Unexpected MSI files. Use a clean target directory. Do not distribute this installer.'
}
Write-Output 'MSI File table verified. Only the executable and both notices are installed.'
