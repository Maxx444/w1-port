# Lets Battle.net be pointed at the test copy of Warcraft II Remastered, and back again.
#
# Battle.net only starts the install it has on record, and it only offers "Locate the game" when
# that install is gone from its folder. So this script parks the Program Files install under
# another name (nothing is deleted or changed inside it), and puts it back later.
#
#   powershell -ExecutionPolicy Bypass -File tools\battlenet-switch.ps1 -To copy
#   powershell -ExecutionPolicy Bypass -File tools\battlenet-switch.ps1 -To stock
#
# Renaming a folder inside Program Files needs administrator rights: the script asks for them
# (the Windows "allow this app to make changes" prompt) if it does not have them.

param(
    [Parameter(Mandatory = $true)][ValidateSet('copy', 'stock')][string]$To,
    [string]$Install = 'C:\Program Files (x86)\Warcraft II Remastered',
    [string]$Copy = "$env:USERPROFILE\W2R-test-copy"
)

$Parked = "$Install (stock, parked)"

$identity = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
if (-not $identity.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    Write-Host 'Asking Windows for administrator rights...'
    $arguments = @('-NoExit', '-ExecutionPolicy', 'Bypass', '-File', "`"$PSCommandPath`"", '-To', $To, '-Install', "`"$Install`"", '-Copy', "`"$Copy`"")
    Start-Process powershell -Verb RunAs -ArgumentList $arguments
    return
}

if (Get-Process | Where-Object { $_.ProcessName -like 'Warcraft*' }) {
    Write-Host 'Warcraft is running. Close it first, then run this again.' -ForegroundColor Yellow
    return
}

# Windows will not rename a folder while a program is running from inside it. The Mod Loader, its
# toolkit (x86\Mods\W2Toolkit) and PUDForge all live in the game folder.
$folder = if ($To -eq 'copy') { $Install } else { $Parked }
$inside = @(Get-CimInstance Win32_Process | Where-Object { $_.ExecutablePath -and $_.ExecutablePath.StartsWith($folder + '\', [StringComparison]::OrdinalIgnoreCase) })
if ($inside.Count -gt 0) {
    Write-Host 'These programs are running from inside the game folder and have to be closed first:' -ForegroundColor Yellow
    $inside | ForEach-Object { Write-Host "  $($_.Name)  ($($_.ExecutablePath))" }
    if ((Read-Host 'Close them now? (y/n)') -ne 'y') {
        Write-Host 'Nothing changed. Close them yourself, then run this again.'
        return
    }
    $inside | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
    Start-Sleep -Seconds 2
}

# Battle.net and its helper keep the game folder open and remember where the game is.
Get-Process | Where-Object { $_.ProcessName -in @('Battle.net', 'Agent') } | ForEach-Object {
    Write-Host "Closing $($_.ProcessName) ($($_.Id))"
    Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue
}
Start-Sleep -Seconds 3

if ($To -eq 'copy') {
    if (-not (Test-Path (Join-Path $Copy 'x86\Warcraft II.exe'))) {
        Write-Host "No game found in $Copy : nothing done." -ForegroundColor Yellow
        return
    }
    if (Test-Path $Parked) {
        Write-Host "Already parked: $Parked"
    } elseif (Test-Path $Install) {
        try {
            Rename-Item -LiteralPath $Install -NewName (Split-Path $Parked -Leaf) -ErrorAction Stop
        } catch {
            Write-Host "Windows refused to rename the folder: $($_.Exception.Message)" -ForegroundColor Red
            Write-Host 'Something still has it open. Close any File Explorer window showing it and any program started from it, then run this again.'
            Write-Host 'Nothing was changed.'
            return
        }
        Write-Host "Parked the Program Files install as: $Parked" -ForegroundColor Green
    } else {
        Write-Host "Nothing at $Install to park." -ForegroundColor Yellow
    }
    Write-Host ''
    Write-Host 'Next, in Battle.net:'
    Write-Host '  1. Start Battle.net and open the Warcraft II: Remastered page.'
    Write-Host '  2. Do NOT press Install. Use "Locate the game" (small link by the Install button).'
    Write-Host "  3. Choose this folder: $Copy"
    Write-Host '  4. Let Battle.net finish whatever checking or updating it wants. Do not press Play yet.'
} else {
    if ((Test-Path $Parked) -and -not (Test-Path $Install)) {
        try {
            Rename-Item -LiteralPath $Parked -NewName (Split-Path $Install -Leaf) -ErrorAction Stop
        } catch {
            Write-Host "Windows refused to rename the folder: $($_.Exception.Message)" -ForegroundColor Red
            Write-Host 'Something still has it open. Close any File Explorer window showing it and any program started from it, then run this again.'
            Write-Host 'Nothing was changed.'
            return
        }
        Write-Host "Put the Program Files install back: $Install" -ForegroundColor Green
    } elseif (Test-Path $Install) {
        Write-Host "The install is already at $Install : nothing to rename." -ForegroundColor Yellow
    } else {
        Write-Host "Found neither $Parked nor $Install." -ForegroundColor Red
        return
    }
    Write-Host ''
    Write-Host 'Next, in Battle.net:'
    Write-Host '  1. Start Battle.net and open the Warcraft II: Remastered page.'
    Write-Host '  2. If it does not show Play, use "Locate the game" and choose:'
    Write-Host "     $Install"
}
