# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Build and sign the Android WebView app with pinned Android SDK tools."""

import argparse
import importlib.util
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time
import zipfile

HERE = Path(__file__).resolve().parent
STACK = HERE.parents[1]
BUILD_TOOLS = "36.0.0"
PLATFORM = "android-36"
MIN_SDK = 24
TARGET_SDK = 36
VERSION_CODE = 1
VERSION_NAME = "1.0"
STAMP = (1981, 1, 1, 0, 0, 0)
DEBUG_ALIAS = "androiddebugkey"
DEBUG_PASSWORD = "android"  # public Android debug password, not a secret


def sdk_root():
    """Return the Android SDK root that holds the pinned platform/build-tools."""
    for name in ("ANDROID_HOME", "ANDROID_SDK_ROOT"):
        value = os.environ.get(name)
        if value:
            root = Path(value)
            if (root / "platforms" / PLATFORM / "android.jar").is_file():
                return root
            raise SystemExit(f"{name} does not contain platforms/{PLATFORM}/android.jar: {root}")
    for name in ("sdkmanager", "avdmanager"):
        found = shutil.which(name)
        if found:
            for parent in Path(found).resolve().parents:
                if ((parent / "platforms" / PLATFORM / "android.jar").is_file()
                        and (parent / "build-tools" / BUILD_TOOLS / "aapt2").is_file()):
                    return parent
    roots = [Path.home() / "Library/Android/sdk", Path.home() / "Android/Sdk",
             Path.home() / ".local/share/android-sdk"]
    local_app_data = os.environ.get("LOCALAPPDATA")
    if local_app_data:
        roots.append(Path(local_app_data) / "Android" / "Sdk")
    roots.append(Path("/usr/lib/android-sdk"))
    for root in roots:
        if (root / "platforms" / PLATFORM / "android.jar").is_file():
            return root
    raise SystemExit(
        f"Set ANDROID_HOME to an SDK with platform {PLATFORM} and build-tools {BUILD_TOOLS}")


def tool_suffixes():
    """Return executable suffixes in the order used by Windows SDK and JDK tools."""
    return (".exe", ".bat", ".cmd", "") if os.name == "nt" else ("",)


def tool_in_directory(directory, name):
    """Find a named executable in one tool directory."""
    for suffix in tool_suffixes():
        candidate = Path(directory) / (name + suffix)
        if candidate.is_file():
            return str(candidate)
    return None


def jdk_tool(name):
    home = os.environ.get("JAVA_HOME")
    if home:
        found = tool_in_directory(Path(home) / "bin", name)
        if found:
            return found
    found = shutil.which(name) or shutil.which(name + ".exe")
    if not found:
        raise SystemExit(f"{name} not found; install a JDK")
    return found


def environment(base=None):
    env = (base if base is not None else os.environ).copy()
    home = env.get("JAVA_HOME")
    if home:
        env["PATH"] = str(Path(home) / "bin") + os.pathsep + env.get("PATH", "")
    return env


def batch_command(command, comspec=None):
    """Build a raw cmd.exe command line without re-escaping it in subprocess."""
    command = [str(part) for part in command]
    if any('"' in part or "%" in part for part in command):
        raise SystemExit("Windows batch arguments cannot contain double quotes or percent signs")
    shell = comspec or os.environ.get("COMSPEC", "cmd.exe")
    inner = " ".join(f'"{part}"' for part in command)
    return f'{subprocess.list2cmdline([shell])} /d /v:off /s /c "{inner}"'


def run(command, **kwargs):
    env = environment(kwargs.pop("env", None))
    check = kwargs.pop("check", True)
    command = [str(part) for part in command]
    if os.name == "nt" and Path(command[0]).suffix.lower() in (".bat", ".cmd"):
        command = batch_command(command)
    return subprocess.run(command, check=check, env=env, **kwargs)


def sdk_tool(directory, name):
    """Find an Android SDK tool on Unix or Windows."""
    found = tool_in_directory(directory, name)
    if found:
        return found
    raise SystemExit(f"missing Android SDK tool: {Path(directory) / name}")


def make_keystore(path, keytool, alias=DEBUG_ALIAS, store_password=DEBUG_PASSWORD,
                  key_password=DEBUG_PASSWORD, keystore_type="PKCS12"):
    path.parent.mkdir(parents=True, exist_ok=True)
    run([keytool, "-genkeypair", "-noprompt",
         "-keystore", str(path), "-storetype", keystore_type,
         "-storepass", store_password, "-keypass", key_password,
         "-alias", alias, "-keyalg", "RSA", "-keysize", "2048",
         "-validity", "10000", "-dname", "CN=Android Debug,O=Android,C=US"])


