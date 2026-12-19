$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$Installer = Get-Content -Raw (Join-Path $PSScriptRoot 'install.ps1')
$Installer = $Installer.Replace("`r`n", "`n").Replace("`r", "`n")
$TargetContract = Get-Content (Join-Path $PSScriptRoot 'release-targets.txt') | Where-Object { $_.Trim() }

foreach ($Row in $TargetContract) {
    $Fields = $Row -split '\|'
    if ($Fields.Count -ne 4) { throw "Invalid release target row: $Row" }
    if ($Fields[2] -ne 'windows') { continue }
    $Pair = "`$Target = '$($Fields[0])'`n        `$Asset = '$($Fields[1])'"
    if (-not $Installer.Contains($Pair)) { throw "PowerShell installer mapping is missing: $Row" }
}

if ($Installer -notlike '*EGGSEARCH_INSTALL_TEST_BASE_URL*') { throw 'PowerShell test base URL hook is missing' }
if ($Installer -notlike '*releases/download/v$Version*') { throw 'PowerShell pinned release URL is missing' }
if ($Installer -notlike '*releases/latest/download*') { throw 'PowerShell latest release URL is missing' }
if ($Installer -notlike '*StatusCode -eq 404*') { throw 'PowerShell binary 404 fallback is missing' }
if ($Installer -notlike '*StatusCode*else*throw*') { throw 'PowerShell non-404 download failure is not fail-closed' }
if ($Installer -notlike '*Get-FileHash -Algorithm SHA256*') { throw 'PowerShell checksum verification is missing' }
if ($Installer -notlike '*Candidate version mismatch*') { throw 'PowerShell candidate version verification is missing' }
if (-not $Installer.Contains('[string]$Integrate')) { throw 'PowerShell installer is missing the -Integrate parameter' }
if ($Installer -notlike '*ContainsKey(''Integrate'')*') { throw 'PowerShell installer must validate a bound -Integrate value' }
if ($Installer -notlike '*Invalid -Integrate value*') { throw 'PowerShell installer must reject empty or invalid -Integrate values' }
if ($Installer -notlike '*& $Destination integrate $Integrate --apply*') { throw 'PowerShell installer must invoke the installed destination binary with integrate HARNESS --apply' }
if ($Installer -notlike '*integration failed for $Integrate*') { throw 'PowerShell integration failure message is missing' }
if ($Installer -notlike '*integrate $Integrate --apply*') { throw 'PowerShell integration failure message lacks the rerunnable command' }
$ServiceIndex = $Installer.IndexOf('if ($Service) {')
$IntegrateIndex = $Installer.IndexOf('if ($Integrate) {')
if ($ServiceIndex -lt 0 -or $IntegrateIndex -le $ServiceIndex) { throw 'PowerShell installer must run startup registration before integration' }
if ($Installer -match '(?im)\bsudo\b') { throw 'PowerShell installer must not invoke sudo' }

$InstallerPath = Join-Path $PSScriptRoot 'install.ps1'
$Tokens = $null
$ParseErrors = $null
$InstallerAst = [System.Management.Automation.Language.Parser]::ParseFile($InstallerPath, [ref]$Tokens, [ref]$ParseErrors)
if ($ParseErrors.Count -gt 0) { throw 'PowerShell installer failed to parse' }
$InstallCandidateAst = $InstallerAst.Find({
    param($Node)
    $Node -is [System.Management.Automation.Language.FunctionDefinitionAst] -and $Node.Name -eq 'Install-Candidate'
}, $true)
if (-not $InstallCandidateAst) { throw 'PowerShell installer is missing Install-Candidate' }
$InstallCandidateText = $InstallCandidateAst.Extent.Text

$SavedTestMode = $env:EGGSEARCH_INSTALL_TEST_MODE
$SavedTestBaseUrl = $env:EGGSEARCH_INSTALL_TEST_BASE_URL
$env:EGGSEARCH_INSTALL_TEST_MODE = '1'
Remove-Item Env:EGGSEARCH_INSTALL_TEST_BASE_URL -ErrorAction SilentlyContinue

