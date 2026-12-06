# sign-authenticode.ps1 — sign the Windows binaries with Authenticode.
#
# The certificate comes from the CI certificate store (or the cloud
# signing service). It is NEVER a file on the machine: a signing secret on
# a developer's disk is a compromise.
#
# Usage: pwsh -File packaging/windows/signing/sign-authenticode.ps1 <path-to-sign>
param(
    [Parameter(Mandatory = $true)]
    [string]$Path
)

$ErrorActionPreference = 'Stop'

if (-not (Test-Path $Path)) {
    Write-Error "sign-authenticode: no such path: $Path"
    exit 1
}

# The timestamping URL is what makes the signature outlive the certificate.
if (-not $env:TIMESTAMP_URL) {
    Write-Error "sign-authenticode: TIMESTAMP_URL must be set (the CI secret store)"
    exit 1
}

if ($env:WINDOWS_CERT_PATH) {
    # The certificate store: the cert thumbprint or the path to the store
    # selection the CI job configured.
    & signtool sign /fd SHA256 /tr $env:TIMESTAMP_URL /td SHA256 /f $env:WINDOWS_CERT_PATH $Path
} else {
    # The cloud signing service: the CI job configured the service
    # account and signtool uses it.
    & signtool sign /fd SHA256 /tr $env:TIMESTAMP_URL /td SHA256 /fd SHA256 $Path
}

if ($LASTEXITCODE -ne 0) {
    Write-Error "sign-authenticode: signing failed for $Path"
    exit 1
}

# The signature is verified before the artifact is published: an unverified
# binary is not a release.
& signtool verify /pa $Path
if ($LASTEXITCODE -ne 0) {
    Write-Error "sign-authenticode: verification failed for $Path"
    exit 1
}

Write-Output "sign-authenticode: signed and verified $Path"