def prepare_keystore(work, keystore, keystore_type):
    """Return the requested signing key, creating a local debug key when needed."""
    key = Path(keystore).expanduser().resolve() if keystore else Path(work) / "debug.keystore"
    if not key.exists():
        make_keystore(key, jdk_tool("keytool"), keystore_type=keystore_type)
    return key


def signing_values(keystore, key_alias, ks_pass_env, key_pass_env, keystore_type):
    """Return apksigner inputs without putting release passwords in argv."""
    if keystore_type not in ("JKS", "PKCS12"):
        raise SystemExit("--keystore-type must be JKS or PKCS12")
    requested = any(value is not None for value in (key_alias, ks_pass_env, key_pass_env))
    if requested and not keystore:
        raise SystemExit("release signing options need --keystore")
    if requested and not all(value is not None and value != ""
                             for value in (key_alias, ks_pass_env, key_pass_env)):
        raise SystemExit("release signing needs nonempty --key-alias, --ks-pass-env and --key-pass-env")

    def environment_password(name, option):
        if not name.isascii() or not name.isidentifier():
            raise SystemExit(f"{option} needs an environment variable name")
        if not os.environ.get(name):
            raise SystemExit(f"{option}: environment variable {name} is missing or empty")
        return "env:" + name

    if requested:
        return (key_alias,
                environment_password(ks_pass_env, "--ks-pass-env"),
                environment_password(key_pass_env, "--key-pass-env"))
    return DEBUG_ALIAS, "pass:" + DEBUG_PASSWORD, "pass:" + DEBUG_PASSWORD


def sign_apk(apksigner, keystore, source, output, alias, keystore_type,
             ks_password, key_password):
    """Sign an aligned APK and ask apksigner to verify the result."""
    run([apksigner, "sign", "--ks", str(keystore), "--ks-type", keystore_type,
         "--ks-key-alias", alias, "--ks-pass", ks_password,
         "--key-pass", key_password, "--min-sdk-version", str(MIN_SDK),
         "--v1-signing-enabled", "false", "--v2-signing-enabled", "true",
         "--v3-signing-enabled", "true", "--v4-signing-enabled", "false",
         "--out", str(output), str(source)])
    run([apksigner, "verify", "--verbose", str(output)])


def assemble(base, dex, output):
    """Put classes.dex beside aapt2's entries in a deterministic zip."""
    entries = []
    with zipfile.ZipFile(base) as apk:
        for item in apk.infolist():
            entries.append((item.filename, item.compress_type, apk.read(item.filename)))
    entries.append(("classes.dex", zipfile.ZIP_DEFLATED, Path(dex).read_bytes()))
    entries.sort(key=lambda entry: entry[0])
    with zipfile.ZipFile(output, "w") as apk:
        for name, kind, data in entries:
            info = zipfile.ZipInfo(name, date_time=STAMP)
            info.compress_type = kind
            info.create_system = 3
            info.external_attr = 0o100644 << 16
            info.flag_bits = 0
            apk.writestr(info, data, compress_type=kind, compresslevel=9)


def _path_component_byte(byte):
    return (byte >= 128 or 48 <= byte <= 57 or 65 <= byte <= 90
            or 97 <= byte <= 122 or byte in b"._-~+@:%")


def contains_path(blob, needle):
    start = 0
    while True:
        start = blob.find(needle, start)
        if start < 0:
            return False
        end = start + len(needle)
        after = (end == len(blob) or blob[end] in (ord("/"), 92)
                 or not _path_component_byte(blob[end]))
        if after:
            return True
        start += 1


def check_local_paths(apk, prefixes):
    """Refuse machine paths in the final APK, after all tools and inputs ran.

    The ui-web checks inspect Wasm alone. This boundary also covers the
    manifest, resources, Java output, signatures and SDK-generated entries.
    """
    with zipfile.ZipFile(apk) as archive:
        blobs = [archive.read(name) for name in archive.namelist()]
    blobs.append(Path(apk).read_bytes())
    for prefix in prefixes:
        needle = os.fsencode(str(prefix))
        if any(contains_path(blob, needle) for blob in blobs):
            raise SystemExit(f"{apk} includes the local path {prefix}")


