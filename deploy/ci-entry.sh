#!/usr/bin/env bash
# The only thing GitHub Actions can run on the server.
#
# The deploy key's line in root's authorized_keys is
#
#   restrict,command="/opt/coldforge-site/ci-entry.sh" ssh-ed25519 AAAA... coldforge-site-ci
#
# so whatever command the job asks for arrives here in SSH_ORIGINAL_COMMAND and
# nothing else runs: no shell, no forwarding, no pty. Two commands are allowed:
#
#   deploy <commit>   pull ghcr.io/konstantinos193/coldforge-site:<commit> and
#                     swap it in with remote.sh. The registry token comes on
#                     stdin (the job's own GITHUB_TOKEN, read-only, valid for
#                     that job only) and is never written to disk.
#   status            what remote.sh status prints
#
# The repository is public, which is why this is a locked key and not a
# self-hosted runner: a runner on this box would run workflows from anyone's
# fork pull request. A stolen copy of this key can only redeploy images that
# this repository's workflow built and pushed.
#
# The image name is fixed here, the commit must be hex, and the script and
# remote.sh change on the server only through `deploy/deploy.sh install-ci`,
# never from CI.
#
# Freeze: while /etc/coldforge/DEPLOY_FREEZE exists, CI deploys are refused
# (its content is printed as the reason). deploy/deploy.sh by hand still works.
set -euo pipefail

DEPLOY_DIR=${DEPLOY_DIR:-/opt/coldforge-site}
IMAGE=ghcr.io/konstantinos193/coldforge-site
FREEZE=/etc/coldforge/DEPLOY_FREEZE

fail() {
    printf 'error: %s\n' "$*" >&2
    exit 1
}

# Never die silently: under set -e a failing command would otherwise end the
# job with only an exit code (the first CI deploy did, with 141).
trap 'printf "error: ci-entry.sh line %s exited %s\n" "$LINENO" "$?" >&2' ERR

# shellcheck disable=SC2086 # split on purpose: "deploy <commit>"
set -- ${SSH_ORIGINAL_COMMAND:-}

case "${1:-}" in
    status)
        [ "$#" -eq 1 ] || fail "usage: status"
        exec bash "$DEPLOY_DIR/remote.sh" status
        ;;
    deploy)
        [ "$#" -eq 2 ] || fail "usage: deploy <commit>"
        ;;
    *)
        fail "allowed: deploy <commit> | status"
        ;;
esac

commit=$2
[[ $commit =~ ^[0-9a-f]{7}$ ]] || fail "not a short commit: $commit"

if [ -f "$FREEZE" ]; then
    fail "deploys are frozen: $(head -c 500 "$FREEZE"). Remove $FREEZE to resume."
fi

# The first line of stdin, read by the shell itself. Not `head -c | head -n 1`:
# over SSH the first head could still be writing when the second had its line
# and exited, and pipefail turned that SIGPIPE into a silent exit 141.
token=""
IFS= read -r -t 30 -n 4096 token || true
[ -n "$token" ] || fail "no registry token on stdin"
[[ $token =~ ^[A-Za-z0-9_.-]+$ ]] || fail "the registry token has unexpected characters"

# A throwaway Docker config, so the token never lands in /root/.docker.
DOCKER_CONFIG=$(mktemp -d)
export DOCKER_CONFIG
trap 'rm -rf "$DOCKER_CONFIG"' EXIT

printf '%s' "$token" | docker login ghcr.io -u coldforge-site-ci --password-stdin > /dev/null
unset token

pulled=0
for attempt in 1 2 3; do
    if docker pull --quiet "$IMAGE:$commit" > /dev/null; then
        pulled=1
        break
    fi
    printf '  pull failed (attempt %s/3)\n' "$attempt"
    sleep $((attempt * 10))
done
docker logout ghcr.io > /dev/null 2>&1 || true
[ "$pulled" = 1 ] || fail "could not pull $IMAGE:$commit"
printf '  pulled %s:%s\n' "$IMAGE" "$commit"

# remote.sh knows images by their local name; the registry name is dropped so
# its cleanup sees one tag per release.
docker tag "$IMAGE:$commit" "coldforge-site:$commit"
docker rmi "$IMAGE:$commit" > /dev/null

exec bash "$DEPLOY_DIR/remote.sh" deploy-image "$commit"
