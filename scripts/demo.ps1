$ErrorActionPreference = 'Stop'
# The baseline intentionally returns 1. Inspect the code ourselves.
$PSNativeCommandUseErrorActionPreference = $false

function Invoke-ReplayCheck {
    param([string[]] $ReplayArgs, [int] $ExpectedExit, [string] $ExpectedText)
    Write-Host ''
    Write-Host "cargo run --quiet --offline --locked -- $($ReplayArgs -join ' ')"
    $lines = & cargo run --quiet --offline --locked -- @ReplayArgs
    $code = $LASTEXITCODE
    $lines | Write-Host
    if ($code -ne $ExpectedExit -or ($lines -join [Environment]::NewLine) -notmatch $ExpectedText) {
        throw "Unexpected replay result: exit $code, expected $ExpectedExit and $ExpectedText"
    }
}

Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    Invoke-ReplayCheck -ReplayArgs @('replay', '42', 'lost-ack', '--buggy') -ExpectedExit 1 -ExpectedText 'mode=buggy FAIL[\r\n]+expected=2 actual=3 effects=\[2, 1\]'
    Invoke-ReplayCheck -ReplayArgs @('replay', '42', 'lost-ack') -ExpectedExit 0 -ExpectedText 'mode=fixed PASS[\r\n]+expected=2 actual=2 effects=\[1, 1\]'
    Write-Host ''
    Write-Host 'Demo verified: same seed, 3 scans before the fix, 2 after.'
} finally {
    Pop-Location
}