def stage_assets(assets, ui_web_build=None, program=None):
    """Stage the Wasm program and the shared WebView runtime files."""
    assets.mkdir(parents=True, exist_ok=True)
    if program is None:
        if ui_web_build is None:
            raise SystemExit("sample Android staging needs the ui-web builder")
        ui_web_build.build(STACK / "ui-web" / "examples" / "app.rt", assets / "app.wasm")
    else:
        shutil.copyfile(program, assets / "app.wasm")
    shutil.copyfile(STACK / "ui-web" / "src" / "ui.js", assets / "ui.js")
    shutil.copyfile(STACK / "ui-state" / "browser" / "history.js", assets / "history.js")
    shutil.copyfile(HERE / "app.html", assets / "index.html")


def android_tools():
    sdk = sdk_root()
    build_tools = sdk / "build-tools" / BUILD_TOOLS
    android_jar = sdk / "platforms" / PLATFORM / "android.jar"
    tools = {name: sdk_tool(build_tools, name)
             for name in ("aapt2", "d8", "zipalign", "apksigner")}
    for candidate in (android_jar, *(Path(tool) for tool in tools.values())):
        if not candidate.is_file():
            raise SystemExit(
                f"missing {candidate}; install SDK platform {PLATFORM} and build-tools {BUILD_TOOLS}")
    return sdk, android_jar, tools, jdk_tool("javac")


def build_host_apk(work, assets, manifest, code, version, key, alias, keystore_type,
                   ks_password, key_password, sdk, android_jar, tools, javac,
                   resource_archive=None, local_paths=()):
    """Compile, link, align and sign the Android host around prepared assets."""
    classes = work / "classes"
    classes.mkdir()
    sources = sorted(str(source) for source in (HERE / "src").rglob("*.java"))
    run([javac, "-source", "8", "-target", "8", "-Xlint:-options",
         "-classpath", str(android_jar), "-d", str(classes), *sources])
    dex = work / "dex"
    dex.mkdir()
    run([tools["d8"], "--min-api", str(MIN_SDK), "--lib", str(android_jar),
         "--output", str(dex),
         *sorted(str(source) for source in classes.rglob("*.class"))])
    base = work / "base.apk"
    link = [tools["aapt2"], "link", "-o", str(base),
            "--manifest", str(manifest), "-I", str(android_jar), "-A", str(assets),
            "--min-sdk-version", str(MIN_SDK), "--target-sdk-version", str(TARGET_SDK),
            "--version-code", str(code), "--version-name", version,
            "--no-compile-sdk-metadata"]
    if resource_archive is not None:
        link.extend(["-R", str(resource_archive)])
    run(link)
    unsigned = work / "unsigned.apk"
    assemble(base, dex / "classes.dex", unsigned)
    aligned = work / "aligned.apk"
    run([tools["zipalign"], "-f", "4", str(unsigned), str(aligned)])
    built = work / "app.apk"
    sign_apk(tools["apksigner"], key, aligned, built, alias, keystore_type,
             ks_password, key_password)
    check_local_paths(built, (STACK, sdk, key, work, *local_paths))
    return built


def build(output, keystore=None, key_alias=None, ks_pass_env=None,
          key_pass_env=None, keystore_type="PKCS12"):
    """Write a signed app.apk to OUTPUT and return its path."""
    alias, ks_password, key_password = signing_values(
        keystore, key_alias, ks_pass_env, key_pass_env, keystore_type)
    if keystore and any(value is not None for value in (key_alias, ks_pass_env, key_pass_env)):
        key_path = Path(keystore).expanduser()
        if not key_path.is_file():
            raise SystemExit(f"release keystore does not exist: {key_path}")
    output = Path(output).resolve()
    output.mkdir(parents=True, exist_ok=True)
    sdk, android_jar, tools, javac = android_tools()

    with tempfile.TemporaryDirectory(prefix="rattle-ui-android-") as temporary:
        work = Path(temporary)
        key = prepare_keystore(work, keystore, keystore_type)
        assets = work / "assets"
        spec = importlib.util.spec_from_file_location(
            "rattle_ui_web_build", STACK / "ui-web" / "build.py")
        ui_web_build = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(ui_web_build)
        stage_assets(assets, ui_web_build)
        built = build_host_apk(
            work, assets, HERE / "AndroidManifest.xml", VERSION_CODE, VERSION_NAME,
            key, alias, keystore_type, ks_password, key_password,
            sdk, android_jar, tools, javac, local_paths=(output,))
        return publish_apk(built, output / "app.apk")


def android_version_code(version):
    """Map three decimal version fields to Android's positive version code."""
    parts = version.split(".")
    if not 1 <= len(parts) <= 3 or any(not part.isascii() or not part.isdigit() or (len(part) > 1 and part.startswith("0")) for part in parts):
        raise SystemExit("Android version must be one to three numbers separated by dots")
    numbers = [int(part) for part in parts] + [0] * (3 - len(parts))
    if any(number > 999 for number in numbers):
        raise SystemExit("Android version fields must be at most 999")
    return 1 + numbers[0] * 1_000_000 + numbers[1] * 1_000 + numbers[2]


