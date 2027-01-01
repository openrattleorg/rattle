// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0
package org.openrattle.ui.test;

import android.app.Activity;
import android.app.Instrumentation;
import android.content.Intent;
import android.os.Bundle;
import android.os.ParcelFileDescriptor;
import android.os.SystemClock;
import android.util.Log;
import android.view.View;
import android.view.ViewGroup;
import android.webkit.WebView;

import org.json.JSONTokener;

import java.io.ByteArrayOutputStream;
import java.io.FileInputStream;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;

/** Opens the packaged WebView app and checks its metadata, assets and rotation. */
public final class UiTest extends Instrumentation {
    private static final String TAG = "RattleUiTest";
    private static final String DEFAULT_PACKAGE = "org.openrattle.ui";
    private static final String ACTIVITY = "org.openrattle.ui.MainActivity";

    private Activity activity;
    private WebView webView;
    private String appPackage = DEFAULT_PACKAGE;
    private String mode = "smoke";

    @Override
    public void onCreate(Bundle arguments) {
        super.onCreate(arguments);
        if (arguments != null && arguments.getString("mode") != null) {
            mode = arguments.getString("mode");
        }
        if (arguments != null && arguments.getString("app_package") != null) {
            appPackage = arguments.getString("app_package");
        }
        start();
    }

    @Override
    public void onStart() {
        Bundle result = new Bundle();
        try {
            if (!"smoke".equals(mode)) {
                throw new IllegalArgumentException("unknown mode: " + mode);
            }
            result.putString("stream", appTest());
            finish(Activity.RESULT_OK, result);
        } catch (Throwable error) {
            Log.e(TAG, "FAIL " + mode, error);
            result.putString("stream", "FAIL " + mode + ": " + error);
            finish(1, result);
        }
    }

    private String appTest() throws Exception {
        startApp();
        waitText("APK ready", 60000);
        checkResource();
        setStateAndHistory();
        waitText("Count: 1", 10000);
        waitWebState("/apk-test-route", false, 10000);
        check(!activity.isDestroyed() && webView.isAttachedToWindow(),
                "Activity and WebView attached before rotation");
        shell("wm user-rotation lock 1");
        waitLandscape(true, 15000);
        waitText("Count: 1", 15000);
        waitWebState("/apk-test-route", false, 10000);
        check(!activity.isDestroyed() && webView.isAttachedToWindow(),
                "Activity and WebView survived rotation");
        shell("wm user-rotation lock 0");
        waitLandscape(false, 15000);
        waitText("Count: 1", 15000);
        waitWebState("/apk-test-route", false, 10000);
        evalJavascript("window.history.back(); true");
        waitWebState(null, true, 10000);
        check("0".equals(evalJavascript("window.__rattleAndroidHistoryDepth")),
                "browser Back restored the root history depth");
        evalJavascript("window.history.forward(); true");
        waitWebState("/apk-test-route", false, 10000);
        check("1".equals(evalJavascript("window.__rattleAndroidHistoryDepth")),
                "browser Forward restored the route history depth");
        check("true".equals(evalJavascript("window.__rattleAndroidHistoryDepth > 0")),
                "WebView has browser history before Android Back");
        shell("input keyevent 4");
        SystemClock.sleep(500);
        final boolean[] attached = new boolean[1];
        runOnMainSync(() -> attached[0] = webView.isAttachedToWindow());
        Log.i(TAG, "after Android Back: finishing=" + activity.isFinishing()
                + ", destroyed=" + activity.isDestroyed()
                + ", attached=" + attached[0]);
        check(!activity.isFinishing() && !activity.isDestroyed() && attached[0],
                "Android Back closed the app instead of returning through WebView history");
        waitWebState(null, true, 10000);
        check("0".equals(evalJavascript("window.__rattleAndroidHistoryDepth")),
                "WebView history returned to its root depth");
        shell("input keyevent 4");
        long exitDeadline = System.currentTimeMillis() + 5000;
        while (!activity.isFinishing() && System.currentTimeMillis() < exitDeadline) {
            SystemClock.sleep(50);
        }
        check(activity.isFinishing(), "Android Back did not exit the app at its root");
        return "PASS smoke: app id, label, version, WebView, Resources, state, rotation, browser Back/Forward and Android Back";
    }

    private void startApp() throws Exception {
        Intent intent = new Intent(Intent.ACTION_MAIN);
        intent.addCategory(Intent.CATEGORY_LAUNCHER);
        intent.setClassName(appPackage, ACTIVITY);
        intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        activity = startActivitySync(intent);
        final WebView[] found = new WebView[1];
        runOnMainSync(() -> found[0] = findWebView(activity.getWindow().getDecorView()));
        check(found[0] != null, "activity contains a WebView");
        webView = found[0];
        check(locateWebView() == webView, "stable WebView");
        check(appPackage.equals(activity.getPackageName()),
                "installed application id " + activity.getPackageName());
        CharSequence label = activity.getPackageManager()
                .getApplicationLabel(activity.getApplicationInfo());
        check("Rattle & APK Test".contentEquals(label), "application name " + label);
        check("1.2.3".equals(activity.getPackageManager()
                .getPackageInfo(appPackage, 0).versionName), "application version");
        long deadline = System.currentTimeMillis() + 15000;
        while (!activity.hasWindowFocus() && System.currentTimeMillis() < deadline) {
            SystemClock.sleep(100);
        }
        check(activity.hasWindowFocus(), "activity window has focus");
    }

    private static WebView findWebView(View view) {
        if (view instanceof WebView) {
            return (WebView) view;
        }
        if (view instanceof ViewGroup) {
            ViewGroup group = (ViewGroup) view;
            for (int i = 0; i < group.getChildCount(); i++) {
                WebView found = findWebView(group.getChildAt(i));
                if (found != null) {
                    return found;
                }
            }
        }
        return null;
    }

