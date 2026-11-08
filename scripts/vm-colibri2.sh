#!/usr/bin/env bash
# Run the Colibri2 IQ round-trip and meeting-transition tests inside the
# ubuntu-24.04 quickemu guest.
#
# Order of operations:
#   1. VM guard: ubuntu-24.04 must be the only running quickemu VM.
#   2. Sync the repo to the guest, without reference/ and without target/.
#   3. Provision the guest: rustup if cargo is missing, gcc if its linker is
#      missing (the image ships neither; rustc cannot link without a cc).
#   4. Run the two jitsi-protocol test targets with --nocapture.
#
# The script exits 0 only when both test targets passed and both MEETING
# lines appeared verbatim in the guest test output. Every other outcome
# exits 1; there is no skip path.
set -euo pipefail

VM_NAME="ubuntu-24.04"
SSH_TARGET="agent@localhost"
SSH_PORT="22220"
SSH_KEY="/home/sixpath/VMs/keys/vm_agent_key"
# Absolute path: rsync hands the remote path to the remote rsync without a
# shell, so $HOME would stay unexpanded there.
GUEST_DIR="/home/agent/jitsi-rust"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

SSH_OPTS=(-i "${SSH_KEY}" -p "${SSH_PORT}" -o IdentitiesOnly=yes -o BatchMode=yes
  -o StrictHostKeyChecking=accept-new -o ConnectTimeout=10)

ssh_guest() {
  ssh "${SSH_OPTS[@]}" "${SSH_TARGET}" "$@"
}

fail() {
  echo "FAIL: $*" >&2
  exit 1
}

# --- 1. VM guard -----------------------------------------------------------

# quickemu renames its qemu processes (prctl), so comm is the VM name, not
# the binary. Match argv[0] instead: a running quickemu VM is a process
# whose executable path is a qemu-system-*. A shell that merely mentions
# qemu somewhere in its arguments has argv[0] of bash and never matches.
running="$(ps -eo args= | awk '$1 ~ /(^|\/)qemu-system-/ { sub(/^[^ ]+ /, ""); print }')"
if [[ -z ${running} ]]; then
  fail "no running quickemu VM found (expected only ${VM_NAME})"
fi
ubuntu_count="$(grep -c -- "${VM_NAME}" <<<"${running}")"
if [[ ${ubuntu_count} -eq 0 ]]; then
  fail "${VM_NAME} is not running"
fi
if [[ ${ubuntu_count} -gt 1 ]]; then
  fail "${VM_NAME} is not the only running quickemu VM (${ubuntu_count} processes)"
fi
others="$(grep -v -- "${VM_NAME}" <<<"${running}" || true)"
if [[ -n ${others} ]]; then
  fail "other quickemu VMs are running alongside ${VM_NAME}:
${others}"
fi
echo "VM guard: ${VM_NAME} is the only running quickemu VM."

# --- 2. Sync the repo to the guest -----------------------------------------

echo "Syncing ${REPO_ROOT} to ${SSH_TARGET}:${GUEST_DIR} ..."
ssh_guest "mkdir -p ${GUEST_DIR}"
rsync -a --delete \
  --exclude='/reference' \
  --exclude='/target' \
  --exclude='/.git' \
  --exclude='/.factory' \
  -e "ssh ${SSH_OPTS[*]}" \
  "${REPO_ROOT}/" "${SSH_TARGET}:${GUEST_DIR}/"
echo "Sync complete."

# --- 3. Toolchain: rustup only when cargo is missing ------------------------

echo "Checking for cargo in the guest ..."
if ! ssh_guest 'export PATH="$HOME/.cargo/bin:$PATH"; command -v cargo >/dev/null 2>&1'; then
  echo "cargo is missing; installing rustup in the guest ..."
  ssh_guest 'curl --proto "=https" --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable'
fi

# rustc links the test binaries through a cc driver, which the image does
# not ship. Install gcc with the guest's own sudo (the host is not touched).
echo "Checking for a C linker (cc) in the guest ..."
if ! ssh_guest 'command -v cc >/dev/null 2>&1'; then
  echo "cc is missing; installing gcc in the guest ..."
  ssh_guest 'sudo -n apt-get update -qq && sudo -n apt-get install -y --no-install-recommends gcc libc6-dev'
fi

# --- 4. Test run -------------------------------------------------------------

echo "Running cargo test in the guest ..."
LOG="$(mktemp)"
trap 'rm -f "${LOG}"' EXIT

if ! ssh_guest 'export PATH="$HOME/.cargo/bin:$PATH"; cd '"${GUEST_DIR}"' && cargo test -p jitsi-protocol --test colibri2_iq --test colibri2_meeting -- --nocapture' >"${LOG}" 2>&1; then
  echo "FAIL: cargo test exited non-zero; tail of the guest output:" >&2
  tail -n 40 "${LOG}" >&2
  exit 1
fi

for expected in "MEETING_AFTER_CREATE=present" "MEETING_AFTER_EXPIRE=absent"; do
  if ! grep -qx -- "${expected}" "${LOG}"; then
    echo "FAIL: the guest output does not contain '${expected}'; tail:" >&2
    tail -n 40 "${LOG}" >&2
    exit 1
  fi
done

echo "Both test targets passed in the guest; required lines appeared:"
echo "----- guest cargo log -----"
cat "${LOG}"
echo "----- end guest cargo log -----"
echo "MEETING_AFTER_CREATE=present"
echo "MEETING_AFTER_EXPIRE=absent"
echo "PASS"
