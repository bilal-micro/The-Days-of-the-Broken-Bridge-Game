#!/usr/bin/env python3
"""Package release artifacts for Days of the Broken Bridge (Linux AppImage, Windows EXE/Setup, Android APK)."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import stat
import subprocess
import sys
import tomllib
import zipfile
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
DIST_RELEASE = ROOT / "dist" / "release"
BUILD_TMP = DIST_RELEASE / "_build"
HOST_PACKAGE = "days-of-the-broken-bridge-host"
BIN_NAME = "days-of-the-broken-bridge"
ICON_SOURCE = ROOT / "android" / "app" / "src" / "main" / "res" / "mipmap-xxhdpi" / "ic_launcher.png"
TAURI_CACHE = Path.home() / ".cache" / "tauri"
LINUXDEPLOY = TAURI_CACHE / "linuxdeploy-x86_64.AppImage"
ANDROID_SDK = Path.home() / "Android" / "Sdk"
REQUIRED_NDK = "28.2.13676358"
EXCLUDED_EXTS = {".png", ".ttf", ".otf"}


def load_manifest() -> tuple[str, str, str]:
    data = tomllib.loads((ROOT / "mindpalace.toml").read_text(encoding="utf-8"))
    name = data["project"]["name"]
    version = data["game"]["version"]
    app_id = data["game"]["id"]
    return name, version, app_id


def slug_title(name: str) -> str:
    return name.replace(" ", "_")


def run(cmd: list[str], *, env: dict[str, str] | None = None, cwd: Path = ROOT) -> subprocess.CompletedProcess[str]:
    print(f"+ {' '.join(cmd)}", flush=True)
    return subprocess.run(cmd, cwd=cwd, env=env, check=True, text=True)


def generate_icons(out_dir: Path) -> tuple[Path, Path]:
    if not ICON_SOURCE.is_file():
        raise FileNotFoundError(f"Icon source not found: {ICON_SOURCE}")
    out_dir.mkdir(parents=True, exist_ok=True)
    img = Image.open(ICON_SOURCE).convert("RGBA")
    png_path = out_dir / f"{BIN_NAME}.png"
    ico_path = out_dir / f"{BIN_NAME}.ico"
    img.resize((256, 256), Image.Resampling.LANCZOS).save(png_path, format="PNG")
    img.save(ico_path, format="ICO", sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
    return png_path, ico_path


def stage_runtime_assets(dest: Path) -> None:
    if dest.exists():
        shutil.rmtree(dest)
    dest.mkdir(parents=True, exist_ok=True)

    for rel in (
        "mindpalace.toml",
        "mp_host.json",
        "main.scene.json",
        "main_desktop.scene.json",
    ):
        if (ROOT / rel).is_file():
            shutil.copy2(ROOT / rel, dest / rel)

    scenes_dest = dest / "scenes"
    scenes_dest.mkdir(parents=True, exist_ok=True)
    for scene_file in (ROOT / "scenes").rglob("*.json"):
        rel = scene_file.relative_to(ROOT / "scenes")
        target = scenes_dest / rel
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(scene_file, target)

    for subdir in ("atlases", "fonts", "shaders"):
        src_dir = ROOT / "assets" / subdir
        if not src_dir.is_dir():
            continue
        for item in src_dir.rglob("*"):
            if not item.is_file():
                continue
            if item.suffix.lower() in EXCLUDED_EXTS or item.name.endswith(".frames.json"):
                continue
            target = dest / "assets" / subdir / item.relative_to(src_dir)
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(item, target)

    credits = ROOT / "assets" / "CREDITS.md"
    if credits.is_file():
        shutil.copy2(credits, dest / "assets" / "CREDITS.md")


def make_executable(path: Path) -> None:
    mode = path.stat().st_mode
    path.chmod(mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)


def build_linux(name: str, version: str, app_id: str, icon_png: Path) -> Path:
    if not LINUXDEPLOY.is_file():
        raise FileNotFoundError(f"linuxdeploy not found at {LINUXDEPLOY}")

    run(["cargo", "build", "--release", "-p", HOST_PACKAGE])
    bin_src = ROOT / "target" / "release" / BIN_NAME
    if not bin_src.is_file():
        raise FileNotFoundError(f"Linux release binary missing: {bin_src}")

    appdir = BUILD_TMP / "AppDir"
    if appdir.exists():
        shutil.rmtree(appdir)
    (appdir / "usr" / "bin").mkdir(parents=True, exist_ok=True)
    data_dir = appdir / "usr" / "share" / BIN_NAME
    stage_runtime_assets(data_dir)

    bin_dst = appdir / "usr" / "bin" / BIN_NAME
    shutil.copy2(bin_src, bin_dst)
    make_executable(bin_dst)

    desktop_dir = appdir / "usr" / "share" / "applications"
    icon_dir = appdir / "usr" / "share" / "icons" / "hicolor" / "256x256" / "apps"
    desktop_dir.mkdir(parents=True, exist_ok=True)
    icon_dir.mkdir(parents=True, exist_ok=True)

    desktop_text = (
        "[Desktop Entry]\n"
        "Type=Application\n"
        f"Name={name}\n"
        f"Comment={name} (MindPalace)\n"
        f"Exec={BIN_NAME}\n"
        f"Icon={BIN_NAME}\n"
        "Categories=Game;\n"
        "Terminal=false\n"
        f"StartupWMClass={BIN_NAME}\n"
        f"X-AppImage-Version={version}\n"
    )
    desktop_path = desktop_dir / f"{app_id}.desktop"
    desktop_path.write_text(desktop_text, encoding="utf-8")
    shutil.copy2(icon_png, icon_dir / f"{BIN_NAME}.png")

    apprun = BUILD_TMP / "AppRun"
    apprun.write_text(
        "#!/usr/bin/env bash\n"
        "set -euo pipefail\n"
        'APPDIR="$(dirname "$(readlink -f "$0")")"\n'
        'export LD_LIBRARY_PATH="${APPDIR}/usr/lib${LD_LIBRARY_PATH:+:${LD_LIBRARY_PATH}}"\n'
        f'GAME_DIR="${{APPDIR}}/usr/share/{BIN_NAME}"\n'
        'cd "${GAME_DIR}"\n'
        'case "${1:-}" in\n'
        "  sim|snap|preview|fuzz|playtest|verify-levels)\n"
        f'    exec "${{APPDIR}}/usr/bin/{BIN_NAME}" "$@"\n'
        "    ;;\n"
        '  "")\n'
        f'    exec "${{APPDIR}}/usr/bin/{BIN_NAME}" preview --path "${{GAME_DIR}}"\n'
        "    ;;\n"
        "  *)\n"
        f'    exec "${{APPDIR}}/usr/bin/{BIN_NAME}" preview --path "${{GAME_DIR}}" "$@"\n'
        "    ;;\n"
        "esac\n",
        encoding="utf-8",
    )
    make_executable(apprun)

    out_appimage = DIST_RELEASE / f"{slug_title(name)}-{version}-x86_64.AppImage"
    if out_appimage.exists():
        out_appimage.unlink()

    env = os.environ.copy()
    env["APPIMAGE_EXTRACT_AND_RUN"] = "1"
    env["NO_STRIP"] = "1"
    env["LDAI_OUTPUT"] = str(out_appimage)
    env["LD_LIBRARY_PATH"] = f"{TAURI_CACHE}:{env.get('LD_LIBRARY_PATH', '')}".rstrip(":")
    # Keep linuxdeploy's bundled appimage plugin discoverable.
    env["PATH"] = f"{TAURI_CACHE}:{env.get('PATH', '')}"

    run(
        [
            str(LINUXDEPLOY),
            "--appdir",
            str(appdir),
            "--executable",
            str(bin_dst),
            "--desktop-file",
            str(desktop_path),
            "--icon-file",
            str(icon_png),
            "--custom-apprun",
            str(apprun),
            "--output",
            "appimage",
        ],
        env=env,
        cwd=DIST_RELEASE,
    )
    if not out_appimage.is_file():
        raise FileNotFoundError(f"Expected AppImage not produced: {out_appimage}")
    make_executable(out_appimage)
    return out_appimage


def write_nsis_script(nsi_path: Path, name: str, version: str, stage_dir: Path, icon_ico: Path, out_exe: Path) -> None:
    safe_name = name.replace('"', "")
    script = f"""!include "MUI2.nsh"