    private WebView locateWebView() {
        final WebView[] found = new WebView[1];
        runOnMainSync(() -> found[0] = findWebView(activity.getWindow().getDecorView()));
        return found[0];
    }

    private void setStateAndHistory() throws Exception {
        evalJavascript("window.__rattleTestRoot = location.pathname;"
                + "window.__rattleTestState = 0;"
                + "const counter = document.createElement('button');"
                + "counter.textContent = 'Count: 0';"
                + "counter.onclick = () => { window.__rattleTestState += 1; "
                + "counter.textContent = 'Count: ' + window.__rattleTestState; };"
                + "document.body.appendChild(counter);"
                + "counter.click();"
                + "const anchor = document.createElement('a');"
                + "anchor.href = '/apk-test-route';"
                + "anchor.textContent = 'APK test history';"
                + "document.body.appendChild(anchor);"
                + "anchor.click(); true");
    }

    private void waitWebState(String expectedPath, boolean expectRoot, long timeoutMs) throws Exception {
        long deadline = System.currentTimeMillis() + timeoutMs;
        String last = null;
        while (System.currentTimeMillis() < deadline) {
            String raw = evalJavascript(
                    "location.pathname + '|' + window.__rattleTestState + '|' + window.__rattleTestRoot");
            if (raw != null && !"null".equals(raw)) {
                Object decoded = new JSONTokener(raw).nextValue();
                if (decoded instanceof String) {
                    last = (String) decoded;
                    String[] state = last.split("\\|", -1);
                    if (state.length == 3 && "1".equals(state[1])
                            && (expectRoot ? state[0].equals(state[2]) : expectedPath.equals(state[0]))) {
                        return;
                    }
                }
            }
            SystemClock.sleep(150);
        }
        throw new AssertionError("WebView state did not survive; last=" + last);
    }

    private void checkResource() throws Exception {
        evalJavascript("window.__rattleResourceResult = null;"
                + "fetch('/Resources/probe.txt').then(r => r.text())"
                + ".then(t => window.__rattleResourceResult = t)"
                + ".catch(e => window.__rattleResourceResult = 'FAIL: ' + e); true");
        long deadline = System.currentTimeMillis() + 10000;
        String last = null;
        while (System.currentTimeMillis() < deadline) {
            String raw = evalJavascript("window.__rattleResourceResult");
            if (raw != null && !"null".equals(raw)) {
                Object decoded = new JSONTokener(raw).nextValue();
                if (decoded instanceof String) {
                    last = (String) decoded;
                    if ("resource from app.json".equals(last)) {
                        return;
                    }
                    if (last.startsWith("FAIL: ")) {
                        break;
                    }
                }
            }
            SystemClock.sleep(150);
        }
        throw new AssertionError("APK resource did not load; last=" + last);
    }

    private void waitText(String expected, long timeoutMs) throws Exception {
        long deadline = System.currentTimeMillis() + timeoutMs;
        String last = null;
        while (System.currentTimeMillis() < deadline) {
            String raw = evalJavascript("document.body.innerText");
            if (raw != null && !"null".equals(raw)) {
                Object decoded = new JSONTokener(raw).nextValue();
                if (decoded instanceof String) {
                    last = (String) decoded;
                    if (last.contains(expected)) {
                        return;
                    }
                }
            }
            SystemClock.sleep(150);
        }
        throw new AssertionError("WebView did not show " + expected + "; body=" + last);
    }

    private void waitLandscape(boolean landscape, long timeoutMs) throws Exception {
        long deadline = System.currentTimeMillis() + timeoutMs;
        while (System.currentTimeMillis() < deadline) {
            final int[][] size = new int[1][2];
            runOnMainSync(() -> {
                size[0][0] = webView.getWidth();
                size[0][1] = webView.getHeight();
            });
            if ((size[0][0] > size[0][1]) == landscape && size[0][0] > 0) {
                return;
            }
            SystemClock.sleep(150);
        }
        throw new AssertionError(landscape ? "did not rotate to landscape" : "did not rotate to portrait");
    }

    private String evalJavascript(String script) throws Exception {
        final CountDownLatch done = new CountDownLatch(1);
        final String[] result = new String[1];
        final Throwable[] failure = new Throwable[1];
        runOnMainSync(() -> {
            try {
                webView.evaluateJavascript(script, value -> {
                    result[0] = value;
                    done.countDown();
                });
            } catch (Throwable error) {
                failure[0] = error;
                done.countDown();
            }
        });
        if (!done.await(15, TimeUnit.SECONDS)) {
            final boolean[] attached = new boolean[1];
            runOnMainSync(() -> attached[0] = webView.isAttachedToWindow());
            throw new AssertionError("evaluateJavascript timed out (finishing="
                    + activity.isFinishing() + ", destroyed=" + activity.isDestroyed()
                    + ", attached=" + attached[0] + ")");
        }
        if (failure[0] != null) {
            throw new AssertionError("evaluateJavascript failed", failure[0]);
        }
        return result[0];
    }

    private String shell(String command) throws Exception {
        ParcelFileDescriptor descriptor = getUiAutomation().executeShellCommand(command);
        try (FileInputStream input = new FileInputStream(descriptor.getFileDescriptor())) {
            ByteArrayOutputStream output = new ByteArrayOutputStream();
            byte[] buffer = new byte[4096];
            int count;
            while ((count = input.read(buffer)) > 0) {
                output.write(buffer, 0, count);
            }
            return output.toString("UTF-8");
        } finally {
            descriptor.close();
        }
    }

    private static void check(boolean condition, String message) {
        if (!condition) {
            throw new AssertionError(message);
        }
    }
}