def android_manifest(app_name, app_id, has_icon=False):
    """Validate Android metadata and apply it to the WebView host manifest."""
    import re
    from xml.sax.saxutils import escape

    parts = app_id.split(".")
    if (len(app_id) > 155 or len(parts) < 2
            or any(not re.fullmatch(r"[a-z][a-z0-9_]*", part) for part in parts)):
        raise SystemExit("--apk needs an id with lowercase Android package-name parts, at most 155 characters")
    if (not app_name or app_name != app_name.strip() or app_name[0] in "@?"
            or "\\" in app_name
            or any(ord(char) < 32 or 0x7F <= ord(char) <= 0x9F for char in app_name)):
        raise SystemExit("--apk needs a nonempty app name without edge whitespace, a leading @ or ?, backslashes, or control characters")
    manifest = (HERE / "AndroidManifest.xml").read_text(encoding="utf-8")
    package_anchor = 'package="org.openrattle.ui"'
    label_anchor = 'android:label="Rattle"'
    if package_anchor not in manifest or label_anchor not in manifest:
        raise SystemExit("Android host manifest is missing its package or label")
    manifest = manifest.replace(package_anchor, f'package="{escape(app_id)}"', 1)
    icon = ' android:icon="@mipmap/ic_launcher"' if has_icon else ""
    manifest = manifest.replace(
        label_anchor,
        f'android:label="{escape(app_name, {chr(34): "&quot;"})}"{icon}',
        1)
    return manifest


def copy_resources(source, destination, output):
    """Copy regular resources, refusing unsafe names and recursive output."""
    source = Path(source).resolve()
    output = Path(output).resolve()
    if not source.is_dir():
        raise SystemExit(f"resources folder does not exist: {source}")
    if output == source or source in output.parents:
        raise SystemExit(f"{output} is inside resources {source}; choose another output folder")
    destination.mkdir(parents=True, exist_ok=True)
    for path in sorted(source.rglob("*")):
        if path.is_symlink():
            raise SystemExit(f"resource is a link: {path}")
        if path.name == ".DS_Store" and path.is_file():
            continue
        relative = path.relative_to(source)
        for part in relative.parts:
            if (part.startswith(".") or any(ord(char) < 32 or ord(char) == 127 for char in part)
                    or any(char in part for char in (chr(92), "?", "#", "%"))):
                raise SystemExit(f"resource path cannot be served safely by Android: {relative}")
        target = destination / relative
        if path.is_dir():
            target.mkdir(parents=True, exist_ok=True)
        elif path.is_file():
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, target)
        else:
            raise SystemExit(f"resource is not a regular file: {path}")


def publish_apk(built, destination):
    """Replace an earlier APK atomically from a unique temporary file."""
    destination = Path(destination)
    destination.parent.mkdir(parents=True, exist_ok=True)
    descriptor, name = tempfile.mkstemp(
        prefix=f".{destination.name}.", suffix=".partial", dir=destination.parent)
    os.close(descriptor)
    partial = Path(name)
    try:
        shutil.copyfile(built, partial)
        os.chmod(partial, 0o644)
        for attempt in range(8):
            try:
                os.replace(partial, destination)
                break
            except PermissionError:
                if os.name != "nt" or attempt == 7:
                    raise
                time.sleep(0.025 * (attempt + 1))
    except OSError as error:
        raise SystemExit(f"could not write {destination}: {error}") from error
    finally:
        try:
            partial.unlink()
        except FileNotFoundError:
            pass
    return destination


