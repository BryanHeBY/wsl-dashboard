# SPDX-License-Identifier: GPL-3.0-only
param([Parameter(Mandatory = $true)][string]$Version)

$ErrorActionPreference = 'Stop'
$repo = (Resolve-Path -LiteralPath "$PSScriptRoot/../..").Path
$filename = "WSLDashboard.$Version.Setup.x64.exe"
$installer = Join-Path $repo "build/releases/$filename"
$commit = git -C $repo rev-parse HEAD
if ($LASTEXITCODE -ne 0 -or $commit -ne $env:GITHUB_SHA) { throw 'Checkout does not match workflow SHA' }
if (-not (Test-Path -LiteralPath $installer -PathType Leaf)) { throw "Missing verified installer: $filename" }

# Inno pads the display string; use the exact numeric VS_FIXEDFILEINFO fields.
$resource = (Get-Item -LiteralPath $installer).VersionInfo
$reportedVersion = '{0}.{1}.{2}.{3}' -f $resource.ProductMajorPart, $resource.ProductMinorPart,
    $resource.ProductBuildPart, $resource.ProductPrivatePart
$expectedVersion = ($Version -replace '-.*$', '') + '.0'
if ($reportedVersion -ne $expectedVersion) { throw "Unexpected installer product version: $reportedVersion" }

# Only the public recipient certificate enters CI. The corresponding private
# key remains with the delivery owner; no repository secret is required.
$recipient = $env:PILOT_INSTALLER_RECIPIENT
if (-not $recipient -or $recipient.Length -gt 16384) { throw 'Invalid sealed-delivery recipient' }
$certBytes = [Convert]::FromBase64String($recipient)
$pem = [Text.Encoding]::ASCII.GetString($certBytes)
if ($pem -notmatch '\A-----BEGIN CERTIFICATE-----\r?\n[A-Za-z0-9+/=\r\n]+-----END CERTIFICATE-----\r?\n?\z') {
    throw 'Recipient must be a single PEM-encoded public certificate'
}
$openssl = Join-Path $env:ProgramFiles 'Git/mingw64/bin/openssl.exe'
if (-not (Test-Path -LiteralPath $openssl -PathType Leaf)) { $openssl = (Get-Command openssl.exe).Source }

$stage = Join-Path $env:RUNNER_TEMP 'pilot-installer-delivery'
$null = New-Item -ItemType Directory -Path $stage
$cert = Join-Path $stage 'recipient.pem'
[IO.File]::WriteAllBytes($cert, $certBytes)
$digest = (Get-FileHash -LiteralPath $installer -Algorithm SHA256).Hash.ToLowerInvariant()
$checksum = Join-Path $stage 'SHA256SUMS.txt'
"$digest  $filename" | Set-Content -LiteralPath $checksum -Encoding ascii
$receipt = Join-Path $stage 'BUILD-RECEIPT.json'
[ordered]@{
    repository = $env:GITHUB_REPOSITORY
    commit = $commit
    run_id = $env:GITHUB_RUN_ID
    run_attempt = $env:GITHUB_RUN_ATTEMPT
    version = $Version
    windows_product_version = $reportedVersion
    build_profile = 'release'
    target = 'windows-x64'
    upgrade_baseline = '2b72ae77706b93415ba78a5bdceb81227eef5827'
    upgrade_validation = 'passed'
    filename = $filename
    sha256 = $digest
} | ConvertTo-Json | Set-Content -LiteralPath $receipt -Encoding utf8

$bundle = Join-Path $stage 'installer.zip'
Compress-Archive -LiteralPath @($installer, $checksum, $receipt) -DestinationPath $bundle -CompressionLevel NoCompression
$sealed = Join-Path $env:RUNNER_TEMP 'pilot-installer-sealed.cms'
# CMS AuthEnvelopedData authenticates the archive and wraps its content key
# for the provided RSA recipient only.
& $openssl cms -encrypt -binary -aes-256-gcm -in $bundle -outform DER -out $sealed -recip $cert `
    -keyopt rsa_padding_mode:oaep -keyopt rsa_oaep_md:sha256
if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath $sealed -PathType Leaf)) {
    throw 'Could not encrypt installer for the requested recipient'
}
