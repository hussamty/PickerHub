#!/bin/sh
# Signs the Android package that `tauri android build` leaves unsigned, and checks the result.
#
#   sh scripts/sign_android.sh <unsigned.apk> <signed.apk> [key]      (key: ~/.tauri/pickerhub-android)
#
# The key comes from scripts/android_key.sh. Needs the Android SDK's build tools (ANDROID_HOME).
set -eu
in="$1"
out="$2"
key="${3:-$HOME/.tauri/pickerhub-android}"
tools=$(ls -d "${ANDROID_HOME:-$HOME/Android/Sdk}"/build-tools/* | sort -V | tail -n 1)
"$tools/zipalign" -f -p 4 "$in" "$out"
"$tools/apksigner" sign --key "$key.pk8" --cert "$key.pem" "$out"
rm -f "$out.idsig"
"$tools/apksigner" verify --print-certs "$out" | head -n 2
"$tools/zipalign" -c -p 4 "$out"
echo "Signed: $out"