def build_program(output, program, app_name, app_id, version, icon=None, resources=None,
                  keystore=None, key_alias=None, ks_pass_env=None, key_pass_env=None,
                  keystore_type="PKCS12"):
    """Package a built ui-web WebAssembly program as a signed Android APK."""
    program = Path(program).resolve()
    if not program.is_file():
        raise SystemExit(f"program does not exist: {program}")
    with program.open("rb") as stream:
        if stream.read(8) != b"\x00asm\x01\x00\x00\x00":
            raise SystemExit(f"{program} is not a WebAssembly 1.0 program")
    code = android_version_code(version)
    manifest_text = android_manifest(app_name, app_id, icon is not None)
    if icon is not None:
        icon_path = Path(icon)
        if not icon_path.is_file():
            raise SystemExit(f"icon does not exist: {icon_path}")
        header = icon_path.read_bytes()[:24]
        if (len(header) < 24
                or header[:8] != bytes((137, 80, 78, 71, 13, 10, 26, 10))
                or header[12:16] != b"IHDR"):
            raise SystemExit(f"{icon_path} is not a PNG icon")
        width = int.from_bytes(header[16:20], "big")
        height = int.from_bytes(header[20:24], "big")
        if width != height or width not in (128, 256, 512, 1024):
            raise SystemExit(
                f"{icon_path}: {width} by {height} pixels; an icon is square, of 128, 256, 512 or 1024")

    resources = Path(resources).resolve() if resources is not None else None
    output = Path(output).resolve()
    destination = output / f"{app_id}-{version}.apk"
    if resources is not None and (output == resources or resources in output.parents):
        raise SystemExit(f"{output} is inside resources {resources}; choose another output folder")
    alias, ks_password, key_password = signing_values(
        keystore, key_alias, ks_pass_env, key_pass_env, keystore_type)
    key_path = Path(keystore).expanduser().resolve() if keystore else None
    release_requested = any(value is not None for value in (key_alias, ks_pass_env, key_pass_env))
    if release_requested and key_path is not None and not key_path.is_file():
        raise SystemExit(f"release keystore does not exist: {key_path}")
    sdk, android_jar, tools, javac = android_tools()
    output.mkdir(parents=True, exist_ok=True)

    with tempfile.TemporaryDirectory(prefix="rattle-ui-android-") as temporary:
        work = Path(temporary)
        key = prepare_keystore(work, keystore, keystore_type)
        assets = work / "assets"
        stage_assets(assets, program=program)
        from html import escape as escape_html
        index = assets / "index.html"
        page = index.read_text(encoding="utf-8")
        page = page.replace("<title>Rattle</title>", f"<title>{escape_html(app_name)}</title>", 1)
        index.write_text(page, encoding="utf-8")
        if resources is not None:
            copy_resources(resources, assets / "Resources", output)

        manifest = work / "AndroidManifest.xml"
        manifest.write_text(manifest_text, encoding="utf-8")
        resource_archive = None
        if icon is not None:
            for density in ("mdpi", "xxxhdpi"):
                resource_dir = work / "res" / f"mipmap-{density}"
                resource_dir.mkdir(parents=True)
                shutil.copyfile(icon, resource_dir / "ic_launcher.png")
            resource_archive = work / "resources.zip"
            run([tools["aapt2"], "compile", "--dir", str(work / "res"),
                 "-o", str(resource_archive)])
        built = build_host_apk(
            work, assets, manifest, code, version, key, alias, keystore_type,
            ks_password, key_password, sdk, android_jar, tools, javac,
            resource_archive, local_paths=(output,))
        return publish_apk(built, destination)


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path, nargs="?", help="output directory")
    parser.add_argument("--program", type=Path, help="built ui-web WebAssembly program to package")
    parser.add_argument("--app-name", help="application name from app.json")
    parser.add_argument("--app-id", help="Android application id from app.json")
    parser.add_argument("--version", help="application version from app.json")
    parser.add_argument("--icon", type=Path, help="PNG icon from app.json")
    parser.add_argument("--resources", type=Path, help="resource folder from app.json")
    parser.add_argument("--keystore", type=Path,
                        help="keystore path (defaults to a generated debug key; release signing needs password options)")
    parser.add_argument("--keystore-type", choices=("JKS", "PKCS12"), default="PKCS12",
                        help="keystore format (default: PKCS12)")
    parser.add_argument("--key-alias", help="release key alias inside --keystore")
    parser.add_argument("--ks-pass-env", help="environment variable containing the keystore password")
    parser.add_argument("--key-pass-env", help="environment variable containing the key password")
    args = parser.parse_args(argv)
    if args.output is None:
        parser.error("an output folder is required")
    if args.program is not None:
        if args.app_name is None or args.app_id is None or args.version is None:
            parser.error("--program needs --app-name, --app-id and --version")
        print(build_program(args.output, args.program, args.app_name, args.app_id, args.version,
                            icon=args.icon, resources=args.resources, keystore=args.keystore,
                            key_alias=args.key_alias, ks_pass_env=args.ks_pass_env,
                            key_pass_env=args.key_pass_env, keystore_type=args.keystore_type))
    else:
        if args.app_name is not None or args.app_id is not None or args.version is not None or args.icon is not None or args.resources is not None:
            parser.error("metadata options need --program")
        print(build(args.output, keystore=args.keystore,
                    key_alias=args.key_alias, ks_pass_env=args.ks_pass_env,
                    key_pass_env=args.key_pass_env, keystore_type=args.keystore_type))


if __name__ == "__main__":
    main(sys.argv[1:])
