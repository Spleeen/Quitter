# Quitter - compilation Windows x64, licences, dépendances et tests sur un bureau isolé
# Date : 29/12/2026
#requires -Version 7.3
[CmdletBinding()]
param(
    [string] $Outils = (Join-Path $env:SystemDrive 'msys64\ucrt64\bin'),
    [string] $Wix,
    [switch] $VerifierDependances
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$Outils = (Resolve-Path -LiteralPath $Outils).Path
$sdk = Split-Path $Outils -Parent
$project = Split-Path $PSScriptRoot -Parent
$version = [regex]::Match((Get-Content "$PSScriptRoot/CMakeLists.txt" -Raw),
                           'project\(Quitter VERSION (\d+\.\d+\.\d+) ').Groups[1].Value
if (!$version) { throw 'Version absente de CMakeLists.txt' }
$major,$minor,$patch = $version.Split('.')
$dep = Get-Content "$PSScriptRoot/Dependencies.json" -Raw -Encoding utf8 | ConvertFrom-Json
$previousPath = $env:Path
$previousTemp = $env:TEMP
$previousTmp = $env:TMP
$stage = Join-Path $previousTemp ('Quitter-' + [guid]::NewGuid().ToString('N'))
$bin = Join-Path $stage 'out\bin'
$dist = Join-Path $PSScriptRoot 'out\bin'
$build = Join-Path $project 'Build'
$target = Join-Path $build "Quitter $version.msi"

function Invoke-QuitterTool {
    param([string] $Tool, [string[]] $Arguments)
    & $Tool @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$(Split-Path $Tool -Leaf) a renvoyé $LASTEXITCODE" }
}

function Get-QuitterNotices {
    $text = [Text.StringBuilder]::new()
    [void]$text.AppendLine(@"
Quitter $version - Windows x64
Copyright (C) 2026 Nicolas Richard
SPDX-License-Identifier: GPL-3.0-only

The original program, including the bundled Quitter artwork, is licensed
under the GNU General Public License, version 3 only, without warranty to
the extent permitted by law. The complete GPL text is included below.
When distributing this binary, provide access to the corresponding source
and build instructions for the same version under the terms of the GPL.

Le programme original et les illustrations intégrées de Quitter sont
diffusés sous GNU GPL version 3 uniquement, sans garantie dans les limites
prévues par la loi. Le texte complet suit. Pour redistribuer le programme,
fournir le code source correspondant et les instructions de compilation.

Third-party notices / Licences des composants tiers

This application dynamically links to Qt 6 Core, Gui, Widgets and plugins under
the GNU Lesser General Public License version 3. Qt is copyright The Qt Company
Ltd. and other contributors. No warranty. Each third-party component retains
its own terms. Windows is not included. The DLLs are unmodified MSYS2 builds.
The exact source packages with patches and build recipes are linked below.
Keep these sources available at the same time as any binary release.
For each package, unpack the source package and use the included PKGBUILD
in MSYS2 UCRT64. After closing Quitter, replace the relevant DLLs and plugins
with compatible builds in the same relative locations, then restart.
Modifications, reverse engineering for debugging such changes and relinking
are permitted as provided by the relevant licenses. No activation is needed.

Qt et les autres bibliothèques restent sous leurs licences respectives.
Qt est lié dynamiquement sous LGPL version 3. Les sources, les correctifs
et les recettes des paquets MSYS2 sont référencés ci-dessous. Quittez
complètement Quitter pour remplacer les DLL par des versions compatibles,
au même emplacement. Conservez les sources accessibles en cas de diffusion.
This software is based in part on the work of the FreeType Team.
"@)
    $known = [Collections.Generic.HashSet[string]]::new()
    foreach ($item in $dep) {
        [void]$text.AppendLine()
        [void]$text.AppendLine("=== $($item.name) $($item.version) ===")
        [void]$text.AppendLine($item.license)
        [void]$text.AppendLine($item.source)
        foreach ($asset in $item.files) {
            $source = Join-Path $sdk $asset.path
            if ((Get-FileHash -LiteralPath $source -Algorithm SHA256).Hash -ne $asset.sha256) {
                throw "Version différente de $($asset.path). Vérifier le paquet et actualiser les empreintes et les licences avant diffusion."
            }
            $rel = $asset.path -replace '^(bin/|share/qt6/plugins/)', ''
            $file = Join-Path $bin $rel
            [void][IO.Directory]::CreateDirectory((Split-Path $file -Parent))
            Copy-Item -LiteralPath $source -Destination $file
            [void]$text.AppendLine("$rel  $($asset.sha256)")
        }
    }
    foreach ($item in $dep) {
        foreach ($name in $item.notices) {
            if ($name.StartsWith('@')) { $pattern = "$sdk/share/" + $name.Substring(1) }
            else { $pattern = "$sdk/share/licenses/$name" }
            $files = @(Get-ChildItem -Path $pattern -File | Sort-Object Name)
            if (!$files.Count) { throw "Notice absente pour $name" }
            foreach ($file in $files) {
                if ($file.Name -eq 'LicenseRef-Qt-Commercial.txt') { continue }
                if (!$known.Add((Get-FileHash -LiteralPath $file.FullName).Hash)) { continue }
                [void]$text.AppendLine()
                [void]$text.AppendLine("=== $($item.name) / $($file.Name) ===")
                [void]$text.AppendLine([IO.File]::ReadAllText($file.FullName))
            }
        }
    }
    $gpl = [IO.File]::ReadAllText("$sdk/share/licenses/qt6-base/GPL-3.0-only.txt").Trim()
    if ($gpl.Length -lt 34000 -or !$text.ToString().Contains($gpl)) {
        throw 'Texte GPL version 3 absent des notices.'
    }
    [IO.File]::WriteAllText("$bin/ThirdPartyNotices.txt", $text.ToString(), [Text.UTF8Encoding]::new($false))
}

if ($Wix) {
    $Wix = (Resolve-Path -LiteralPath $Wix).Path
    if (Test-Path -LiteralPath $target) { throw "Ce paquet existe déjà. Vérifier la version avant de le remplacer." }
}
if (!$VerifierDependances -and (Get-Process clang++,cl,ninja,cc1plus -ErrorAction SilentlyContinue)) {
    throw 'Une autre compilation est en cours.'
}
try {
    [void][IO.Directory]::CreateDirectory($bin)
    $env:Path = "$Outils;$previousPath"
    $env:TEMP = $env:TMP = $stage
    Write-Host "[1/5] Vérification des $($dep.Count) dépendances et des licences"
    Get-QuitterNotices
    if ($VerifierDependances) { return }
    $qt = Join-Path $sdk 'include\qt6'
    $clang = Join-Path $Outils 'clang++.exe'
    $clangVersion = [regex]::Match((& $clang --version | Out-String),'version (\d+\.\d+\.\d+)').Groups[1].Value
    $defs = @('-DUNICODE','-D_UNICODE','-DNOMINMAX','-DWINVER=0x0A00','-D_WIN32_WINNT=0x0A00',
        '-DQT_WIDGETS_LIB','-DQT_GUI_LIB','-DQT_CORE_LIB','-DQT_NO_DEBUG','-DQT_NEEDS_QMAIN',
        '-DMINGW_HAS_SECURE_API=1','-D_ENABLE_EXTENDED_ALIGNED_STORAGE','-DWIN32','-DWIN64',
        ('-DQUITTER_VERSION="' + $version + '"'),('-DCOMPILER_NAME="Clang ' + $clangVersion + '"'),
        '-DBUILD_TOOL="MSYS2 UCRT64"')
    $flags = @('-std=gnu++20','-O3','-DNDEBUG','-Wall','-Wextra','-Wpedantic',
        "-ffile-prefix-map=$PSScriptRoot=.","-ffile-prefix-map=$stage=.","-ffile-prefix-map=$sdk=msys2",
        "-I$PSScriptRoot/resources","-I$PSScriptRoot/tests",'-isystem',"$qt/QtWidgets",'-isystem',$qt,
        '-isystem',"$qt/QtCore",'-isystem',"$qt/QtGui",'-isystem',"$sdk/share/qt6/mkspecs/win32-g++")
    Write-Host '[2/5] Ressources et compilation C++20'
    Invoke-QuitterTool "$Outils/windres.exe" @('-O','coff',"-DVER_MAJOR=$major","-DVER_MINOR=$minor",
        "-DVER_PATCH=$patch",'-I',"$PSScriptRoot/resources","$PSScriptRoot/resources/icon.rc","$stage/icon.obj")
    Invoke-QuitterTool "$sdk/share/qt6/bin/rcc.exe" @('--name','art',"$PSScriptRoot/resources/Quitter.qrc",'-o',"$stage/art.cpp")
    $objects = @("$stage/icon.obj")
    foreach ($unit in 'theme','windows','names','panel','dialogs','main','art') {
        Write-Host "      $unit.cpp"
        $src = if ($unit -eq 'art') { "$stage/art.cpp" } else { "$PSScriptRoot/src/$unit.cpp" }
        $obj = "$stage/$unit.obj"
        Invoke-QuitterTool $clang ($defs + $flags + @('-c',$src,'-o',$obj))
        $objects += $obj
    }
    Write-Host '[3/5] Édition de liens et vérification des fichiers'
    Invoke-QuitterTool $clang ($objects + @('-O3','-s','-mwindows','-Wl,--dynamicbase,--high-entropy-va,--nxcompat',
        '-o',"$bin/Quitter.exe",'-lQt6Widgets','-lQt6Gui','-lQt6Core','-lmingw32','-lQt6EntryPoint',
        '-lshell32','-lole32','-luuid','-lpropsys','-ldwmapi','-lpsapi','-lversion','-lmpr','-luserenv',
        '-ld3d11','-ldxgi','-ldxguid','-ld3d12','-lkernel32','-luser32','-lgdi32','-lwinspool',
        '-loleaut32','-lcomdlg32','-ladvapi32'))
    if ((Get-Item "$bin/Quitter.exe").VersionInfo.ProductVersion -ne $version) { throw 'Version incohérente' }
    Write-Host '[4/5] Tests Windows sur bureau privé'
    Invoke-QuitterTool $clang @('-std=c++20','-municode','-O2','-s','-static',"$PSScriptRoot/tests/desktop.cpp",'-o',"$stage/desktop-test.exe")
    $env:Path = "$env:SystemRoot\System32;$env:SystemRoot"
    Invoke-QuitterTool "$stage/desktop-test.exe" @("$bin/Quitter.exe")
    $env:Path = "$Outils;$previousPath"
    Write-Host '[5/5] Publication des fichiers vérifiés'
    if ($Wix) {
        [void][IO.Directory]::CreateDirectory("$stage/resources")
        Copy-Item "$PSScriptRoot/resources/Quitter.ico" -Destination "$stage/resources"
        Copy-Item "$PSScriptRoot/Quitter.wxs" -Destination $stage
        Push-Location $stage
        try {
            Invoke-QuitterTool $Wix @('build','Quitter.wxs','-arch','x64','-d',"Version=$version",
                '-out',"$stage/Quitter $version.msi",'-pdbtype','none')
        } finally { Pop-Location }
        [void][IO.Directory]::CreateDirectory($build)
        Copy-Item -LiteralPath "$stage/Quitter $version.msi" -Destination $target
        Write-Host $target
    }
    [void][IO.Directory]::CreateDirectory($dist)
    Copy-Item -Path "$bin/*" -Destination $dist -Recurse -Force
    Write-Host "$dist\Quitter.exe"
} finally {
    $env:Path = $previousPath
    $env:TEMP = $previousTemp
    $env:TMP = $previousTmp
    if (Test-Path -LiteralPath $stage) {
        $path = (Resolve-Path -LiteralPath $stage).Path
        if ((Split-Path $path -Parent) -ne $previousTemp.TrimEnd('\') -or
            (Split-Path $path -Leaf) -notmatch '^Quitter-[a-f0-9]{32}$' -or
            ((Get-Item -LiteralPath $path).Attributes -band [IO.FileAttributes]::ReparsePoint)) {
            throw 'Dossier de compilation inattendu'
        }
        Remove-Item -LiteralPath $path -Recurse -Force
        if (Test-Path -LiteralPath $path) { throw 'Nettoyage incomplet' }
    }
}
