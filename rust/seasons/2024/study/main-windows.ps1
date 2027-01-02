# powershell -ExecutionPolicy Bypass -File main-windows.ps1 RUNS GAMES THREADS "F3 H4 ..."
# As main.sh, for Windows: detached from the calling session, below-normal priority. The same command resumes stopped runs; running ones are left alone.
param($Runs, $Games, $Threads, $Names, $Exe = 'C:\Users\consp\.t3\worktrees\command-search\keep\trial8.exe')
Get-ChildItem env:TRIAL_* | Remove-Item
foreach ($l in Get-Content (Join-Path $PSScriptRoot '..\worlds\likely.env')) {
    if ($l -match '^export (TRIAL_\w+)=(.*)$') { Set-Item "env:$($Matches[1])" $Matches[2] }
}
$env:RAYON_NUM_THREADS = $Threads
New-Item -ItemType Directory -Force $Runs | Out-Null
$on = Get-CimInstance Win32_Process -Filter "Name='$(Split-Path $Exe -Leaf)'" | ForEach-Object CommandLine
foreach ($r in $Names.Split(' ')) {
    if ($on -match "$r`"?\s*$") { "$r runs already"; continue }
    $s = [int]$r.Substring(1)
    $stamp = Get-Date -Format 'MMdd-HHmmss'
    $p = Start-Process $Exe -WindowStyle Hidden -PassThru -RedirectStandardOutput "$Runs/$r.$stamp.txt" -RedirectStandardError "$Runs/$r.$stamp.err" `
        -ArgumentList 'search', $r.Substring(0, 1), $s, (660000 + 3000 * ($s - 1)), $Games, 40, 60, 2000, "$Runs/$r"
    $p.PriorityClass = 'BelowNormal'
    "$r pid $($p.Id)"
}
