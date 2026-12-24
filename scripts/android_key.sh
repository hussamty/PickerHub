#!/bin/sh
# Makes the key that signs PickerHub's Android package. Run it once, on a machine you trust; nothing here is sent
# anywhere. Keep both files out of the repository.
#
#   sh scripts/android_key.sh [path]      (default ~/.tauri/pickerhub-android)
#
# It writes <path>.pk8, the private key, readable by you alone and without a password, and <path>.pem, its public
# certificate. Phones accept an update only when it is signed with the same key as the version they have: back both
# files up offline, and never let the private one leave your hands.
#
# scripts/sign_android.sh signs with it here. To let the release workflow sign, add two repository secrets yourself:
#   ANDROID_SIGNING_KEY    base64 -w0 <path>.pk8
#   ANDROID_SIGNING_CERT   base64 -w0 <path>.pem
set -eu
key="${1:-$HOME/.tauri/pickerhub-android}"
if [ -e "$key.pk8" ] || [ -e "$key.pem" ]; then
  echo "$key.pk8 or $key.pem already exists; refusing to replace a signing key." >&2
  exit 1
fi
mkdir -p "$(dirname "$key")"
umask 077
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
# Thirty years: Android checks no expiry on updates, but stores ask for a certificate that outlives the app.
openssl req -x509 -newkey rsa:4096 -sha256 -days 10950 -nodes -subj "/CN=PickerHub" \
  -keyout "$work/key" -out "$key.pem" 2>/dev/null
openssl pkcs8 -topk8 -nocrypt -in "$work/key" -outform DER -out "$key.pk8"
echo "Private key: $key.pk8"
echo "Certificate: $key.pem"
openssl x509 -in "$key.pem" -noout -fingerprint -sha256
