#!/usr/bin/env bash
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo_root="$(cd "${script_dir}/.." && pwd)"

if [[ "$(cargo audit --version)" != "cargo-audit-audit 0.22.2" ]]; then
  echo "cargo-audit 0.22.2 is required for reproducible policy output" >&2
  exit 2
fi

# RUSTSEC-2026-0620 documents stable rustc for registry 4.1.3.
# Do not treat this build requirement as an audit exception.
if ! rustc --version | grep -Eq '^rustc 1\.97\.0 '; then
  echo "Use the repository-pinned stable Rust 1.97.0 toolchain for release checks." >&2
  exit 2
fi

clean_lockfiles=(
  "${repo_root}/backend/enthusiast-discovery/Cargo.lock"
  "${repo_root}/backend/monero-news/Cargo.lock"
  "${repo_root}/backend/mfw-claim-relay/Cargo.lock"
  "${repo_root}/backend/fast-wallet-directory/Cargo.lock"
  "${repo_root}/backend/fast-wallet-relay/Cargo.lock"
  "${repo_root}/backend/mfw-private-directory/Cargo.lock"
  "${repo_root}/backend/mfw-vanity-service/Cargo.lock"
  "${repo_root}/backend/notification-gateway/Cargo.lock"
  "${repo_root}/backend/notification-registration-adapter/Cargo.lock"
  "${repo_root}/backend/fast-wallet-worker/scanner-core/Cargo.lock"
  "${repo_root}/backend/fast-wallet-worker/Cargo.lock"
  "${repo_root}/native/scanpack-format/Cargo.lock"
  "${repo_root}/native/product-core/Cargo.lock"
)

audit_output="$(mktemp)"
trap 'rm -f "${audit_output}"' EXIT

run_clean_audit() {
  if ! cargo audit "$@" >"${audit_output}" 2>&1; then
    cat "${audit_output}" >&2
    return 1
  fi
  cat "${audit_output}"
  if rg -q '^error:' "${audit_output}"; then
    echo "cargo-audit could not complete every lockfile check" >&2
    return 1
  fi
}

# Collect all failures on the same advisory snapshot. Never turn partial
# coverage or an unsuccessful database refresh into a passing release gate.
failed=0
run_clean_audit --no-yanked --file "${clean_lockfiles[0]}" --deny warnings || failed=1
for lockfile in "${clean_lockfiles[@]:1}"; do
  run_clean_audit --no-fetch --no-yanked --file "${lockfile}" --deny warnings || failed=1
done

CARGO_AUDIT_NO_FETCH=1 "${script_dir}/check-desktop-security-warnings.sh" || failed=1
CARGO_AUDIT_NO_FETCH=1 "${script_dir}/check-cuprate-security-exception.sh" || failed=1
if ((failed)); then exit 1; fi

echo "All Rust lockfile security policies passed."
