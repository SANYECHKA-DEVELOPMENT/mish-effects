# SPDX-License-Identifier: GPL-3.0-only
# Installs a release that is out for this person and has it update itself to the newest one,
# as "Download and install" and "Restart now" do it: the program runs the installer of the
# newer version without its windows, and the installer starts the program again.
# usage: scripts/try-update.ps1 <tag to start from>
param([Parameter(Mandatory)][string]$From)
$ErrorActionPreference = 'Stop'
$repo = if ($env:GITHUB_REPOSITORY) { $env:GITHUB_REPOSITORY } else { 'SANYECHKA-DEVELOPMENT/mish-effects' }
$work = Join-Path ([IO.Path]::GetTempPath()) "try-update-$PID"
New-Item -ItemType Directory -Force $work | Out-Null
$app = Join-Path $env:LOCALAPPDATA 'Programs\MISH Effects'

# A trial version is offered trial versions too, a release only releases.
$only = if ($From -match '-') { '' } else { '| select(.prerelease | not)' }
$newest = gh api "repos/$repo/releases?per_page=30" --jq "[.[] | select(.draft | not) $only] | .[0].tag_name"
if ($newest -eq $From) { throw "$From is the newest release: there is nothing to update to" }
$want = $newest.TrimStart('v')
Write-Host "from $From to $newest"

# The program has no console of its own, so what it says goes into a file.
function Have {
    $said = Join-Path $work 'version.txt'
    $p = Start-Process -PassThru -NoNewWindow -FilePath "$app\mish.exe" -ArgumentList '--version' -RedirectStandardOutput $said
    $null = $p.Handle
    if (-not $p.WaitForExit(60000)) { throw 'mish --version did not end' }
    (Get-Content $said -Raw).Trim() -replace '^MISH Effects ', ''
}
# Only the process itself is waited for: what it starts goes on after it.
function Run([string]$exe, [string[]]$arguments, [int]$seconds) {
    Write-Host "$(Get-Date -Format HH:mm:ss) $(Split-Path -Leaf $exe) $arguments"
    $p = Start-Process -PassThru -NoNewWindow -FilePath $exe -ArgumentList $arguments
    $null = $p.Handle
    if (-not $p.WaitForExit($seconds * 1000)) { throw "$exe did not end in $seconds seconds" }
    if ($p.ExitCode -ne 0) { throw "$exe ended with $($p.ExitCode)" }
}
function Installers { Get-Process | Where-Object { $_.ProcessName -like 'MISH-Effects-*-setup*' } }

gh release download $From --repo $repo --pattern '*-windows-x86_64-setup.exe' --dir $work
if ($LASTEXITCODE -ne 0) { throw "the installer of $From could not be downloaded" }
$setup = (Get-ChildItem $work -Filter '*-setup.exe')[0].FullName
Run $setup ('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/CURRENTUSER') 300
$had = Have
if ($had -ne $From.TrimStart('v')) { throw "installed version $had, and $From was expected" }

Run "$app\mish.exe" ('--update', '--restart') 600
# The installer of the newer version works on by itself now. When it is gone, the newer version
# has to be there and has to run.
$until = (Get-Date).AddMinutes(5)
Start-Sleep -Seconds 5
while (Installers) {
    if ((Get-Date) -gt $until) { throw 'the installer of the newer version did not end in five minutes' }
    Start-Sleep -Seconds 3
}
$running = $false
while (-not $running) {
    $running = [bool](Get-Process -Name mish -ErrorAction SilentlyContinue)
    if (-not $running -and (Get-Date) -gt $until) { throw 'the program was not started again' }
    if (-not $running) { Start-Sleep -Seconds 3 }
}
Get-Process -Name mish | Stop-Process -Force
Start-Sleep -Seconds 2
$has = Have
if ($has -ne $want) { throw "after the update the program is version $has, and $want was expected" }
Write-Host "updated from $From to $has, and the program was started again"