Name "{safe_name} {version}"
OutFile "{out_exe}"
InstallDir "$LOCALAPPDATA\\Programs\\{slug_title(name)}"
InstallDirRegKey HKCU "Software\\{slug_title(name)}" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma

!define MUI_ICON "{icon_ico}"
!define MUI_UNICON "{icon_ico}"
!define MUI_ABORTWARNING

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\\{BIN_NAME}.exe"
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Section "Install"
  SetOutPath "$INSTDIR"
  File /r "{stage_dir}\\*.*"
  WriteUninstaller "$INSTDIR\\Uninstall.exe"
  WriteRegStr HKCU "Software\\{slug_title(name)}" "InstallDir" "$INSTDIR"
  CreateDirectory "$SMPROGRAMS\\{safe_name}"
  CreateShortCut "$SMPROGRAMS\\{safe_name}\\{safe_name}.lnk" "$INSTDIR\\{BIN_NAME}.exe" "" "$INSTDIR\\{BIN_NAME}.ico"
  CreateShortCut "$SMPROGRAMS\\{safe_name}\\Uninstall.lnk" "$INSTDIR\\Uninstall.exe"
  CreateShortCut "$DESKTOP\\{safe_name}.lnk" "$INSTDIR\\{BIN_NAME}.exe" "" "$INSTDIR\\{BIN_NAME}.ico"
