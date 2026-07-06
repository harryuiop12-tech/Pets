[CmdletBinding()]
param(
    [string]$CertificateThumbprint,
    [string]$CertificatePath,
    [string]$CertificatePassword,
    [string]$TimestampServer = 'http://timestamp.digicert.com',
    [switch]$WhatIf
)

$ErrorActionPreference = 'Stop'

$ProjectRoot = [IO.Path]::GetFullPath($PSScriptRoot)
$RepositoryRoot = [IO.Path]::GetFullPath((Join-Path $ProjectRoot '..'))
$PortableRoot = Join-Path $RepositoryRoot 'Executar fora do Códex'
$ExpectedPrefix = $RepositoryRoot.TrimEnd('\') + '\'

if (-not $CertificateThumbprint -and -not $CertificatePath) {
    throw 'Informe -CertificateThumbprint ou -CertificatePath para assinar. Sem certificado, os executáveis continuam sem assinatura digital.'
}

$SignTool = Get-Command 'signtool.exe' -ErrorAction SilentlyContinue
if (-not $SignTool) {
    throw 'signtool.exe não foi encontrado. Instale o Windows SDK com a ferramenta de assinatura.'
}

$Artifacts = @()
if (Test-Path -LiteralPath $PortableRoot) {
    $Artifacts += Get-ChildItem -LiteralPath $PortableRoot -Recurse -File -Filter '*.exe'
}

if (-not $Artifacts) {
    throw 'Nenhum .exe portátil foi encontrado para assinar. Gere os pacotes primeiro com build-portable.ps1.'
}

foreach ($Artifact in $Artifacts) {
    $Resolved = [IO.Path]::GetFullPath($Artifact.FullName)
    if (-not $Resolved.StartsWith($ExpectedPrefix, [StringComparison]::OrdinalIgnoreCase)) {
        throw "Recusa em assinar arquivo fora do repositório: $Resolved"
    }

    $Arguments = @('sign', '/fd', 'SHA256', '/tr', $TimestampServer, '/td', 'SHA256')
    if ($CertificateThumbprint) {
        $Arguments += @('/sha1', $CertificateThumbprint)
    } else {
        $Arguments += @('/f', $CertificatePath)
        if ($CertificatePassword) {
            $Arguments += @('/p', $CertificatePassword)
        }
    }
    $Arguments += $Resolved

    if ($WhatIf) {
        Write-Host "Assinaria: $Resolved"
        continue
    }

    & $SignTool.Source @Arguments
    if ($LASTEXITCODE -ne 0) {
        throw "Falha ao assinar: $Resolved"
    }
}

Write-Host "Assinatura concluída para $($Artifacts.Count) executável(is). Use CHECKSUMS-SHA256.txt para conferir os ZIPs."
