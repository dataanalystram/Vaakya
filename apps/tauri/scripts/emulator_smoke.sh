#!/usr/bin/env bash
# Android emulator smoke test (CI): install the debug APK, launch it, prove the process is alive and the
# window is drawn, save a screenshot + UI dump + logcat. Fails on install error, crash or a dead process.
set -uo pipefail
APK=$(ls apk/*.apk | grep -i -E "universal|x86_64" | head -1); [ -n "$APK" ] || APK=$(ls apk/*.apk | head -1)
echo "installing $APK"
adb install -r "$APK" || exit 1
adb logcat -c
adb shell monkey -p com.vaakya.app -c android.intent.category.LAUNCHER 1
sleep 30
adb exec-out screencap -p > launch.png
adb shell uiautomator dump /sdcard/ui.xml > /dev/null 2>&1 && adb pull /sdcard/ui.xml ui.xml > /dev/null 2>&1
adb logcat -d > logcat-full.txt
grep -i -E "vaakya|tauri|chromium|FATAL|AndroidRuntime" logcat-full.txt | tail -120 > logcat.txt
FOCUS=$(adb shell dumpsys window | grep -E "mCurrentFocus|mFocusedApp" | head -2); echo "$FOCUS"
PID=$(adb shell pidof com.vaakya.app | tr -d '\r'); echo "pid=$PID"
SIZE=$(stat -c %s launch.png); echo "screenshot bytes=$SIZE"
fail=0
[ -n "$PID" ] || { echo "FAIL: app process not running"; fail=1; }
echo "$FOCUS" | grep -q com.vaakya.app || { echo "FAIL: app window not in focus"; fail=1; }
grep -q "FATAL EXCEPTION" logcat-full.txt && { echo "FAIL: crash"; grep -A20 "FATAL EXCEPTION" logcat-full.txt | head -40; fail=1; }
[ "$SIZE" -gt 20000 ] || { echo "FAIL: screenshot looks blank"; fail=1; }
[ $fail = 0 ] && echo "ANDROID SMOKE OK"
exit $fail