SectionEnd

Section "Uninstall"
  Delete "$DESKTOP\\{safe_name}.lnk"
  RMDir /r "$SMPROGRAMS\\{safe_name}"
  RMDir /r "$INSTDIR"
  DeleteRegKey HKCU "Software\\{slug_title(name)}"
SectionEnd
"""
    nsi_path.write_text(script, encoding="utf-8")


def build_windows(name: str, version: str, icon_ico: Path) -> tuple[Path, Path]:
    env = os.environ.copy()
    # Prevent Linux ALSA pkg-config paths from leaking into Windows cross-compilation.
    for key in ("PKG_CONFIG_PATH", "PKG_CONFIG_SYSROOT_DIR", "LIBRARY_PATH"):
        env.pop(key, None)
    # Prefer NDK 28.2's Clang 19+ as clang-cl when present to satisfy MSVC STL 14.3's version check.
    ndk_clang = ANDROID_SDK / "ndk" / REQUIRED_NDK / "toolchains" / "llvm" / "prebuilt" / "linux-x86_64" / "bin" / "clang"
    if ndk_clang.is_file():
        shim_dir = BUILD_TMP / "win-bin"
        shim_dir.mkdir(parents=True, exist_ok=True)
        clang_cl_shim = shim_dir / "clang-cl"
        if clang_cl_shim.is_symlink() or clang_cl_shim.exists():
            clang_cl_shim.unlink()
        clang_cl_shim.symlink_to(ndk_clang)
        env["PATH"] = f"{shim_dir}:{env.get('PATH', '')}"

    run(
        ["cargo-xwin", "build", "--release", "--target", "x86_64-pc-windows-msvc", "-p", HOST_PACKAGE],
        env=env,
    )
    exe_src = ROOT / "target" / "x86_64-pc-windows-msvc" / "release" / f"{BIN_NAME}.exe"
    if not exe_src.is_file():
        raise FileNotFoundError(f"Windows release EXE missing: {exe_src}")

    folder_name = f"{slug_title(name)}-{version}-windows-x86_64"
    stage_dir = DIST_RELEASE / "windows" / folder_name
    stage_runtime_assets(stage_dir)
    shutil.copy2(exe_src, stage_dir / f"{BIN_NAME}.exe")
    shutil.copy2(icon_ico, stage_dir / f"{BIN_NAME}.ico")

    zip_path = DIST_RELEASE / f"{folder_name}.zip"
    if zip_path.exists():
        zip_path.unlink()
    with zipfile.ZipFile(zip_path, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=6) as zf:
        for file_path in sorted(stage_dir.rglob("*")):
            if file_path.is_file():
                zf.write(file_path, arcname=f"{folder_name}/{file_path.relative_to(stage_dir)}")

    setup_exe = DIST_RELEASE / f"{slug_title(name)}-{version}-Setup.exe"
    if setup_exe.exists():
        setup_exe.unlink()
    nsi_path = BUILD_TMP / "installer.nsi"
    write_nsis_script(nsi_path, name, version, stage_dir, icon_ico, setup_exe)
    run(["makensis", "-V2", str(nsi_path)])
    if not setup_exe.is_file():
        raise FileNotFoundError(f"NSIS installer missing: {setup_exe}")

    return zip_path, setup_exe


def has_release_signing() -> bool:
    ks_props = ROOT / "android" / "keystore.properties"
    if ks_props.is_file():
        return True
    required = ("MP_KEYSTORE_PATH", "MP_KEYSTORE_PASSWORD", "MP_KEY_ALIAS", "MP_KEY_PASSWORD")
    return all(os.environ.get(k) for k in required)


def build_android(name: str, version: str, abi: str, allow_debug_signing: bool, allow_over_size_gate: bool) -> Path:
    env = os.environ.copy()
    if ANDROID_SDK.is_dir():
        env.setdefault("ANDROID_HOME", str(ANDROID_SDK))
        env.setdefault("ANDROID_SDK_ROOT", str(ANDROID_SDK))
    ndk_dir = ANDROID_SDK / "ndk" / REQUIRED_NDK
    if ndk_dir.is_dir():
        env.setdefault("ANDROID_NDK_HOME", str(ndk_dir))
        env.setdefault("ANDROID_NDK_ROOT", str(ndk_dir))

    signed_release = has_release_signing()
    cmd = ["mp", "build", "android", "--release", "--apk", "--abi", abi, "--json", str(ROOT)]
    suffix = ""
    if not signed_release:
        if not allow_debug_signing:
            raise RuntimeError(
                "No release signing configured (android/keystore.properties or MP_KEYSTORE_*). "
                "Re-run with --allow-debug-signing for a local test release APK."
            )
        cmd.insert(-2, "--allow-debug-signing")
        suffix = "-debug-signed"

    print(f"+ {' '.join(cmd)}", flush=True)
    proc = subprocess.run(cmd, cwd=ROOT, env=env, text=True, capture_output=True)
    if proc.stderr:
        print(proc.stderr, file=sys.stderr, end="")
    try:
        payload = json.loads(proc.stdout.strip())
    except json.JSONDecodeError as exc:
        raise RuntimeError(f"mp build android emitted non-JSON output (exit {proc.returncode}): {proc.stdout}") from exc
    if proc.returncode != 0 or not payload.get("ok"):
        only_size_gate = (
            allow_over_size_gate
            and payload.get("error_class") == "size_gate"
            and (payload.get("16kb") or {}).get("passed") is True
            and bool(payload.get("artifacts"))
        )
        if not only_size_gate:
            raise RuntimeError(f"mp build android failed: {json.dumps(payload, indent=2)}")
        print(f"WARNING: ignoring base size_gate ({payload.get('error')}); 16KB and zipalign passed.", file=sys.stderr)

    apk_entry = payload.get("apk_path")
    if not apk_entry:
        apk_entry = next(a["path"] for a in payload.get("artifacts", []) if a.get("kind") == "apk")
    apk_src = Path(apk_entry)
    if not apk_src.is_absolute():
        apk_src = ROOT / apk_src
    if not apk_src.is_file():
        raise FileNotFoundError(f"Reported APK not found: {apk_src}")

    apk_dst = DIST_RELEASE / f"{slug_title(name)}-{version}-{abi}{suffix}.apk"
    shutil.copy2(apk_src, apk_dst)
    symbols_entry = payload.get("symbols_path") or next(
        (a["path"] for a in payload.get("artifacts", []) if a.get("kind") == "symbols"),
        None,
    )
    if symbols_entry:
        sym_src = Path(symbols_entry)
        if not sym_src.is_absolute():
            sym_src = ROOT / sym_src
        if sym_src.is_file():
            shutil.copy2(sym_src, DIST_RELEASE / f"{slug_title(name)}-{version}-native-debug-symbols.zip")
    print(f"Android APK ready: {apk_dst} ({apk_dst.stat().st_size:,} bytes, signing={payload.get('release_signing')})")
    return apk_dst


def write_checksums(artifacts: list[Path]) -> Path:
    all_files = sorted(
        {
            p
            for p in (*artifacts, *DIST_RELEASE.iterdir())
            if p.is_file() and p.name != "SHA256SUMS.txt"
        }
    )
    lines: list[str] = []
    for path in all_files:
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        lines.append(f"{digest}  {path.name}")
    sums_path = DIST_RELEASE / "SHA256SUMS.txt"
    sums_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return sums_path


def main() -> int:
    parser = argparse.ArgumentParser(description="Build release artifacts for Days of the Broken Bridge.")
    parser.add_argument("--target", choices=("linux", "windows", "android", "all"), default="all")
    parser.add_argument("--abi", choices=("arm64-v8a", "x86_64", "all"), default="arm64-v8a")
    parser.add_argument("--allow-debug-signing", action="store_true")
    parser.add_argument("--allow-over-size-gate", action="store_true")
    parser.add_argument("--keep-tmp", action="store_true")
    args = parser.parse_args()

    name, version, app_id = load_manifest()
    DIST_RELEASE.mkdir(parents=True, exist_ok=True)
    BUILD_TMP.mkdir(parents=True, exist_ok=True)
    icon_png, icon_ico = generate_icons(BUILD_TMP / "icons")

    artifacts: list[Path] = []
    if args.target in ("linux", "all"):
        artifacts.append(build_linux(name, version, app_id, icon_png))
    if args.target in ("windows", "all"):
        artifacts.extend(build_windows(name, version, icon_ico))
    if args.target in ("android", "all"):
        artifacts.append(build_android(name, version, args.abi, args.allow_debug_signing, args.allow_over_size_gate))

    sums = write_checksums(artifacts)
    if not args.keep_tmp and BUILD_TMP.exists():
        shutil.rmtree(BUILD_TMP)

    print("\n=== Release Artifacts ===")
    for path in artifacts:
        print(f"  {path.relative_to(ROOT)} ({path.stat().st_size:,} bytes)")
    print(f"  {sums.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
