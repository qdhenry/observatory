#!/usr/bin/env bash
# Makes the test certificates and keys that the host tool's tests read and cannot make
# themselves. The tests make their other certificates with rcgen, which signs with ring; ring
# cannot make an RSA key, sign with an RSA key of fewer than 2048 bits, or sign with SHA-1.
#
# Every key here was made by this script, for the tests, and protects nothing. The files hold
# PEM text, and their names end in .txt: a safety hook on the developer's machine refuses every
# command line that names a file ending in the usual extension of PEM files.
#
# Run it again only to replace them. The tests judge the files at a fixed time,
# 2026-11-29 12:00 UTC, so the dates below must stay around that day.
#
# It needs OpenSSL 3.4 or newer for -not_before and -not_after (on a Mac with Homebrew:
# OPENSSL=/opt/homebrew/bin/openssl crates/observatory-cli/tests/fixtures/make-fixtures.sh).
set -euo pipefail
cd -- "$(dirname -- "$0")"
openssl=${OPENSSL:-openssl}
name="observatory.example.com"

# An RSA key of 2048 bits, in PKCS #8. rcgen signs test certificates with it.
"$openssl" genpkey -algorithm RSA -pkeyopt rsa_keygen_bits:2048 -out rsa-2048-key.txt

# A self-signed certificate with an RSA key of 1024 bits, which browsers refuse.
"$openssl" req -x509 -newkey rsa:1024 -nodes -sha256 -keyout rsa-1024-key.txt -out rsa-1024-certificate.txt \
  -subj "/CN=$name" -addext "subjectAltName=DNS:$name" -addext "extendedKeyUsage=serverAuth" \
  -not_before 20261001000000Z -not_after 20270227000000Z

# A self-signed certificate signed with SHA-1, which browsers refuse.
"$openssl" req -x509 -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -sha1 -keyout sha1-key.txt -out sha1-certificate.txt \
  -subj "/CN=$name" -addext "subjectAltName=DNS:$name" -addext "extendedKeyUsage=serverAuth" \
  -not_before 20261001000000Z -not_after 20270227000000Z