$ValidationError = $null
try { & $InstallerPath -Integrate '' | Out-Null } catch { $ValidationError = $_.Exception.Message }
if (-not $ValidationError -or $ValidationError -notlike '*Invalid -Integrate value*') { throw 'PowerShell installer must reject an empty -Integrate value before any install work' }
$ValidationError = $null
try { & $InstallerPath -Integrate '--service' | Out-Null } catch { $ValidationError = $_.Exception.Message }
if (-not $ValidationError -or $ValidationError -notlike '*Invalid -Integrate value*') { throw 'PowerShell installer must reject a leading-dash -Integrate value before any install work' }
$ValidationError = $null
try { & $InstallerPath -Integrate | Out-Null } catch { $ValidationError = $_.Exception.Message }
if (-not $ValidationError -or $ValidationError -notlike '*Integrate*') { throw 'PowerShell installer must reject a missing -Integrate argument' }

if ($SavedTestMode -eq $null) { Remove-Item Env:EGGSEARCH_INSTALL_TEST_MODE -ErrorAction SilentlyContinue } else { $env:EGGSEARCH_INSTALL_TEST_MODE = $SavedTestMode }
if ($SavedTestBaseUrl -eq $null) { Remove-Item Env:EGGSEARCH_INSTALL_TEST_BASE_URL -ErrorAction SilentlyContinue } else { $env:EGGSEARCH_INSTALL_TEST_BASE_URL = $SavedTestBaseUrl }

function Invoke-InstallCandidateChecked {
    param(
        [string]$CandidatePath,
        [string]$InstallDirValue,
        [string]$DestinationValue,
        [bool]$ServiceFlag,
        [string]$IntegrateValue,
        [string]$FunctionText
    )
    $InstallDirectory = $InstallDirValue
    $Destination = $DestinationValue
    $Service = $ServiceFlag
    $Integrate = $IntegrateValue
    Invoke-Expression $FunctionText
    Install-Candidate -Candidate $CandidatePath
}

function Get-CallLines {
    param([string]$LogPath)
    if (-not (Test-Path -LiteralPath $LogPath)) { return @() }
    return @(Get-Content -LiteralPath $LogPath | Where-Object { $_ -ne '' })
}

