#!/usr/bin/env bash
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo_root="$(cd "${script_dir}/.." && pwd)"
lockfile="${repo_root}/node/mfn-monero-fast-node/Cargo.lock"
audit_json="$(mktemp)"
audit_stderr="$(mktemp)"
trap 'rm -f "${audit_json}" "${audit_stderr}"' EXIT

if rg -n \
  --glob '*.rs' \
  --glob '!target/**' \
  'rsa::(KeyPair|RsaPrivateKey)|RsaPrivateKey|KeyPair::generate' \
  "${repo_root}/node/mfn-monero-fast-node" >/dev/null; then
  echo "RUSTSEC-2023-0071 private RSA use appeared in Cuprate workspace code" >&2
  exit 1
fi

command -v jq >/dev/null || {
  echo "jq is required to validate the exact cargo-audit warning set" >&2
  exit 2
}

audit_command=(
  cargo audit
  --file "${lockfile}"
  --no-yanked
  --json
)
if [[ "${CARGO_AUDIT_NO_FETCH:-0}" == "1" ]]; then
  audit_command+=(--no-fetch)
fi

if ! "${audit_command[@]}" >"${audit_json}" 2>"${audit_stderr}"; then
  cat "${audit_stderr}" >&2
  jq -r '.vulnerabilities.list[]? | "\(.advisory.id) \(.package.name)@\(.package.version)"' "${audit_json}" >&2
  exit 1
fi
cat "${audit_stderr}" >&2
if rg -q '^error:' "${audit_stderr}"; then
  echo "cargo-audit could not complete every Cuprate check" >&2
  exit 1
fi

if ! jq -e '(.settings.ignore | length) == 0' "${audit_json}" >/dev/null; then
  echo "Cuprate audit must not ignore advisories" >&2
  exit 1
fi
if [[ "$(jq '.vulnerabilities.found' "${audit_json}")" != "false" ]]; then
  echo "Cuprate vulnerability found" >&2
  exit 1
fi

expected_warnings="$(
  printf '%s\n' \
    'RUSTSEC-2024-0436:paste@1.0.15' \
    'RUSTSEC-2025-0141:bincode@2.0.1' \
    | sort
)"
actual_warnings="$(
  jq -r '
    .warnings[]?[]?
    | ((.advisory.id // "YANKED") + ":" + .package.name + "@" + .package.version)
  ' "${audit_json}" | sort
)"

if [[ "${actual_warnings}" != "${expected_warnings}" ]]; then
  echo "Cuprate cargo-audit warning set changed; reassessment required" >&2
  diff -u <(printf '%s\n' "${expected_warnings}") <(printf '%s\n' "${actual_warnings}") || true
  exit 1
fi

echo "Cuprate audit passed without vulnerability exceptions and with two tracked informational warnings."
