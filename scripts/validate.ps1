$ErrorActionPreference = 'Stop'
Push-Location (Join-Path $PSScriptRoot '..')
$results = @()
$timer = [System.Diagnostics.Stopwatch]::StartNew()
$labs = @(Import-Csv FEATURE_MATRIX.csv)
$total = $labs.Count + 5
Remove-Item validation-summary.csv -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force validation-logs | Out-Null
function Check($name, $arguments) {
    $index = $script:results.Count + 1
    Write-Host ("[{0}/{1}] {2} ({3:P0})" -f $index, $total, $name, ($index / $total))
    # Invoke Cargo synchronously; tolerate PowerShell 5.1 native stderr records.
    $log = Join-Path (Join-Path (Get-Location).Path 'validation-logs') "$name.log"
    $cargo = (Get-Command cargo.exe -CommandType Application).Source
    # All arguments originate from the fixed commands or checked lab identifiers.
    foreach ($arg in $arguments) {
        if ($arg -notmatch '^[a-zA-Z0-9_-]+$') { throw "Unexpected Cargo argument: $arg" }
    }
    $command = '"' + $cargo + '" ' + ($arguments -join ' ') + ' > "' + $log + '" 2>&1'
    & $env:ComSpec /d /s /c ('"' + $command + '"')
    $code = $LASTEXITCODE
    Get-Content -LiteralPath $log | Out-Host
    $status = if ($code -eq 0) { "PASS" } else { "FAIL" }
    Write-Host ("  {0} (exit {1}); elapsed {2}" -f $status, $code, $timer.Elapsed.ToString("hh\:mm\:ss"))
    $script:results += [pscustomobject]@{ Check = $name; ExitCode = $code; Passed = ($code -eq 0) }
}
try {
    Check 'format' @('fmt','--all','--','--check')
    Check 'build' @('build','--workspace','--all-targets')
    Check 'clippy' @('clippy','--workspace','--all-targets','--','-D','warnings')
    Check 'tests' @('test','--workspace','--all-targets')
    Check 'doctests' @('test','--workspace','--doc')
    foreach ($lab in $labs) {
        Check $lab.id @('run','--quiet','-p',('rust' + $lab.edition),'--example',$lab.lab)
    }
    $results | Export-Csv -NoTypeInformation validation-summary.csv
    $results | Group-Object Passed | Format-Table Count, Name -AutoSize
    if ($results | Where-Object { -not $_.Passed }) { throw 'Validation failed; see validation-summary.csv' }
} finally { Pop-Location }
