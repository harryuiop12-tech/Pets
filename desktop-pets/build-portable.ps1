[CmdletBinding()]
param(
    [switch]$SkipChecks
)

$ErrorActionPreference = 'Stop'

$ProjectRoot = [IO.Path]::GetFullPath($PSScriptRoot)
$RepositoryRoot = [IO.Path]::GetFullPath((Join-Path $ProjectRoot '..'))
$Manifest = Join-Path $ProjectRoot 'Cargo.toml'
$OutputRoot = [IO.Path]::GetFullPath((Join-Path $RepositoryRoot 'Executar fora do Códex'))
$ExpectedPrefix = $RepositoryRoot.TrimEnd('\') + '\'
$ChecksumManifest = Join-Path $RepositoryRoot 'CHECKSUMS-SHA256.txt'

if (-not $OutputRoot.StartsWith($ExpectedPrefix, [StringComparison]::OrdinalIgnoreCase)) {
    throw "O destino de empacotamento saiu do repositório: $OutputRoot"
}

$Cargo = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
if (-not (Test-Path -LiteralPath $Cargo)) {
    throw "Cargo não encontrado em $Cargo"
}

$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA 'DesktopPetsBuild'

function Initialize-MsvcEnvironment {
    if (Get-Command 'link.exe' -ErrorAction SilentlyContinue) {
        return
    }

    $VsBase = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\2022'
    $MsvcRoot = Get-ChildItem -LiteralPath $VsBase -Directory -ErrorAction Stop |
        ForEach-Object { Join-Path $_.FullName 'VC\Tools\MSVC' } |
        Where-Object { Test-Path -LiteralPath $_ } |
        ForEach-Object {
            Get-ChildItem -LiteralPath $_ -Directory |
                Sort-Object Name -Descending |
                Select-Object -First 1
        } |
        Select-Object -First 1

    $SdkRoot = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10'
    $SdkVersion = Get-ChildItem -LiteralPath (Join-Path $SdkRoot 'Lib') -Directory |
        Where-Object {
            (Test-Path -LiteralPath (Join-Path $_.FullName 'ucrt\x64')) -and
            (Test-Path -LiteralPath (Join-Path $_.FullName 'um\x64'))
        } |
        Sort-Object Name -Descending |
        Select-Object -First 1

    if (-not $MsvcRoot -or -not $SdkVersion) {
        throw 'Ferramentas C++ MSVC ou Windows SDK não foram encontradas para gerar os executáveis.'
    }

    $env:PATH = "$(Join-Path $MsvcRoot.FullName 'bin\Hostx64\x64');$env:PATH"
    $env:LIB = @(
        (Join-Path $MsvcRoot.FullName 'lib\x64')
        (Join-Path $SdkVersion.FullName 'ucrt\x64')
        (Join-Path $SdkVersion.FullName 'um\x64')
    ) -join ';'
}

function Invoke-Cargo {
    param([Parameter(ValueFromRemainingArguments = $true)][string[]]$Arguments)

    & $Cargo @Arguments
    if ($LASTEXITCODE -ne 0) {
        throw "Cargo falhou com código $LASTEXITCODE`: cargo $($Arguments -join ' ')"
    }
}

function New-PortableZip {
    param(
        [Parameter(Mandatory)][string]$Source,
        [Parameter(Mandatory)][string]$Destination,
        [Parameter(Mandatory)][string]$RootName
    )

    $ResolvedSource = [IO.Path]::GetFullPath($Source)
    if (-not $ResolvedSource.StartsWith($ExpectedPrefix, [StringComparison]::OrdinalIgnoreCase)) {
        throw "Recusa em zipar origem fora do repositório: $ResolvedSource"
    }
    if (Test-Path -LiteralPath $Destination) {
        Remove-Item -LiteralPath $Destination -Force
    }

    $TemporaryRoot = Join-Path $env:TEMP ("DesktopPetsZip-" + [guid]::NewGuid().ToString('N'))
    try {
        $WrappedRoot = Join-Path $TemporaryRoot $RootName
        New-Item -ItemType Directory -Path $WrappedRoot -Force | Out-Null
        Copy-Item -Path (Join-Path $ResolvedSource '*') -Destination $WrappedRoot -Recurse -Force
        Compress-Archive -LiteralPath $WrappedRoot -DestinationPath $Destination -CompressionLevel Optimal -Force
    } finally {
        if (Test-Path -LiteralPath $TemporaryRoot) {
            Remove-Item -LiteralPath $TemporaryRoot -Recurse -Force
        }
    }
}

function Update-PortableChecksums {
    $ExistingRows = @()
    if (Test-Path -LiteralPath $ChecksumManifest) {
        $ExistingRows = Get-Content -LiteralPath $ChecksumManifest |
            Where-Object { $_ -match '^\| `' -and $_ -notmatch 'DesktopPets-(Normal|Micro|Nano|Pico|Auxiliar-Todos-os-Pets)\.zip' }
    }

    $PortableArtifacts = @(
        'DesktopPets-Normal.zip',
        'DesktopPets-Micro.zip',
        'DesktopPets-Nano.zip',
        'DesktopPets-Pico.zip',
        'DesktopPets-Auxiliar-Todos-os-Pets.zip'
    )

    $Rows = @(
        '# Checksums SHA-256',
        '',
        'Use este arquivo para conferir se o download veio completo.',
        '',
        '| Arquivo | Tamanho | SHA-256 |',
        '| --- | ---: | --- |'
    )
    $Rows += $ExistingRows

    foreach ($Artifact in $PortableArtifacts) {
        $Path = Join-Path $RepositoryRoot $Artifact
        if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) {
            throw "Artefato ausente para checksum: $Path"
        }
        $Hash = (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
        $Size = (Get-Item -LiteralPath $Path).Length
        $Rows += "| ``$Artifact`` | $Size bytes | ``$Hash`` |"
    }

    $NormalizedRows = $Rows | ForEach-Object { $_.TrimEnd() }
    $Utf8NoBom = New-Object System.Text.UTF8Encoding($false)
    [IO.File]::WriteAllText($ChecksumManifest, (($NormalizedRows -join "`n") + "`n"), $Utf8NoBom)
}

Initialize-MsvcEnvironment

Invoke-Cargo build --manifest-path $Manifest --release --bins

if (Test-Path -LiteralPath $OutputRoot) {
    $ResolvedOutput = [IO.Path]::GetFullPath((Resolve-Path -LiteralPath $OutputRoot).Path)
    if (-not $ResolvedOutput.StartsWith($ExpectedPrefix, [StringComparison]::OrdinalIgnoreCase)) {
        throw "Recusa em remover destino inesperado: $ResolvedOutput"
    }
    Remove-Item -LiteralPath $ResolvedOutput -Recurse -Force
}
New-Item -ItemType Directory -Path $OutputRoot | Out-Null

$Readme = Join-Path $ProjectRoot 'package-assets\LEIA-ME.txt'
$Differences = Join-Path $ProjectRoot 'package-assets\DIFERENCAS-ENTRE-EDICOES.txt'
$HelperReadme = Join-Path $ProjectRoot 'package-assets\LEIA-ME-AUXILIAR.txt'
$RainbowSource = Join-Path $RepositoryRoot 'pets\rainbow-hope'
$NormalAtlas = Join-Path $RainbowSource 'spritesheet.webp'
$MicroAtlas = Join-Path $ProjectRoot 'package-assets\light-atlases\micro.webp'
$NanoAtlas = Join-Path $ProjectRoot 'package-assets\light-atlases\nano.webp'
$PicoAtlas = Join-Path $ProjectRoot 'package-assets\light-atlases\pico.webp'
$IconRoot = Join-Path $ProjectRoot 'package-assets\icons'
$NormalIcon = Join-Path $IconRoot 'desktop-pets-normal.ico'
$MicroIcon = Join-Path $IconRoot 'desktop-pets-micro.ico'
$NanoIcon = Join-Path $IconRoot 'desktop-pets-nano.ico'
$PicoIcon = Join-Path $IconRoot 'desktop-pets-pico.ico'

foreach ($Required in @(
    $Readme,
    $Differences,
    $HelperReadme,
    (Join-Path $RainbowSource 'pet.json'),
    $NormalAtlas,
    $MicroAtlas,
    $NanoAtlas,
    $PicoAtlas,
    $NormalIcon,
    $MicroIcon,
    $NanoIcon,
    $PicoIcon
)) {
    if (-not (Test-Path -LiteralPath $Required -PathType Leaf)) {
        throw "Arquivo obrigatório ausente: $Required"
    }
}

Copy-Item -LiteralPath $Readme -Destination (Join-Path $OutputRoot 'LEIA-ME.txt')
Copy-Item -LiteralPath $Differences -Destination (Join-Path $OutputRoot 'DIFERENCAS-ENTRE-EDICOES.txt')

$Packages = @(
    @{ Relative = 'Normal';       Executable = 'DesktopPets.exe';      Atlas = $NormalAtlas; Icon = $NormalIcon },
    @{ Relative = 'Leves\Micro'; Executable = 'DesktopPetsMicro.exe'; Atlas = $MicroAtlas; Icon = $MicroIcon },
    @{ Relative = 'Leves\Nano';  Executable = 'DesktopPetsNano.exe';  Atlas = $NanoAtlas; Icon = $NanoIcon },
    @{ Relative = 'Leves\Pico';  Executable = 'DesktopPetsPico.exe';  Atlas = $PicoAtlas; Icon = $PicoIcon }
)

$DefaultConfig = @'
{
  "schemaVersion": 1,
  "startup": "none",
  "startupShortcutName": "DesktopPets.lnk",
  "instances": [
    {
      "id": "00000000-0000-0000-0000-000000000001",
      "petId": "rainbow-hope",
      "sizePercent": 100,
      "position": { "x": 80, "y": 80 },
      "movement": "fixed",
      "semiFixed": { "a": null, "b": null }
    }
  ],
  "lastActive": "00000000-0000-0000-0000-000000000001"
}
'@

foreach ($Package in $Packages) {
    $PackageRoot = Join-Path $OutputRoot $Package.Relative
    $PetRoot = Join-Path $PackageRoot 'pets\rainbow-hope'
    New-Item -ItemType Directory -Path $PetRoot -Force | Out-Null

    $BuiltExecutable = Join-Path $env:CARGO_TARGET_DIR "release\$($Package.Executable)"
    if (-not (Test-Path -LiteralPath $BuiltExecutable -PathType Leaf)) {
        throw "Executável de release ausente: $BuiltExecutable"
    }

    Copy-Item -LiteralPath $BuiltExecutable -Destination (Join-Path $PackageRoot $Package.Executable)
    Copy-Item -LiteralPath $Readme -Destination (Join-Path $PackageRoot 'LEIA-ME.txt')
    Copy-Item -LiteralPath $Differences -Destination (Join-Path $PackageRoot 'DIFERENCAS-ENTRE-EDICOES.txt')
    Copy-Item -LiteralPath $Package.Icon -Destination (Join-Path $PackageRoot 'DesktopPets.ico')
    Copy-Item -LiteralPath (Join-Path $RainbowSource 'pet.json') -Destination (Join-Path $PetRoot 'pet.json')
    Copy-Item -LiteralPath $Package.Atlas -Destination (Join-Path $PetRoot 'spritesheet.webp')
    Set-Content -LiteralPath (Join-Path $PackageRoot 'config.json') -Value $DefaultConfig -Encoding utf8
}

$IntegrityExecutable = Join-Path $env:CARGO_TARGET_DIR 'release\VerificarIntegridadePets.exe'
if (-not (Test-Path -LiteralPath $IntegrityExecutable -PathType Leaf)) {
    throw "Executável do verificador de integridade ausente: $IntegrityExecutable"
}
foreach ($Package in $Packages) {
    Copy-Item -LiteralPath $IntegrityExecutable -Destination (Join-Path $OutputRoot $Package.Relative 'VerificarIntegridadePets.exe')
}

$ConfiguratorExecutable = Join-Path $env:CARGO_TARGET_DIR 'release\ConfigurarDesktopPets.exe'
if (-not (Test-Path -LiteralPath $ConfiguratorExecutable -PathType Leaf)) {
    throw "Executável do configurador ausente: $ConfiguratorExecutable"
}
foreach ($Package in $Packages) {
    Copy-Item -LiteralPath $ConfiguratorExecutable -Destination (Join-Path $OutputRoot $Package.Relative 'ConfigurarDesktopPets.exe')
}

$HelperExecutable = Join-Path $env:CARGO_TARGET_DIR 'release\AdicionarTodosOsPets.exe'
if (-not (Test-Path -LiteralPath $HelperExecutable -PathType Leaf)) {
    throw "Executável do auxiliar ausente: $HelperExecutable"
}

Copy-Item -LiteralPath $HelperExecutable -Destination (Join-Path $OutputRoot 'Normal\AdicionarTodosOsPets.exe')

$OptionalHelperRoot = Join-Path $OutputRoot 'Leves\Auxiliar opcional - Todos os Pets'
New-Item -ItemType Directory -Path $OptionalHelperRoot -Force | Out-Null
Copy-Item -LiteralPath $HelperExecutable -Destination (Join-Path $OptionalHelperRoot 'AdicionarTodosOsPets.exe')
Copy-Item -LiteralPath $HelperReadme -Destination (Join-Path $OptionalHelperRoot 'LEIA-ME-AUXILIAR.txt')

New-PortableZip -Source (Join-Path $OutputRoot 'Normal') -Destination (Join-Path $RepositoryRoot 'DesktopPets-Normal.zip') -RootName 'Normal'
New-PortableZip -Source (Join-Path $OutputRoot 'Leves\Micro') -Destination (Join-Path $RepositoryRoot 'DesktopPets-Micro.zip') -RootName 'Micro'
New-PortableZip -Source (Join-Path $OutputRoot 'Leves\Nano') -Destination (Join-Path $RepositoryRoot 'DesktopPets-Nano.zip') -RootName 'Nano'
New-PortableZip -Source (Join-Path $OutputRoot 'Leves\Pico') -Destination (Join-Path $RepositoryRoot 'DesktopPets-Pico.zip') -RootName 'Pico'
New-PortableZip -Source $OptionalHelperRoot -Destination (Join-Path $RepositoryRoot 'DesktopPets-Auxiliar-Todos-os-Pets.zip') -RootName 'Auxiliar opcional - Todos os Pets'
Update-PortableChecksums

if (-not $SkipChecks) {
    Invoke-Cargo fmt --manifest-path $Manifest --check
    & $Cargo clippy --manifest-path $Manifest --all-targets -- -D warnings
    if ($LASTEXITCODE -ne 0) {
        throw "Clippy falhou com código $LASTEXITCODE."
    }
    Invoke-Cargo test --manifest-path $Manifest
}

Write-Host "Pacotes portáteis gerados em: $OutputRoot"
