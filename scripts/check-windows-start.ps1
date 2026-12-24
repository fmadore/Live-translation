#Requires -Version 7
<#
.SYNOPSIS
    Starts a built Windows app and fails unless it comes up.

.DESCRIPTION
    What release.yml asks of the app before it attaches anything: both windows open, the page
    in them loads, the app still runs twenty seconds later, and its problem log
    (src-tauri/src/log_file.rs) stays empty. Then the app is ended.

        pwsh scripts/check-windows-start.ps1 <folder>\live-translation.exe

    For a computer the app has never run on, as a runner is: anywhere else its data folder would
    already hold what this looks for.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)]
    [string]$Exe
)

$ErrorActionPreference = 'Stop'

$config = Get-Content (Join-Path $PSScriptRoot '../src-tauri/tauri.conf.json') -Raw | ConvertFrom-Json
$data = Join-Path $env:LOCALAPPDATA $config.identifier
$log = Join-Path $data 'logs/live-translation.log'
# Made when the page asks which models are here, one of the first things it does: it shows that the
# page loaded and that the core answers it. A window opens without either.
$models = Join-Path $data 'whisper-models'
if (Test-Path -LiteralPath $data) {
    throw "The app has run on this computer before ($data exists), so this cannot tell what a start does."
}

# Every PC runs the sound service. Windows Server, which an x64 runner is, may leave it stopped,
# and the app would rightly log that it cannot follow the devices.
try { Start-Service Audiosrv } catch { Write-Warning "The sound service did not start: $_" }

Add-Type -Namespace StartCheck -Name Desktop -UsingNamespace System.Collections.Generic, System.Text -MemberDefinition @'
private delegate bool Each(IntPtr window, IntPtr data);
[DllImport("user32.dll")]
private static extern bool EnumWindows(Each each, IntPtr data);
[DllImport("user32.dll")]
private static extern bool IsWindowVisible(IntPtr window);
[DllImport("user32.dll")]
private static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
[DllImport("user32.dll", CharSet = CharSet.Unicode, EntryPoint = "GetWindowTextW")]
private static extern int GetWindowText(IntPtr window, StringBuilder text, int size);

/// The titles of the windows a process shows.
public static List<string> Titles(int process)
{
    var titles = new List<string>();
    EnumWindows((window, _) =>
    {
        GetWindowThreadProcessId(window, out uint owner);
        if (owner == process && IsWindowVisible(window))
        {
            var text = new StringBuilder(256);
            GetWindowText(window, text, text.Capacity);
            titles.Add(text.ToString());
        }
        return true;
    }, IntPtr.Zero);
    return titles;
}
'@

$app = Start-Process -FilePath (Resolve-Path -LiteralPath $Exe).Path -PassThru
$null = $app.Handle # Held, or Windows forgets the exit code along with the process.
$problem = $null
try {
    $deadline = (Get-Date).AddMinutes(1)
    do {
        Start-Sleep -Seconds 1
        $open = [StartCheck.Desktop]::Titles($app.Id)
        $missing = @($config.app.windows.title | Where-Object { $_ -notin $open })
        $loaded = Test-Path -LiteralPath $models
        $up = $loaded -and -not $missing
    } until ($up -or $app.HasExited -or (Get-Date) -gt $deadline)

    # For what goes wrong a moment later.
    if ($up) { Start-Sleep -Seconds 20 }

    if ($app.HasExited) { $problem = "It ended by itself, with exit code $($app.ExitCode)." }
    elseif ($missing) { $problem = "It opened no window called $($missing -join ' or ')." }
    elseif (-not $loaded) { $problem = 'Its windows opened, but the page in them never reached the core.' }
}
finally {
    if (-not $app.HasExited) { Stop-Process -Id $app.Id -Force }
}

Write-Output "Windows it showed: $($open -join ', ')"
if (Test-Path -LiteralPath $log) {
    Write-Output '== problem log'
    Get-Content -LiteralPath $log
    $problem ??= 'It logged a problem.'
}
if ($problem) { throw "$(Split-Path -Leaf $Exe) did not start as it should. $problem" }
Write-Output "$(Split-Path -Leaf $Exe) started: both windows, its page, and nothing in its problem log."
