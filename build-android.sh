#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")" && pwd)"
APP_DIR="$ROOT/target/dx/louis-laine/release/android/app"
MAIN="$APP_DIR/app/src/main"
OVR="$ROOT/android-override"
MODE="${1:-debug}"

echo "==> Step 1: Running dx build (--release --platform android --device)..."
dx build --release --platform android --device || true

echo "==> Step 2: Applying permanent LOUIS LAINE Android overrides..."
cp -rf "$OVR/kotlin/"* "$MAIN/kotlin/"
cp -rf "$OVR/res/"* "$MAIN/res/"
rm -f "$MAIN"/res/mipmap-*/ic_launcher.png

# Silence deprecated AGP properties, compileSdk 37 warning, extractNativeLibs warning, and upgrade to AGP 9.1.0 + Gradle 9.3.1 for Android 17 (API 37)
sed -i '/^android\.defaults\.buildfeatures\.buildconfig=/d' "$APP_DIR/gradle.properties"
sed -i '/^android\.nonFinalResIds=/d' "$APP_DIR/gradle.properties"
grep -q '^android\.suppressUnsupportedCompileSdk=' "$APP_DIR/gradle.properties" || echo 'android.suppressUnsupportedCompileSdk=37.0' >> "$APP_DIR/gradle.properties"
sed -i 's/android:extractNativeLibs="true"//g' "$MAIN/AndroidManifest.xml"
sed -i 's/@file:Suppress("unused", "SetJavaScriptEnabled")/@file:Suppress("unused", "SetJavaScriptEnabled", "DEPRECATION")/g' "$MAIN/kotlin/dev/dioxus/main/RustWebView.kt"
sed -i 's/com\.android\.tools\.build:gradle:8\.7\.0/com.android.tools.build:gradle:9.1.0/g' "$APP_DIR/build.gradle.kts"
sed -i '/org\.jetbrains\.kotlin:kotlin-gradle-plugin/d' "$APP_DIR/build.gradle.kts"
sed -i 's/gradle-[0-9.]*-bin\.zip/gradle-9.3.1-bin.zip/g' "$APP_DIR/gradle/wrapper/gradle-wrapper.properties"

# Silence PackagingOptions jniLibs warning and add Chrome Custom Tabs browser dependency
python3 - "$APP_DIR/app/build.gradle.kts" <<'EOF'
import re, sys
path = sys.argv[1]
with open(path, "r") as f:
    text = f.read()

changed = False
text_pkg, _ = re.subn(r'namespace\s*=\s*"[^"]+"', 'namespace="com.louislaine"', text)
text_pkg, _ = re.subn(r'applicationId\s*=\s*"[^"]+"', 'applicationId = "com.louislaine"', text_pkg)
text_pkg, _ = re.subn(r'compileSdk\s*=\s*\d+', 'compileSdk = 37', text_pkg)
text_pkg, _ = re.subn(r'targetSdk\s*=\s*\d+', 'targetSdk = 37', text_pkg)
text_pkg, _ = re.subn(r'versionCode\s*=\s*\d+', 'versionCode = 2', text_pkg)
text_pkg, _ = re.subn(r'versionName\s*=\s*"[^"]+"', 'versionName = "0.2.0"', text_pkg)
text_pkg = text_pkg.replace('    id("org.jetbrains.kotlin.android")\n', '')
text_pkg = text_pkg.replace(
    'java.srcDirs("src/main/kotlin", "src/main/java")',
    'java.directories.addAll(listOf("src/main/kotlin", "src/main/java"))',
)
if text_pkg != text:
    text = text_pkg
    changed = True

if "kotlinOptions" in text:
    old_k = "    kotlinOptions {\n        jvmTarget = \"17\"\n    }\n"
    if old_k in text:
        text = text.replace(old_k, "", 1)
        if "compilerOptions" not in text:
            text += "\nkotlin {\n    compilerOptions {\n        jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17)\n    }\n}\n"
        changed = True

if "useLegacyPackaging" not in text:
    target = "    buildFeatures {\n        buildConfig = true\n    }\n"
    replacement = target + "    packaging {\n        jniLibs {\n            useLegacyPackaging = true\n        }\n    }\n"
    if target in text:
        text = text.replace(target, replacement, 1)
        changed = True

if "androidx.browser:browser" not in text:
    dep_target = '    implementation("com.google.android.material:material:1.13.0")\n'
    dep_add = dep_target + '    implementation("androidx.browser:browser:1.8.0")\n'
    if dep_target in text:
        text = text.replace(dep_target, dep_add, 1)
        changed = True

if changed:
    with open(path, "w") as f:
        f.write(text)
EOF

# Register singleTask launchMode + louislaine://auth deep link Intent filter in AndroidManifest.xml
python3 - "$MAIN/AndroidManifest.xml" <<'EOF'
import sys
path = sys.argv[1]
with open(path, "r") as f:
    text = f.read()

changed = False
if 'android:launchMode="singleTask"' not in text:
    text = text.replace(
        'android:name="dev.dioxus.main.MainActivity">',
        'android:name="dev.dioxus.main.MainActivity" android:launchMode="singleTask">',
        1,
    )
    changed = True

if 'android:scheme="louislaine"' not in text:
    anchor = "</activity>"
    intent_xml = (
        '            <intent-filter>\n'
        '                <action android:name="android.intent.action.VIEW" />\n'
        '                <category android:name="android.intent.category.DEFAULT" />\n'
        '                <category android:name="android.intent.category.BROWSABLE" />\n'
        '                <data android:scheme="louislaine" android:host="auth" />\n'
        '            </intent-filter>\n        </activity>'
    )
    if anchor in text:
        text = text.replace(anchor, intent_xml, 1)
        changed = True

if "<queries>" not in text:
    q_anchor = "<application "
    queries_xml = (
        '    <queries>\n'
        '        <intent>\n'
        '            <action android:name="android.intent.action.VIEW" />\n'
        '            <category android:name="android.intent.category.BROWSABLE" />\n'
        '            <data android:scheme="https" />\n'
        '        </intent>\n'
        '    </queries>\n    <application '
    )
    if q_anchor in text:
        text = text.replace(q_anchor, queries_xml, 1)
        changed = True

if changed:
    with open(path, "w") as f:
        f.write(text)
EOF

echo "==> Step 3: Assembling Android package ($MODE)..."
cd "$APP_DIR"
if [ "$MODE" = "--bundle" ] || [ "$MODE" = "bundle" ]; then
    rm -f "$APP_DIR/app/build/outputs/bundle/release/"*.aab "$ROOT/dist/"*.aab
    ./gradlew bundleRelease --warning-mode none
    mkdir -p "$ROOT/dist"
    cp -f "$APP_DIR/app/build/outputs/bundle/release/"*.aab "$ROOT/dist/"
    echo "==> Bundle ready in $ROOT/dist/"
else
    ./gradlew assembleDebug --warning-mode none
    APK="$APP_DIR/app/build/outputs/apk/debug/app-debug.apk"
    echo "==> APK ready: $APK"
    if adb devices | awk 'NR>1 && $2=="device"' | grep -q .; then
        echo "==> Installing and launching on connected Android device..."
        adb install --no-streaming -r "$APK"
        adb shell am force-stop com.louislaine
        adb shell am start -n com.louislaine/dev.dioxus.main.MainActivity
    else
        echo "==> No Android device connected; skipped install."
    fi
fi
