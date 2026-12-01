#!/usr/bin/env bash
# Pattern: none (test caller). dnf proof of a data program with a recommended frontend, in a clean Fedora 45 container (scripts/container-probe.sh): both local RPM install, then a LOCAL repo (createrepo_c in the container):
# `dnf install fs-probe` takes fs-frontend-probe-board along (Recommends), with install_weak_deps=False it does not, `repoquery --whatprovides 'fs-frontend(probe)'` finds the frontend, the createrepo gate of
# FreeSynergy-Net/Repository runs on exactly these two RPM (createrepo_rs is built in the container). Needs podman, bash, the RPM of run.sh (DIST_OUT) and REPOSITORY_DIR. Usage: container.sh LOG DIST_DIR
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); log=${1:?usage: container.sh LOG DIST_DIR}; dist=${2:?}; repo=${REPOSITORY_DIR:?clone of FreeSynergy-Net/Repository}
w=$(mktemp -d); trap 'rm -rf "$w"' EXIT; cp "$dist"/*.rpm "$w/"; mkdir "$w/gate"; cp "$repo/scripts/gate-createrepo.sh" "$w/gate/"; chmod -R a+rX "$w"
bash "${CONTAINER_PROBE:-$here/../../scripts/container-probe.sh}" "$log" "$w" "$(cat "$here/container-cmds.sh")"
for want in 'CASE local-install ok' 'CASE weak-on ok' 'CASE weak-off ok' 'CASE whatprovides ok' 'CASE starter-layout ok' 'CASE gate ok'; do grep -qx "$want" "$log" || { echo "data-frontend-probe/container: RED, missing '$want' in $log" >&2; exit 1; }; done
echo "data-frontend-probe/container: ok ($log)"
