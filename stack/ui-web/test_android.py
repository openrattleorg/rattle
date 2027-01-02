# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Build an APK from a ui-web ABI fixture and test an emulator or Android device.

Requires Python 3, an Android SDK with platform android-36 and build-tools
36.0.0, plus javac/keytool. The emulator target also requires platform-tools,
emulator, cmdline-tools and a matching system image. Everything built,
including the test keystore and private AVD, lives outside the repo.
"""

import argparse
import contextlib
import getpass
import importlib.util
import io
import os
from pathlib import Path
import re
import socket
import shutil
import subprocess
import sys
import tempfile
import threading
import time
from concurrent.futures import ThreadPoolExecutor
import zipfile

from test_islands import number, odd, wasm_section

HERE = Path(__file__).resolve().parent
ANDROID = HERE / "android"
SYSTEM_IMAGE = "system-images;android-36;default;arm64-v8a"
APP_ID = "org.openrattle.testapp"
TEST_PACKAGE = "org.openrattle.ui.test"
TEST_RUNNER = TEST_PACKAGE + "/" + TEST_PACKAGE + ".UiTest"


def load_build():
    spec = importlib.util.spec_from_file_location("rattle_android_build", ANDROID / "build.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def build_test_apk(build, output, keystore, signing, app_id):
    sdk = build.sdk_root()
    android_jar = sdk / "platforms" / build.PLATFORM / "android.jar"
    tools = sdk / "build-tools" / build.BUILD_TOOLS
    with tempfile.TemporaryDirectory(prefix="rattle-ui-android-test-") as temporary:
        work = Path(temporary)
        classes = work / "classes"
        classes.mkdir()
        sources = sorted(str(path) for path in (ANDROID / "androidTest" / "src").rglob("*.java"))
        build.run([build.jdk_tool("javac"), "-source", "8", "-target", "8", "-Xlint:-options",
                   "-classpath", str(android_jar), "-d", str(classes), *sources])
        dex = work / "dex"
        dex.mkdir()
        build.run([build.sdk_tool(tools, "d8"), "--min-api", str(build.MIN_SDK), "--lib", str(android_jar),
                   "--output", str(dex),
                   *sorted(str(path) for path in classes.rglob("*.class"))])
        base = work / "base.apk"
        manifest = work / "AndroidManifest.xml"
        manifest_text = (ANDROID / "androidTest" / "AndroidManifest.xml").read_text(encoding="utf-8")
        manifest_text = manifest_text.replace(
            'android:targetPackage="org.openrattle.ui"',
            f'android:targetPackage="{app_id}"', 1)
        manifest.write_text(manifest_text, encoding="utf-8")
        build.run([build.sdk_tool(tools, "aapt2"), "link", "-o", str(base),
                   "--manifest", str(manifest),
                   "-I", str(android_jar), "--min-sdk-version", str(build.MIN_SDK),
                   "--target-sdk-version", str(build.TARGET_SDK),
                   "--version-code", "1", "--version-name", "1.0",
                   "--no-compile-sdk-metadata"])
        unsigned = work / "unsigned.apk"
        build.assemble(base, dex / "classes.dex", unsigned)
        aligned = work / "aligned.apk"
        build.run([build.sdk_tool(tools, "zipalign"), "-f", "4", str(unsigned), str(aligned)])
        alias, keystore_type, ks_password, key_password = signing
        build.sign_apk(build.sdk_tool(tools, "apksigner"), keystore, aligned, output,
                       alias, keystore_type, ks_password, key_password)
    build.check_local_paths(output, (build.STACK, sdk, Path(keystore).parent, work))
    return output


def pick_port(adb):
    out = subprocess.run([adb, "devices"], capture_output=True, text=True, timeout=30).stdout
    used = set()
    for line in out.splitlines():
        if line.startswith("emulator-"):
            used.add(int(line.split()[0].split("-")[1]))
    for port in range(5554, 5680, 2):
        if port in used:
            continue
        sockets = []
        try:
            for number in (port, port + 1):
                sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
                sockets.append(sock)
                sock.bind(("127.0.0.1", number))
            return port
        except OSError:
            pass
        finally:
            for sock in sockets:
                sock.close()
    raise SystemExit("no free emulator console port in 5554..5678")


def gpu_renderer_failed(log):
    lowered = log.lower()
    return any(marker in lowered for marker in (
        "could not start renderer",
        "could not initialize emulated framebuffer",
        "failed to initialize gl emulation",
        "failed to initialize framebuffer",
        "your gpu cannot be used for hardware rendering",
        "failed to create vulkan instance",
        "vk_error_incompatible_driver",
        "failed to get egl display",
        "failed to open display",
    ))


class Emulator:
    def __init__(self, work, build, adb, emulator, avdmanager, system_image,
                 memory_mb, cores, avd_device, gpu_mode, allow_gpu_fallback=True,
                 existing_avd=None):
        self.work = work
        self.build = build
        self.adb = adb
        self.emulator = emulator
        self.avdmanager = avdmanager
        self.system_image = system_image
        self.memory_mb = memory_mb
        self.cores = cores
        self.avd_device = avd_device
        self.gpu_mode = gpu_mode
        self.allow_gpu_fallback = allow_gpu_fallback
        self.avd_home = None
        self.existing_avd = existing_avd
        self.serial = None
        self.process = None
        self.log_data = bytearray()
        self.log_lock = threading.Lock()
        self.log_thread = None

    def create_avd(self):
        if self.existing_avd:
            self.name = self.existing_avd
            return
        if self.avd_home is not None:
            return
        self.avd_home = self.work / ("avd-" + self.gpu_mode)
        self.avd_home.mkdir()
        self.name = "rattle-ui-test"
        env = os.environ.copy()
        env.update(self.env_for_sdk())
        env["ANDROID_AVD_HOME"] = str(self.avd_home)
        command = [self.avdmanager, "create", "avd", "--force", "--name", self.name,
                   "--package", self.system_image, "--device", self.avd_device]
        result = self.build.run(command, input="no\n", capture_output=True, text=True,
                                env=env, timeout=120, check=False)
        if result.returncode != 0:
            raise RuntimeError("avdmanager create avd failed:\n" + result.stdout + result.stderr)
        config = self.avd_home / (self.name + ".avd") / "config.ini"
        lines = config.read_text(encoding="utf-8").splitlines()
        replacements = {
            "disk.dataPartition.size": "1024M",
            "hw.ramSize": f"{self.memory_mb}M",
            "hw.cpu.ncore": str(self.cores),
        }
        updated = []
        present = set()
        for line in lines:
            key = line.split("=", 1)[0].strip() if "=" in line else ""
            if key in replacements:
                updated.append(f"{key}={replacements[key]}")
                present.add(key)
            else:
                updated.append(line)
        for key, value in replacements.items():
            if key not in present:
                updated.append(f"{key}={value}")
        config.write_text("\n".join(updated) + "\n", encoding="utf-8")

    def env_for_sdk(self):
        sdk = self.build.sdk_root()
        return {
            "ANDROID_HOME": str(sdk),
            "ANDROID_SDK_ROOT": str(sdk),
            "PATH": os.pathsep.join([str(sdk / "platform-tools"), str(sdk / "emulator"),
                                     str(sdk / "cmdline-tools/latest/bin"),
                                     os.environ.get("PATH", "")]),
        }

    def start(self):
        self.create_avd()
        port = pick_port(self.adb)
        self.serial = f"emulator-{port}"
        env = os.environ.copy()
        env.update(self.env_for_sdk())
        if self.avd_home is not None:
            env["ANDROID_AVD_HOME"] = str(self.avd_home)
        command = [self.emulator, "-avd", self.name, "-port", str(port),
                   "-no-window", "-no-audio", "-no-boot-anim", "-no-snapshot",
                   "-gpu", self.gpu_mode, "-no-metrics",
                   "-memory", str(self.memory_mb), "-cores", str(self.cores)]
        self.process = subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                        env=env, cwd=self.work)
        self.log_thread = threading.Thread(target=self.capture_log, daemon=True)
        self.log_thread.start()
        # A cold Android 16 image can remain offline during its multi-minute first
        # boot, especially under WSL. Give the emulator time to expose its ADB device.
        try:
            self.wait_for_device(timeout=360)
        except RuntimeError:
            log = self.log_tail(65536)
            if (self.gpu_mode != "host" or not self.allow_gpu_fallback
                    or not gpu_renderer_failed(log)):
                raise
            print("Host GPU renderer failed to start; retrying this private test AVD with SwiftShader.",
                  file=sys.stderr, flush=True)
            self.serial = None
            if self.process and self.process.poll() is None:
                self.process.terminate()
            self.stop()
            self.gpu_mode = "swiftshader"
            self.avd_home = None
            self.name = None
            with self.log_lock:
                self.log_data.clear()
            return self.start()
        deadline = time.time() + 180
        while time.time() < deadline:
            if self.process.poll() is not None:
                raise RuntimeError("emulator exited with " + str(self.process.returncode))
            result = self.adb_run("shell", "getprop", "sys.boot_completed",
                                  check=False, timeout=20)
            if result.returncode == 0 and result.stdout.strip() == "1":
                break
            time.sleep(2)
        else:
            raise RuntimeError("emulator did not finish booting in 180 seconds")
        self.adb_run("shell", "settings", "put", "global", "hide_error_dialogs", "1", check=False)
        self.adb_run("shell", "input", "keyevent", "224", check=False)
        self.adb_run("shell", "wm", "dismiss-keyguard", check=False)
        self.adb_run("shell", "input", "keyevent", "82", check=False)
        deadline = time.time() + 120
        focus = ""
        while time.time() < deadline:
            result = self.adb_run(
                "shell", "dumpsys window | grep -E 'mCurrentFocus|mDreamingLockscreen' | head -4",
                check=False, timeout=30)
            focus = " ".join(result.stdout.split())
            if "Not Responding" in focus or "responding" in focus:
                self.adb_run("shell", "input", "keyevent", "4", check=False)
                time.sleep(2)
                continue
            if ("mCurrentFocus=Window" in focus
                    and "FallbackHome" not in focus
                    and "mDreamingLockscreen=false" in focus):
                break
            time.sleep(2)
        else:
            raise RuntimeError("launcher did not get window focus: " + focus)
        time.sleep(0.5)

    def wait_for_device(self, timeout):
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            if self.process.poll() is not None:
                raise RuntimeError("emulator exited with " + str(self.process.returncode))
            if gpu_renderer_failed(self.log_tail(65536)):
                raise RuntimeError("emulator GPU renderer did not initialize")
            devices = subprocess.run([self.adb, "devices"], capture_output=True, text=True,
                                     timeout=10)
            for line in devices.stdout.splitlines():
                fields = line.split()
                if len(fields) >= 2 and fields[0] == self.serial and fields[1] == "device":
                    return
            time.sleep(1)
        raise RuntimeError(f"{self.serial} did not become available through ADB in {timeout} seconds")

    def adb_run(self, *args, check=True, timeout=180, binary=False):
        command = [self.adb, "-s", self.serial, *args]
        result = subprocess.run(command, capture_output=True, text=not binary, timeout=timeout)
        if check and result.returncode != 0:
            output = result.stderr if binary else result.stdout + result.stderr
            raise RuntimeError(f"{' '.join(command)} failed ({result.returncode}):\n{output}")
        return result

    def capture_log(self):
        if not self.process or not self.process.stdout:
            return
        try:
            while True:
                chunk = self.process.stdout.read1(8192)
                if not chunk:
                    break
                with self.log_lock:
                    self.log_data.extend(chunk)
                    if len(self.log_data) > 65536:
                        del self.log_data[:-65536]
        finally:
            self.process.stdout.close()

    def log_tail(self, size=4000):
        with self.log_lock:
            data = bytes(self.log_data)
            return data[-size:].decode("utf-8", "replace")

    def stop(self):
        if self.serial:
            try:
                self.adb_run("emu", "kill", check=False, timeout=20)
            except Exception:
                pass
        if self.process and self.process.poll() is None:
            try:
                self.process.wait(timeout=15)
            except subprocess.TimeoutExpired:
                self.process.terminate()
                try:
                    self.process.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    self.process.kill()
                    self.process.wait(timeout=5)
        if self.log_thread:
            self.log_thread.join(timeout=5)
            if self.log_thread.is_alive() and self.process and self.process.stdout:
                self.process.stdout.close()
                self.log_thread.join(timeout=5)


def adb_local_file_argument(adb, path):
    value = str(path)
    if os.name == "nt" or not str(adb).lower().endswith(".exe"):
        return value
    wslpath = shutil.which("wslpath")
    if not wslpath:
        raise SystemExit("using Windows adb.exe from WSL requires wslpath")
    result = subprocess.run([wslpath, "-w", value], capture_output=True, text=True, timeout=15)
    if result.returncode or not result.stdout.strip():
        raise SystemExit(f"could not translate APK path for Windows adb.exe: {value}")
    return result.stdout.strip()


def adb_command(adb, *args, check=True, timeout=60):
    arguments = list(args)
    if "install" in arguments and arguments:
        apk = Path(arguments[-1])
        if apk.is_file():
            arguments[-1] = adb_local_file_argument(adb, apk)
    command = [str(adb), *(str(arg) for arg in arguments)]
    result = subprocess.run(command, capture_output=True, text=True, timeout=timeout)
    if check and result.returncode:
        raise RuntimeError(
            f"{' '.join(command)} failed ({result.returncode}):\n"
            f"{result.stdout}{result.stderr}")
    return result


def adb_device_command(adb, serial, *args, check=True, timeout=60):
    return adb_command(adb, "-s", serial, *args, check=check, timeout=timeout)


def connected_devices(adb):
    result = adb_command(adb, "devices", timeout=30)
    devices = {}
    for line in result.stdout.splitlines()[1:]:
        fields = line.split()
        if len(fields) >= 2:
            devices[fields[0]] = fields[1]
    return devices


def surface_flinger_renderer(adb, serial):
    output = adb_device_command(
        adb, serial, "shell", "dumpsys", "SurfaceFlinger", timeout=60).stdout
    return next((line.strip() for line in output.splitlines()
                 if "GLES:" in line or "GL Renderer:" in line), None)


def report_surface_flinger_renderer(adb, serial):
    renderer = surface_flinger_renderer(adb, serial)
    if renderer:
        print(f"SurfaceFlinger renderer: {renderer}", flush=True)
    else:
        print("SurfaceFlinger did not report a GLES renderer", flush=True)


def connect_device(adb, serial, pairing_address=None):
    devices = connected_devices(adb)
    if devices.get(serial) == "device":
        return serial

    # A wireless serial is HOST:PORT. Trying the connection first handles a
    # device that is already paired without asking for another pairing code.
    if ":" in serial:
        adb_command(adb, "connect", serial, timeout=30, check=False)
        if connected_devices(adb).get(serial) == "device":
            return serial

    if not pairing_address or ":" not in serial:
        raise SystemExit(
            f"ADB serial {serial!r} is not authorized and connected; check `adb devices -l`. "
            "For wireless debugging, pass --pairing-address and use HOST:PORT for --serial.")

    code = getpass.getpass(f"Enter the temporary pairing code for {pairing_address}: ").strip()
    if not code:
        raise SystemExit("Pairing code was empty")
    # Modern platform-tools reads the temporary code from stdin, keeping it
    # out of process arguments. Redact it from any device/tool output too.
    paired = subprocess.run(
        [str(adb), "pair", pairing_address], input=code + "\n",
        capture_output=True, text=True, timeout=30)
    pairing_output = (paired.stdout + paired.stderr).replace(code, "[redacted]").strip()
    code = ""
    if paired.returncode:
        raise SystemExit("ADB pairing failed:\n" + pairing_output)
    print(pairing_output)

    connected = adb_command(adb, "connect", serial, timeout=30, check=False)
    if connected_devices(adb).get(serial) != "device":
        raise SystemExit(
            "ADB pairing succeeded but the device did not connect.\n"
            + (connected.stdout + connected.stderr).strip())
    return serial


def android_users(adb, serial):
    listing = adb_device_command(adb, serial, "shell", "pm", "list", "users").stdout
    users = re.findall(r"UserInfo\{(\d+):", listing)
    if not users:
        current = adb_device_command(adb, serial, "shell", "am", "get-current-user").stdout.strip()
        if not current.isdigit():
            raise RuntimeError(f"could not identify Android users: {listing!r}")
        users = [current]
    return sorted(set(users), key=int)


def installed_users(adb, serial, package):
    found = []
    for user in android_users(adb, serial):
        result = adb_device_command(
            adb, serial, "shell", "pm", "list", "packages", "--user", user, package)
        if any(line.strip() == f"package:{package}" for line in result.stdout.splitlines()):
            found.append(user)
    return found


def require_packages_absent(installed_by_user):
    conflicts = {package: users for package, users in installed_by_user.items() if users}
    if conflicts:
        detail = "; ".join(
            f"{package} is installed for Android user(s) {', '.join(users)}"
            for package, users in conflicts.items())
        raise SystemExit(
            "Refusing to replace an existing fixture package; nothing was installed or removed: "
            + detail)


def require_fixture_packages_absent(adb, serial):
    require_packages_absent({
        package: installed_users(adb, serial, package)
        for package in (APP_ID, TEST_PACKAGE)
    })


def read_rotation(adb, serial):
    auto = adb_device_command(
        adb, serial, "shell", "settings", "get", "system", "accelerometer_rotation").stdout.strip()
    user = adb_device_command(
        adb, serial, "shell", "settings", "get", "system", "user_rotation").stdout.strip()
    if auto not in ("0", "1") or user not in ("0", "1", "2", "3"):
        raise RuntimeError(
            "could not read a restorable rotation state "
            f"(accelerometer_rotation={auto!r}, user_rotation={user!r}); refusing to run")
    return auto, user


def rotation_restore_command(saved):
    auto, user = saved
    if auto not in ("0", "1") or user not in ("0", "1", "2", "3"):
        raise ValueError(f"invalid saved rotation state: {saved!r}")
    return ("free" if auto == "1" else "lock", user)


def restore_rotation(adb, serial, saved, command=adb_device_command, rotation_reader=read_rotation):
    mode, user = rotation_restore_command(saved)
    manual = f"adb -s {serial} shell wm user-rotation {mode} {user}"
    try:
        restored = command(
            adb, serial, "shell", "wm", "user-rotation", mode, user,
            timeout=30, check=False)
    except (RuntimeError, subprocess.TimeoutExpired) as error:
        print(
            f"WARNING: rotation restoration command failed ({error}). Run manually: {manual}",
            file=sys.stderr)
        return False
    if restored.returncode:
        print(
            "WARNING: Android rejected rotation restoration. Run manually: " + manual + "\n"
            + (restored.stdout + restored.stderr).strip(), file=sys.stderr)
        return False
    try:
        current = rotation_reader(adb, serial)
    except (RuntimeError, subprocess.TimeoutExpired) as error:
        print(
            f"WARNING: could not verify restored rotation ({error}). Run manually: {manual}",
            file=sys.stderr)
        return False
    if current != saved:
        print(
            "WARNING: rotation settings differ from their saved values "
            f"(before={saved}, after={current}). Run manually: {manual}",
            file=sys.stderr)
        return False
    print("Restored and verified the phone's original rotation settings.")
    return True


def install_fixture(adb, serial, app_apk, test_apk, installed):
    for package, apk in ((APP_ID, app_apk), (TEST_PACKAGE, test_apk)):
        adb_device_command(adb, serial, "install", "-t", apk, timeout=180)
        installed.append(package)
        paths = adb_device_command(adb, serial, "shell", "pm", "path", package).stdout
        if not paths.strip().startswith("package:"):
            raise RuntimeError(f"Android did not register installed fixture package {package}")


def cleanup_fixture(adb, serial, installed):
    cleanup_ok = True
    for package in installed:
        adb_device_command(adb, serial, "shell", "am", "force-stop", package,
                           check=False, timeout=30)
    for package in reversed(installed):
        result = adb_device_command(adb, serial, "uninstall", package,
                                    check=False, timeout=60)
        if result.returncode:
            cleanup_ok = False
            print(
                f"WARNING: could not remove fixture package installed by this run ({package}): "
                f"{(result.stdout + result.stderr).strip()}", file=sys.stderr)
        else:
            print(f"Removed fixture package installed by this run: {package}")
    return cleanup_ok


def run_instrumentation(adb, serial, mode, app_id, *, extra_log=""):
    result = adb_device_command(
        adb, serial, "shell", "am", "instrument", "-w",
        "-e", "mode", mode, "-e", "app_package", app_id, TEST_RUNNER,
        check=False, timeout=180)
    output = result.stdout + result.stderr
    if result.returncode != 0 or ("PASS " + mode) not in output or ("FAIL " + mode) in output:
        logcat = adb_device_command(
            adb, serial, "logcat", "-d", "-s", "RattleUiTest:V",
            check=False, timeout=30).stdout
        raise RuntimeError(
            f"instrumentation {mode} failed (exit {result.returncode}):\n{output}\n"
            f"filtered RattleUiTest logcat:\n{logcat[-6000:]}\n"
            f"additional diagnostics:\n"
            f"{extra_log() if callable(extra_log) else extra_log}")
    for line in output.splitlines():
        if ("PASS " + mode) in line or "INSTRUMENTATION_CODE" in line:
            print(line.strip(), flush=True)
    return output


def instrument(emulator, mode, app_id):
    return run_instrumentation(
        emulator.adb, emulator.serial, mode, app_id,
        extra_log=emulator.log_tail)


def physical_device_test(build, adb, serial, app_apk, test_apk):
    api_text = adb_device_command(
        adb, serial, "shell", "getprop", "ro.build.version.sdk").stdout.strip()
    if not api_text.isdigit():
        raise RuntimeError(f"device returned an invalid Android API level: {api_text!r}")
    api = int(api_text)
    if api < build.MIN_SDK:
        raise SystemExit(
            f"device Android API {api} is below this APK's minimum API {build.MIN_SDK}")
    print(f"Device Android API {api} satisfies APK minimum API {build.MIN_SDK}.")
    report_surface_flinger_renderer(adb, serial)

    require_fixture_packages_absent(adb, serial)
    saved_rotation = read_rotation(adb, serial)
    print(
        "Saved original rotation settings: "
        f"accelerometer_rotation={saved_rotation[0]}, user_rotation={saved_rotation[1]}")
    installed = []
    try:
        install_fixture(adb, serial, app_apk, test_apk, installed)
        run_instrumentation(adb, serial, "smoke", APP_ID)
    finally:
        try:
            cleanup_ok = cleanup_fixture(adb, serial, installed)
        finally:
            rotation_ok = restore_rotation(adb, serial, saved_rotation)
            if sys.exc_info()[0] is None:
                if not rotation_ok:
                    raise RuntimeError("the phone's original rotation settings were not restored")
                if not cleanup_ok:
                    raise RuntimeError("one or more fixture packages remain installed")


def sleb(value):
    out = bytearray()
    while True:
        byte = value & 0x7F
        value >>= 7
        done = (value == 0 and not (byte & 0x40)) or (value == -1 and bool(byte & 0x40))
        out.append(byte if done else byte | 0x80)
        if done:
            return bytes(out)


def wasm_name(value):
    encoded = value.encode("utf-8")
    return number(len(encoded)) + encoded


# The browser compiler is not available; this valid no-op module exercises the host ABI.
def wasm_test_program():
    frame = b'["p",{"id":"apk-test"},["APK ready"]]'
    types = (number(4) + bytes((0x60, 0, 1, 0x7F))
             + bytes((0x60, 1, 0x7F, 1, 0x7F))
             + bytes((0x60, 0, 1, 0x7F))
             + bytes((0x60, 0, 0)))
    functions = number(4) + bytes((0, 1, 2, 3))
    memory = number(1) + bytes((0, 1))
    exports = number(5)
    for name, kind, index in (
        ("memory", 2, 0), ("ui_start", 0, 0), ("ui_bytes", 0, 1),
        ("ui_event", 0, 2), ("ui_stop", 0, 3),
    ):
        exports += wasm_name(name) + bytes([kind]) + number(index)

    def body(instructions):
        content = number(0) + instructions + bytes([0x0B])
        return number(len(content)) + content

    code = (number(4) + body(bytes([0x41]) + sleb(len(frame)))
            + body(bytes([0x41]) + sleb(1024))
            + body(bytes([0x41, 0]))
            + body(b""))
    data = (number(1) + bytes([0]) + bytes([0x41]) + sleb(1024) + bytes([0x0B])
            + number(len(frame)) + frame)
    return (bytes([0, 0x61, 0x73, 0x6D, 1, 0, 0, 0])
            + wasm_section(1, types) + wasm_section(3, functions)
            + wasm_section(5, memory) + wasm_section(7, exports)
            + wasm_section(10, code) + wasm_section(11, data))


def test_icon():
    spec = importlib.util.spec_from_file_location(
        "rattle_app_package", HERE.parent / "app" / "package.py")
    package = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(package)
    return package.png(128)


def expect_refusal(action, *args):
    try:
        action(*args)
    except SystemExit:
        return
    raise AssertionError(f"{action.__name__} accepted {args!r}")


def self_test(build):
    magic = bytes([0, 0x61, 0x73, 0x6D, 1, 0, 0, 0])
    assert wasm_test_program().startswith(magic)
    assert odd().startswith(magic)
    assert len(test_icon()) > 24

    valid = build.android_manifest("Rattle & APK Test", "org.example.my_app")
    assert 'package="org.example.my_app"' in valid
    assert 'android:label="Shop/Android"' in build.android_manifest("Shop/Android", "org.example.shop")
    longest_id = "a." + "a" * 153
    assert f'package="{longest_id}"' in build.android_manifest("Rattle", longest_id)
    invalid_ids = ("shop", "com.1shop", "com.Example", "com.my-shop",
                   "com..shop", "com.shop.", "a." + "a" * 154)
    for app_id in invalid_ids:
        expect_refusal(build.android_manifest, "Rattle", app_id)
    for name in ("@string/label", "?attr/label", " @string/label", "Rattle ",
                 "Rattle\\Demo", "bad\x7fname", "bad\x85name"):
        expect_refusal(build.android_manifest, name, "org.example.test")
    assert build.android_version_code("1.4.2") == 1_004_003
    for version in ("", "1.2.3.4", "01.2", "1.2.1000"):
        expect_refusal(build.android_version_code, version)

    for values in (("", "STORE", "KEY"), (None, "STORE", "KEY"),
                   ("alias", "", "KEY"), ("alias", "STORE", "")):
        expect_refusal(build.signing_values, "release.p12", *values, "PKCS12")
    assert build.signing_values(None, None, None, None, "PKCS12")[0] == build.DEBUG_ALIAS

    emulator_args = parse_args([])
    assert emulator_args.serial is None and emulator_args.pairing_address is None
    assert emulator_args.gpu == "host"
    assert parse_args(["--gpu", "auto"]).gpu == "auto"
    assert parse_args(["--gpu", "swiftshader"]).gpu == "swiftshader"
    assert parse_args(["--require-hardware-gpu"]).require_hardware_gpu
    assert gpu_renderer_failed("ERROR | Could not start renderer")
    assert gpu_renderer_failed("Failed to create Vulkan instance: VK_ERROR_INCOMPATIBLE_DRIVER")
    assert not gpu_renderer_failed("Guest GLES Driver: Auto")
    physical_args = parse_args(["--serial", "127.0.0.1:39303"])
    assert physical_args.serial == "127.0.0.1:39303"
    physical_args = parse_args([
        "--adb", "/mnt/c/Users/Admin/AppData/Local/Android/Sdk/platform-tools/adb.exe",
        "--serial", "emulator-5680"])
    assert physical_args.adb.endswith("platform-tools/adb.exe")
    assert physical_args.serial == "emulator-5680"
    sdk_root = Path("android-sdk")
    assert resolve_adb_path(sdk_root, None,
                            lambda directory, name: str(directory / name)) == (
                                sdk_root / "platform-tools" / "adb")
    assert resolve_adb_path(sdk_root, "/custom/adb.exe",
                            lambda *_: "unused") == Path("/custom/adb.exe")
    physical_args = parse_args([
        "--serial", "127.0.0.1:39303", "--pairing-address", "127.0.0.1:40431"])
    assert physical_args.pairing_address == "127.0.0.1:40431"
    with contextlib.redirect_stderr(io.StringIO()):
        expect_refusal(parse_args, ["--pairing-address", "127.0.0.1:40431"])
        expect_refusal(parse_args, ["--serial", "127.0.0.1:39303", "--private-avd"])

    if os.name != "nt" and shutil.which("wslpath"):
        with tempfile.TemporaryDirectory(prefix="rattle adb path ") as temporary:
            fake_apk = Path(temporary) / "fixture.apk"
            fake_apk.write_bytes(b"fixture")
            fake_adb = Path(temporary) / "adb.exe"
            fake_adb.write_text(
                "#!/usr/bin/env python3\nimport sys\nprint(sys.argv[-1])\n",
                encoding="utf-8")
            fake_adb.chmod(0o755)
            result = adb_command(fake_adb, "install", "-t", fake_apk)
            assert result.stdout.strip() == adb_local_file_argument(fake_adb, fake_apk)

    require_packages_absent({APP_ID: [], TEST_PACKAGE: []})
    for package in (APP_ID, TEST_PACKAGE):
        existing = {APP_ID: [], TEST_PACKAGE: []}
        existing[package] = ["0"]
        expect_refusal(require_packages_absent, existing)
    assert rotation_restore_command(("1", "3")) == ("free", "3")
    assert rotation_restore_command(("0", "1")) == ("lock", "1")
    restore_calls = []

    def accept_rotation_restore(adb, serial, *command, **options):
        restore_calls.append((serial, command, options))
        return subprocess.CompletedProcess([], 0, "", "")

    with contextlib.redirect_stdout(io.StringIO()):
        assert restore_rotation(
            None, "fake-device", ("1", "3"), accept_rotation_restore,
            lambda adb, serial: ("1", "3"))
    assert restore_calls == [(
        "fake-device", ("shell", "wm", "user-rotation", "free", "3"),
        {"timeout": 30, "check": False})]
    adb_calls = []
    instrumentation_results = [
        subprocess.CompletedProcess([], 0, "PASS smoke\n", ""),
        subprocess.CompletedProcess([], 1, "FAIL smoke\n", ""),
    ]
    original_device_command = globals()["adb_device_command"]

    def fake_instrumentation_adb(adb, serial, *command, **options):
        adb_calls.append(command)
        if command[:3] == ("shell", "am", "instrument"):
            return instrumentation_results.pop(0)
        return subprocess.CompletedProcess([], 0, "RattleUiTest: test output\n", "")

    globals()["adb_device_command"] = fake_instrumentation_adb
    try:
        with contextlib.redirect_stdout(io.StringIO()):
            run_instrumentation(None, "fake-device", "smoke", APP_ID)
        try:
            run_instrumentation(None, "fake-device", "smoke", APP_ID)
        except RuntimeError as error:
            assert "RattleUiTest: test output" in str(error)
            assert "other-tag" not in str(error)
        else:
            raise AssertionError("instrumentation failure did not report the filtered log")
    finally:
        globals()["adb_device_command"] = original_device_command
    assert not any(command[:2] == ("logcat", "-c") for command in adb_calls)
    assert ("logcat", "-d", "-s", "RattleUiTest:V") in adb_calls
    try:
        rotation_restore_command(("2", "4"))
    except ValueError:
        pass
    else:
        raise AssertionError("rotation restoration accepted an invalid saved state")

    with tempfile.TemporaryDirectory(prefix="rattle-android-self-test-") as temporary:
        root = Path(temporary)
        for index, name in enumerate((".hidden.txt", "probe" + chr(127) + ".txt")):
            source = root / f"source-{index}"
            source.mkdir()
            (source / name).write_text("bad", encoding="utf-8")
            expect_refusal(build.copy_resources, source, root / "assets", root / "out")

        source = root / "resources"
        source.mkdir()
        (source / "probe.txt").write_text("ok", encoding="utf-8")
        (source / ".DS_Store").write_bytes(b"Finder metadata")
        build.copy_resources(source, root / "assets", root / "out")
        assert (root / "assets" / "probe.txt").read_text(encoding="utf-8") == "ok"
        assert not (root / "assets" / ".DS_Store").exists()

        archive = root / "paths.apk"
        short_app = Path("C:/app") if os.name == "nt" else Path("/app")
        short_ui = Path("C:/ui") if os.name == "nt" else Path("/ui")
        with zipfile.ZipFile(archive, "w") as apk:
            apk.writestr("assets/index.html", "./app.wasm ./ui.js")
        build.check_local_paths(archive, (short_app, short_ui))
        needle = os.fsencode(short_app)
        assert build.contains_path(b"x" + needle + b"/Resources/probe.txt", needle)
        assert build.contains_path(b"file://" + needle + b"/app.wasm", needle)
        assert not build.contains_path(needle + b"2/extra", needle)
        with zipfile.ZipFile(archive, "w") as apk:
            apk.writestr("assets/index.html", str(short_app) + "/Resources/probe.txt")
        expect_refusal(build.check_local_paths, archive, (short_app,))

        first = root / "first.apk"
        second = root / "second.apk"
        first.write_bytes(b"A" * 200000)
        second.write_bytes(b"B" * 200000)
        destination = root / "published.apk"
        copy_barrier = threading.Barrier(2)
        original_copyfile = build.shutil.copyfile

        def copy_then_wait(source, target):
            copied = original_copyfile(source, target)
            if Path(source) in (first, second):
                copy_barrier.wait(timeout=10)
            return copied

        build.shutil.copyfile = copy_then_wait
        try:
            with ThreadPoolExecutor(max_workers=2) as workers:
                published = list(workers.map(
                    lambda artifact: build.publish_apk(artifact, destination), (first, second)))
        finally:
            build.shutil.copyfile = original_copyfile
        assert published == [destination, destination]
        assert destination.read_bytes() in (first.read_bytes(), second.read_bytes())
        assert not list(root.glob(".published.apk.*.partial"))
        if os.name != "nt":
            assert destination.stat().st_mode & 0o777 == 0o644

    slash = chr(92)
    windows_program = "C:" + slash + "Program Files" + slash + "Android SDK" + slash + "build-tools" + slash + "apksigner.bat"
    windows_keystore = "C:" + slash + "R&D" + slash + "release key.p12"
    windows_shell = "C:" + slash + "Program Files" + slash + "Windows" + slash + "System32" + slash + "cmd.exe"
    command = build.batch_command([windows_program, "--ks", windows_keystore], windows_shell)
    assert isinstance(command, str)
    assert command.startswith(f'"{windows_shell}" /d /v:off /s /c ""{windows_program}"')
    assert f'"{windows_keystore}"' in command
    assert command.endswith('""')
    assert chr(92) + chr(34) not in command
    expect_refusal(build.batch_command, [windows_program, "--name", "bad%name"], windows_shell)
    expect_refusal(build.batch_command, [windows_program, "--name", 'bad"name'], windows_shell)

    if os.name == "nt":
        with tempfile.TemporaryDirectory(prefix="rattle batch ") as temporary:
            root = Path(temporary)
            batch = root / "capture args.cmd"
            keystore = Path("release key.p12")
            batch.write_text("@echo off\r\necho %~1\r\necho %~2\r\necho %3\r\n", encoding="utf-8")
            result = build.run(
                [Path(batch.name), "--ks", keystore, windows_keystore],
                cwd=root, capture_output=True)
            assert result.stdout.decode("ascii").splitlines() == [
                "--ks", str(keystore), f'"{windows_keystore}"']

    print("Android APK helper self-tests passed")


def parse_args(argv):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--serial",
                        help="opt in to a specific connected Android device; for Wi-Fi use HOST:PORT")
    parser.add_argument("--adb",
                        help="ADB executable override (for example Windows adb.exe from WSL)")
    parser.add_argument("--pairing-address",
                        help="temporary Wireless debugging pairing endpoint; requires --serial")
    parser.add_argument("--avd", help="use an existing installed AVD by name")
    parser.add_argument("--private-avd", action="store_true",
                        help="always make a private AVD in the temporary directory")
    parser.add_argument("--system-image", default=SYSTEM_IMAGE,
                        help="Android SDK system image package for a private AVD")
    parser.add_argument("--avd-device", default="medium_phone",
                        help="hardware profile for a private AVD (default: medium_phone)")
    parser.add_argument("--memory-mb", type=int, default=2048,
                        help="emulator RAM cap in MiB (default: 2048)")
    parser.add_argument("--cores", type=int, default=2,
                        help="emulator CPU core cap (default: 2)")
    parser.add_argument("--gpu", choices=("auto", "host", "swiftshader"), default="host",
                        help="GPU renderer: host uses host GPU; auto selects a supported renderer; swiftshader is software (default: host)")
    parser.add_argument("--require-hardware-gpu", action="store_true",
                        help="fail instead of falling back to SwiftShader if host GPU rendering cannot start")
    parser.add_argument("--self-test", action="store_true",
                        help="run APK packaging and device-selection helpers without a device")
    args = parser.parse_args(argv)
    if args.pairing_address and not args.serial:
        parser.error("--pairing-address needs --serial")
    if args.serial and (args.avd or args.private_avd):
        parser.error("--serial selects a physical device and cannot be combined with emulator options")
    if args.require_hardware_gpu and args.gpu != "host":
        parser.error("--require-hardware-gpu requires --gpu host")
    return args


def resolve_adb_path(sdk, override, sdk_tool):
    """Return a Path for either the configured ADB or the SDK lookup result."""
    if override:
        return Path(override)
    return Path(sdk_tool(sdk / "platform-tools", "adb"))


def main(argv):
    args = parse_args(argv)
    build = load_build()
    if args.self_test:
        self_test(build)
        return
    sdk = build.sdk_root()
    adb = resolve_adb_path(sdk, args.adb, build.sdk_tool)
    if not adb.is_file():
        raise SystemExit(f"missing Android Debug Bridge executable: {adb}")
    physical_serial = None
    if args.serial:
        adb_command(adb, "start-server", timeout=30)
        physical_serial = connect_device(adb, args.serial, args.pairing_address)
    else:
        existing_avd = args.avd
        if not existing_avd and not args.private_avd:
            avd_home = Path(os.environ.get("ANDROID_AVD_HOME", Path.home() / ".android" / "avd"))
            if (avd_home / "rattle-ui-1466.ini").is_file():
                existing_avd = "rattle-ui-1466"
        emulator = build.sdk_tool(sdk / "emulator", "emulator")
        try:
            avdmanager = build.sdk_tool(sdk / "cmdline-tools" / "latest" / "bin", "avdmanager")
        except SystemExit:
            avdmanager = shutil.which("avdmanager")
        if not avdmanager:
            raise SystemExit("missing Android tool: avdmanager")
        for tool in (emulator, avdmanager):
            if not Path(tool).is_file():
                raise SystemExit(f"missing Android tool: {tool}")
        if args.memory_mb < 512 or args.cores < 1:
            raise SystemExit("--memory-mb must be at least 512 and --cores must be positive")
        image_parts = args.system_image.split(";")
        if len(image_parts) != 4 or image_parts[0] != "system-images":
            raise SystemExit("--system-image must look like system-images;API;TAG;ABI")
        image_path = sdk / "system-images" / Path(*image_parts[1:])
        if not image_path.is_dir():
            raise SystemExit(f"missing Android system image {args.system_image} under {sdk}")

    with tempfile.TemporaryDirectory(prefix="rattle-ui-android-test-") as temporary:
        work = Path(temporary)
        # Disposable test-only credentials (not-a-secret). Exercise the same
        # environment-based password route a local release build uses.
        store_password = "rattle-test-store-not-a-secret"
        # PKCS12 stores created by the JDK use the store password for the key.
        key_password = store_password
        store_env = "RATTLE_ANDROID_TEST_STORE_PASSWORD"
        key_env = "RATTLE_ANDROID_TEST_KEY_PASSWORD"
        os.environ[store_env] = store_password
        os.environ[key_env] = key_password
        keystore = work / "release-test.p12"
        alias = "rattle-release-test"
        build.make_keystore(keystore, build.jdk_tool("keytool"), alias=alias,
                            store_password=store_password, key_password=key_password)
        test_signing = (alias, "PKCS12", "env:" + store_env, "env:" + key_env)
        app_program = work / "app.wasm"
        app_program.write_bytes(wasm_test_program())
        resource_dir = work / "resources"
        resource_dir.mkdir()
        (resource_dir / "probe.txt").write_text("resource from app.json", encoding="utf-8")
        icon = work / "icon.png"
        icon.write_bytes(test_icon())
        app_apk = build.build_program(
            work / "app", app_program, "Rattle & APK Test", APP_ID, "1.2.3",
            icon=icon, resources=resource_dir, keystore=keystore,
            key_alias=alias, ks_pass_env=store_env, key_pass_env=key_env)
        test_apk = build_test_apk(build, work / "test.apk", keystore, test_signing, APP_ID)
        print(f"built app APK ({app_apk.stat().st_size} bytes) and test APK", flush=True)

        if physical_serial:
            physical_device_test(build, adb, physical_serial, app_apk, test_apk)
        else:
            emulator_driver = Emulator(work, build, adb, emulator, avdmanager,
                                       args.system_image, args.memory_mb, args.cores, args.avd_device,
                                       args.gpu, not args.require_hardware_gpu,
                                       existing_avd=existing_avd)
            try:
                emulator_driver.start()
                print(f"booted {emulator_driver.serial} with AVD {emulator_driver.name} "
                      f"(GPU mode: {emulator_driver.gpu_mode})",
                      flush=True)
                report_surface_flinger_renderer(
                    emulator_driver.adb, emulator_driver.serial)
                for package in (APP_ID, TEST_PACKAGE):
                    emulator_driver.adb_run("uninstall", package, check=False, timeout=60)
                emulator_driver.adb_run("install", "-r", "-t", str(app_apk), timeout=120)
                emulator_driver.adb_run("install", "-r", "-t", str(test_apk), timeout=120)
                instrument(emulator_driver, "smoke", APP_ID)
            except Exception:
                tail = emulator_driver.log_tail()
                if tail:
                    print("\n--- emulator log tail ---\n" + tail, file=sys.stderr)
                raise
            finally:
                emulator_driver.stop()
    if physical_serial:
        print("Android physical-device test passed")
    else:
        print("Android emulator test passed")


if __name__ == "__main__":
    main(sys.argv[1:])
