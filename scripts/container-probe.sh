#!/usr/bin/env bash
# Pattern: none (small tool).
# container-probe.sh LOG RPMDIR|- 'bash commands' – runs commands in a clean Fedora 45 podman container (--rm),
# after installing freesynergy-release (our dnf source + key). RPMDIR is mounted read-only at /rpms (- = none).
# Output unabridged to LOG. Nothing on the host changes except the read bits (chmod a+r) of RPMDIR. Used for proofs: dnf install, fs-starter --program, repoquery.
# Trap: `dnf repoquery` without -y does not import the key and returns an empty list with rc=0 – the prelude uses -y.
set -u
log=$1; dir=$2; cmds=$3
mount=(); [ "$dir" != "-" ] && { chmod a+rx "$dir"; chmod a+r "$dir"/* 2>/dev/null; mount=(-v "$(readlink -f "$dir"):/rpms:ro,z"); }
timeout 900 podman run --rm "${mount[@]}" registry.fedoraproject.org/fedora:45 bash -c "
set +e; export HOME=/tmp/h; mkdir -p \$HOME
echo '=== prelude: freesynergy-release'; dnf install -y https://freesynergy-net.github.io/Repository/rpm/freesynergy-release.noarch.rpm 2>&1 | tail -3
$cmds" > "$log" 2>&1
echo "container rc=$? log=$log"
