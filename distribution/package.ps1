param(
    [string]$PlayerExecutable = (Join-Path $PSScriptRoot '..\target\ui\release\transcribe-player.exe'),
    [string]$OutputDirectory = (Join-Path $PSScriptRoot '..\dist'),
    [string]$DependenciesDirectory = (Join-Path $PSScriptRoot 'cache')
)
$ErrorActionPreference = 'Stop'
$source = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$player = (Resolve-Path -LiteralPath $PlayerExecutable).Path
$package = Join-Path $OutputDirectory 'Studio per Windows'
if (Test-Path -LiteralPath $package) { throw 'Usa una cartella di output vuota per creare il pacchetto.' }
$data = Join-Path $package 'Dati'
$tools = Join-Path $data 'tools'
$licenses = Join-Path $data 'Licenze'
New-Item -ItemType Directory -Force -Path $tools,$licenses,$DependenciesDirectory | Out-Null

function Download-Dependency([string]$Url, [string]$Name, [string]$Hash = '') {
    $target = Join-Path $DependenciesDirectory $Name
    if (!(Test-Path -LiteralPath $target)) {
        $pending = $target + '.download'
        Invoke-WebRequest -Uri $Url -OutFile $pending -UseBasicParsing
        Move-Item -LiteralPath $pending -Destination $target -Force
    }
    if ($Hash -and (Get-FileHash -LiteralPath $target -Algorithm SHA256).Hash -ne $Hash) {
        throw "Checksum non valido per $Name. Controlla il file prima di ricreare il pacchetto."
    }
    return $target
}

$node = Download-Dependency 'https://nodejs.org/dist/v24.15.0/win-x64/node.exe' 'node.exe' '3331E1FFE19874215472217C5E94F5A0C6D8E18C4AC7111D3937AA0AD5E9B4A5'
$youtube = Download-Dependency 'https://github.com/yt-dlp/yt-dlp/releases/download/2026.12.06/yt-dlp.exe' 'yt-dlp.exe' 'AC8ABEF21E2C2A6A341CFF7969B05497AAD40390B22BEB5AB1BD1CDCF8792DF5'
$uv = Join-Path $DependenciesDirectory 'uv.exe'
if (!(Test-Path -LiteralPath $uv)) {
    $archive = Download-Dependency 'https://github.com/astral-sh/uv/releases/download/0.8.22/uv-x86_64-pc-windows-msvc.zip' 'uv.zip'
    $expanded = Join-Path $DependenciesDirectory 'uv-expanded'
    Expand-Archive -LiteralPath $archive -DestinationPath $expanded -Force
    $candidates = @(Get-ChildItem -LiteralPath $expanded -Recurse -Filter uv.exe -File)
    if ($candidates.Count -ne 1) { throw 'Archivio uv non valido.' }
    Copy-Item -LiteralPath $candidates[0].FullName -Destination $uv
}
if ((Get-FileHash -LiteralPath $uv).Hash -ne 'D8D1494355D68435959CD297CECB0FA02A44C7AD60ACAD02EB82135DBBD4FA64') { throw 'Checksum uv non valido.' }
Copy-Item -LiteralPath $node,$youtube -Destination $tools
Copy-Item -LiteralPath $uv -Destination $data
Copy-Item -LiteralPath $player -Destination (Join-Path $data 'transcribe-player.exe')
Copy-Item -LiteralPath (Join-Path $source 'vendor\rubberband\rubberband.dll') -Destination $data

$licenseFiles = @(
    @('https://raw.githubusercontent.com/nodejs/node/v24.15.0/LICENSE','node-LICENSE.txt'),
    @('https://raw.githubusercontent.com/yt-dlp/yt-dlp/2026.12.06/LICENSE','yt-dlp-LICENSE.txt'),
    @('https://raw.githubusercontent.com/yt-dlp/yt-dlp/2026.12.06/THIRD_PARTY_LICENSES.txt','yt-dlp-THIRD-PARTY.txt'),
    @('https://raw.githubusercontent.com/astral-sh/uv/0.8.22/LICENSE-APACHE','uv-LICENSE-APACHE'),
    @('https://raw.githubusercontent.com/astral-sh/uv/0.8.22/LICENSE-MIT','uv-LICENSE-MIT')
)
foreach ($license in $licenseFiles) {
    $file = Download-Dependency $license[0] $license[1]
    Copy-Item -LiteralPath $file -Destination $licenses
}
Copy-Item -LiteralPath (Join-Path $source 'vendor\rubberband\COPYING') -Destination (Join-Path $licenses 'RubberBand-LICENSE.txt')
Copy-Item -LiteralPath (Join-Path $source 'assets\fonts\OFL.txt') -Destination (Join-Path $licenses 'SpaceGrotesk-OFL.txt')

$sources = Join-Path $data 'Sorgenti'
New-Item -ItemType Directory -Force -Path $sources | Out-Null
foreach ($name in @('src','assets','support','vendor')) {
    Copy-Item -LiteralPath (Join-Path $source $name) -Destination $sources -Recurse
}
$distribution = Join-Path $sources 'distribution'
New-Item -ItemType Directory -Path $distribution | Out-Null
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'Studio.cs'),(Join-Path $PSScriptRoot 'package.ps1'),(Join-Path $PSScriptRoot 'LEGGIMI.txt') -Destination $distribution
foreach ($name in @('Cargo.toml','Cargo.lock','build.rs','rust-toolchain.toml','README.md')) {
    Copy-Item -LiteralPath (Join-Path $source $name) -Destination $sources
}
$rubberbandSource = Download-Dependency 'https://github.com/breakfastquay/rubberband/archive/refs/tags/v4.0.0.zip' 'RubberBand-4.0.0.zip'
Copy-Item -LiteralPath $rubberbandSource -Destination $sources
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'LEGGIMI.txt') -Destination $package

$compiler = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
& $compiler /nologo /target:exe /define:SETUP /reference:System.Windows.Forms.dll "/out:$package\1 - Installa Studio.exe" (Join-Path $PSScriptRoot 'Studio.cs')
if ($LASTEXITCODE -ne 0) { throw 'Compilazione installer fallita.' }
& $compiler /nologo /target:winexe /reference:System.Windows.Forms.dll "/out:$package\2 - Avvia Studio.exe" (Join-Path $PSScriptRoot 'Studio.cs')
if ($LASTEXITCODE -ne 0) { throw 'Compilazione launcher fallita.' }
$verify = Start-Process -FilePath (Join-Path $package '1 - Installa Studio.exe') -ArgumentList '--verify-package' -Wait -PassThru -WindowStyle Hidden
if ($verify.ExitCode -ne 0) { throw 'Pacchetto incompleto.' }
$zip = Join-Path $OutputDirectory 'Studio-Windows.zip'
Compress-Archive -LiteralPath $package -DestinationPath $zip -CompressionLevel Optimal
Write-Output $zip