$TempRoot = Join-Path ([System.IO.Path]::GetTempPath()) ('eggsearch-ps-test-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $TempRoot | Out-Null
$OnWindowsHost = [System.Environment]::OSVersion.Platform -eq [System.PlatformID]::Win32NT
$MockPath = Join-Path $TempRoot $(if ($OnWindowsHost) { 'eggsearch.cmd' } else { 'eggsearch' })
$CallLogPath = Join-Path $TempRoot 'calls.log'
$ControlPath = Join-Path $TempRoot 'control'
New-Item -ItemType Directory -Path $ControlPath | Out-Null
$env:EGGSEARCH_PWSH_TEST_LOG = $CallLogPath
$env:EGGSEARCH_PWSH_TEST_CONTROL = $ControlPath

try {
    if ($OnWindowsHost) {
        $MockLines = @(
            '@echo off',
            'echo %*>>"%EGGSEARCH_PWSH_TEST_LOG%"',
            'if "%1"=="startup" if exist "%EGGSEARCH_PWSH_TEST_CONTROL%\startup_fail" exit /b 5',
            'if "%1"=="integrate" if exist "%EGGSEARCH_PWSH_TEST_CONTROL%\integrate_fail" exit /b 5',
            'echo mock %1 ok',
            'exit /b 0'
        )
        Set-Content -LiteralPath $MockPath -Value $MockLines -Encoding Ascii
    } else {
        $MockLines = @(
            '#!/bin/sh',
            'printf ''%s\n'' "$*" >> "$EGGSEARCH_PWSH_TEST_LOG"',
            'if [ "$1" = "startup" ] && [ -f "$EGGSEARCH_PWSH_TEST_CONTROL/startup_fail" ]; then exit 5; fi',
            'if [ "$1" = "integrate" ] && [ -f "$EGGSEARCH_PWSH_TEST_CONTROL/integrate_fail" ]; then exit 5; fi',
            'printf ''mock %s ok\n'' "$1"',
            'exit 0'
        )
        Set-Content -LiteralPath $MockPath -Value $MockLines -Encoding Ascii
        & chmod 0755 $MockPath
        if ($LASTEXITCODE -ne 0) { throw 'Failed to mark PowerShell test candidate executable' }
    }

    $CaseRoot = Join-Path $TempRoot 'default'
    $DestinationPath = Join-Path $CaseRoot 'eggsearch-mock'
    $Output = @(Invoke-InstallCandidateChecked $MockPath $CaseRoot $DestinationPath $false '' $InstallCandidateText)
    if (-not (Test-Path -LiteralPath $DestinationPath)) { throw 'Installer did not leave the candidate at the destination' }
    if ((Get-CallLines $CallLogPath).Count -ne 0) { throw 'Default install must not call startup or integrate' }
    if (-not (($Output -join "`n") -like '*Installed eggsearch at*')) { throw 'Installer did not report the installed destination' }

    Remove-Item -LiteralPath $CallLogPath -ErrorAction SilentlyContinue
    $CaseRoot = Join-Path $TempRoot 'integrate-success'
    $DestinationPath = Join-Path $CaseRoot 'eggsearch-mock'
    $Output = @(Invoke-InstallCandidateChecked $MockPath $CaseRoot $DestinationPath $false 'claude' $InstallCandidateText)
    $Calls = @(Get-CallLines $CallLogPath)
    if ($Calls.Count -ne 1 -or $Calls[0] -ne 'integrate claude --apply') { throw "Unexpected integrate calls: $($Calls -join '; ')" }
    if (-not (Test-Path -LiteralPath $DestinationPath)) { throw 'Installer removed the binary after integration success' }

    Remove-Item -LiteralPath $CallLogPath -ErrorAction SilentlyContinue
    Set-Content -LiteralPath (Join-Path $ControlPath 'integrate_fail') -Value '5'
    $CaseRoot = Join-Path $TempRoot 'integrate-failure'
    $DestinationPath = Join-Path $CaseRoot 'eggsearch-mock'
    $FailedMessage = $null
    try { Invoke-InstallCandidateChecked $MockPath $CaseRoot $DestinationPath $false 'claude' $InstallCandidateText | Out-Null } catch { $FailedMessage = $_.Exception.Message }
    Remove-Item -LiteralPath (Join-Path $ControlPath 'integrate_fail') -ErrorAction SilentlyContinue
    if (-not $FailedMessage -or $FailedMessage -notlike '*integration failed for claude*') { throw 'PowerShell installer must fail when integration fails' }
    if ($FailedMessage -notlike "*Run '$DestinationPath integrate claude --apply' to retry*") { throw 'PowerShell integration failure message lacks the rerunnable absolute command' }
    if (-not (Test-Path -LiteralPath $DestinationPath)) { throw 'PowerShell installer must leave the binary installed after integration failure' }
    $Calls = @(Get-CallLines $CallLogPath)
    if ($Calls.Count -ne 1 -or $Calls[0] -ne 'integrate claude --apply') { throw "Integration failure lost the invocation record: $($Calls -join '; ')" }

    Remove-Item -LiteralPath $CallLogPath -ErrorAction SilentlyContinue
    $CaseRoot = Join-Path $TempRoot 'service-integrate'
    $DestinationPath = Join-Path $CaseRoot 'eggsearch-mock'
    $Output = @(Invoke-InstallCandidateChecked $MockPath $CaseRoot $DestinationPath $true 'claude' $InstallCandidateText)
    $Calls = @(Get-CallLines $CallLogPath)
    if ($Calls.Count -ne 2 -or $Calls[0] -ne 'startup install' -or $Calls[1] -ne 'integrate claude --apply') { throw "PowerShell --service and -Integrate order is wrong: $($Calls -join '; ')" }

    Remove-Item -LiteralPath $CallLogPath -ErrorAction SilentlyContinue
    Set-Content -LiteralPath (Join-Path $ControlPath 'startup_fail') -Value '5'
    $CaseRoot = Join-Path $TempRoot 'startup-failure'
    $DestinationPath = Join-Path $CaseRoot 'eggsearch-mock'
    $FailedMessage = $null
    try { Invoke-InstallCandidateChecked $MockPath $CaseRoot $DestinationPath $true 'claude' $InstallCandidateText | Out-Null } catch { $FailedMessage = $_.Exception.Message }
    Remove-Item -LiteralPath (Join-Path $ControlPath 'startup_fail') -ErrorAction SilentlyContinue
    if (-not $FailedMessage -or $FailedMessage -notlike '*startup registration failed*') { throw 'PowerShell installer must fail when startup registration fails' }
    if (-not (Test-Path -LiteralPath $DestinationPath)) { throw 'PowerShell installer must leave the binary installed after startup failure' }
    $Calls = @(Get-CallLines $CallLogPath)
    if ($Calls.Count -ne 1 -or $Calls[0] -ne 'startup install') { throw "Startup failure must prevent integrate: $($Calls -join '; ')" }
} finally {
    Remove-Item -LiteralPath $TempRoot -Recurse -Force -ErrorAction SilentlyContinue
}

Write-Output 'PowerShell installer contract checks passed'
