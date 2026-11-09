#!/bin/sh
# Generate the UEFI Secure Boot key hierarchy into ./keys/ (run once).
#
#   PK   Platform Key:      owns the platform, authorizes KEK changes
#   KEK  Key Exchange Key:  authorizes db/dbx changes
#   db   Signature DB key:  signs BOOTAA64.EFI (the only key the build uses)
#
# RSA-2048 on purpose: edk2/AAVMF (and most real firmware) only verify RSA
# Authenticode signatures; ECDSA-signed images are rejected ("Access Denied").
#
# Outputs per key: <name>.key (private, PEM), <name>.crt (cert, PEM, for
# sbsign/virt-fw-vars), <name>.cer (cert, DER, for enrolling by hand in the
# firmware setup menu). Plus owner.guid, the owner GUID used in the
# EFI signature lists.
set -eu
cd "$(dirname "$0")"

if [ -e keys/PK.key ] || [ -e keys/KEK.key ] || [ -e keys/db.key ]; then
    echo "keys/ already contains Secure Boot keys, refusing to overwrite" >&2
    exit 1
fi
mkdir -p keys

docker run --rm -v "$PWD/keys:/keys" -w /keys alpine:3.24.3 sh -euc '
apk add --no-cache -q openssl
for name in PK KEK db; do
    openssl req -new -x509 -newkey rsa:2048 -nodes -sha256 -days 3650 \
        -subj "/CN=rlinux Secure Boot $name/" \
        -keyout "$name.key" -out "$name.crt" 2>/dev/null
    openssl x509 -in "$name.crt" -outform DER -out "$name.cer"
done
cat /proc/sys/kernel/random/uuid > owner.guid
chmod 600 ./*.key
'

echo "Generated:"
ls -l keys
echo
echo "Keep keys/*.key out of git. Only keys/db.key is needed by the build;"
echo "store PK.key and KEK.key offline (needed only to change db/dbx later)."
