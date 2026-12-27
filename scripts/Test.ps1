param([switch]$Desktop,[switch]$Views,[switch]$Click)
. "$PSScriptRoot\Environment.ps1"
Invoke-VerticeCargo fmt --all --check
Invoke-VerticeCargo clippy --locked --all-targets --target $TargetX64 '--' -D warnings
Invoke-VerticeCargo test --locked --target $TargetX64
if ($Views) {
    Invoke-VerticeCargo test --locked --target $TargetX64 --lib review_views '--' --ignored --nocapture
}
if ($Desktop) {
    Invoke-VerticeCargo test --locked --target $TargetX64 --test windows '--' --ignored --nocapture --test-threads=1
}
if ($Click) {
    $env:VERTICE_CLICK_TEST = '1'
    try {
        Invoke-VerticeCargo test --locked --target $TargetX64 --test windows overlay_transparent '--' --ignored --nocapture
    } finally {
        Remove-Item Env:\VERTICE_CLICK_TEST -ErrorAction SilentlyContinue
    }
}
