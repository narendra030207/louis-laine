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

# Silence deprecated AGP BuildConfig property and extractNativeLibs manifest warning
sed -i '/^android\.defaults\.buildfeatures\.buildconfig=/d' "$APP_DIR/gradle.properties"
sed -i 's/android:extractNativeLibs="true"//g' "$MAIN/AndroidManifest.xml"

# Silence PackagingOptions jniLibs warning and add Google Credential Manager dependencies
python3 - "$APP_DIR/app/build.gradle.kts" <<'EOF'
import sys
path = sys.argv[1]
with open(path, "r") as f:
    text = f.read()

changed = False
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

if "androidx.credentials:credentials" not in text:
    dep_target = '    implementation("com.google.android.material:material:1.13.0")\n'
    dep_add = (
        dep_target
        + '    implementation("androidx.credentials:credentials:1.3.0")\n'
        + '    implementation("androidx.credentials:credentials-play-services-auth:1.3.0")\n'
        + '    implementation("com.google.android.libraries.identity.googleid:googleid:1.1.1")\n'
        + '    implementation("androidx.lifecycle:lifecycle-runtime-ktx:2.8.7")\n'
    )
    if dep_target in text:
        text = text.replace(dep_target, dep_add, 1)
        changed = True

if changed:
    with open(path, "w") as f:
        f.write(text)
EOF

echo "==> Step 3: Assembling Android package ($MODE)..."
cd "$APP_DIR"
if [ "$MODE" = "--bundle" ] || [ "$MODE" = "bundle" ]; then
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
        adb install -r "$APK"
        adb shell am force-stop com.louislaine
        adb shell am start -n com.louislaine/dev.dioxus.main.MainActivity
    else
        echo "==> No Android device connected; skipped install."
    fi
fi
