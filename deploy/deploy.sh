#!/usr/bin/env bash
# Deploy this site to coldforge.app.
#
#   deploy/deploy.sh [REF]     build REF (default origin/main) and ship it
#   deploy/deploy.sh rollback  go back to the previous release
#   deploy/deploy.sh status    show what is live
#   deploy/deploy.sh visits [DAYS]
#                              people and bots per day, from Traefik's access
#                              log (no IPs are logged); default 7 days
#   deploy/deploy.sh install-ci PUBKEY
#                              let GitHub Actions deploy (.github/workflows/
#                              deploy.yml): install ci-entry.sh and remote.sh,
#                              and allow PUBKEY to run ci-entry.sh and nothing
#                              else. Run again after changing either script.
#
# Normally main deploys itself once CI passes; this script is for a given
# commit, for rollback, and for when GitHub Actions is down.
#
# The binary is built on this machine as a static musl executable, never on the
# server: that server has one CPU and runs other live apps. The build happens in
# a separate checkout (BUILD_DIR) at the exact commit, so local edits never ship
# and the image tag always names a real commit. The binary, the Dockerfile and
# remote.sh are copied to the server and remote.sh does the blue/green swap
# behind Traefik (see the comment at its top).
#
# Settings come from the environment or from .env next to this script
# (gitignored, see .env.example):
#   DEPLOY_HOST     ssh destination, such as root@203.0.113.7   (required)
#   DEPLOY_SSH_KEY  private key for it                           (optional)
#   DEPLOY_DIR      release folder on the server                 (/opt/coldforge-site)
#   BUILD_DIR       build checkout on this machine               (cf-site-build beside the repo)
#   SITE_URL        checked once the swap is done                (https://coldforge.app)
set -euo pipefail

HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
REPO=$(git -C "$HERE" rev-parse --show-toplevel)
if [ -f "$HERE/.env" ]; then
    set -a
    # shellcheck disable=SC1091
    . "$HERE/.env"
    set +a
fi

: "${DEPLOY_HOST:?set DEPLOY_HOST (user@host) in the environment or in $HERE/.env}"
DEPLOY_DIR=${DEPLOY_DIR:-/opt/coldforge-site}
# A short path on purpose: deep paths break link.exe for build scripts on Windows.
BUILD_DIR=${BUILD_DIR:-$(dirname "$REPO")/cf-site-build}
SITE_URL=${SITE_URL:-https://coldforge.app}
TARGET=x86_64-unknown-linux-musl

SSH_OPTS=(-o BatchMode=yes -o ConnectTimeout=15)
if [ -n "${DEPLOY_SSH_KEY:-}" ]; then
    SSH_OPTS+=(-i "$DEPLOY_SSH_KEY")
fi

# Commands are built here on purpose and run in the server's shell.
on_server() {
    # shellcheck disable=SC2029
    ssh "${SSH_OPTS[@]}" "$DEPLOY_HOST" "$@"
}

step() {
    printf '\n== %s\n' "$*"
}

build() {
    local ref=$1 sha
    step "Resolve $ref"
    git -C "$REPO" fetch --quiet origin
    sha=$(git -C "$REPO" rev-parse --verify --quiet "$ref^{commit}") || {
        echo "error: $ref is not a commit" >&2
        exit 1
    }
    COMMIT=$(git -C "$REPO" rev-parse --short=7 "$sha")
    if ! git -C "$REPO" merge-base --is-ancestor "$sha" origin/main; then
        echo "warning: $COMMIT is not on origin/main"
    fi
    git -C "$REPO" log -1 --format='%h %s' "$sha"

    step "Build $COMMIT for $TARGET in $BUILD_DIR"
    # This checkout belongs to the script: it is forced to the commit and
    # cleaned every time, so do not edit in it. target/ is kept for speed.
    if [ -e "$BUILD_DIR/.git" ]; then
        git -C "$BUILD_DIR" checkout --quiet --force --detach "$sha"
        git -C "$BUILD_DIR" clean -fdq
    else
        git -C "$REPO" worktree add --detach "$BUILD_DIR" "$sha"
    fi
    if ! rustup target list --installed | grep -qx "$TARGET"; then
        rustup target add "$TARGET"
    fi
    # With an explicit --target, RUSTFLAGS reaches only the target build, so
    # build scripts and proc macros still link natively.
    (cd "$BUILD_DIR" && RUSTFLAGS="-C linker=rust-lld -C target-feature=+crt-static" \
        cargo build --locked --release -p site --target "$TARGET")

    BINARY="$BUILD_DIR/target/$TARGET/release/site"
    if [ "$(head -c 4 "$BINARY" | tail -c 3)" != ELF ]; then
        echo "error: $BINARY is not a Linux executable" >&2
        exit 1
    fi
    echo "built $(du -h "$BINARY" | cut -f1) $BINARY"
}

ship() {
    local release="$DEPLOY_DIR/releases/$COMMIT"
    step "Upload to $DEPLOY_HOST:$release"
    on_server "mkdir -p '$release'"
    scp -q "${SSH_OPTS[@]}" "$BINARY" "$HERE/Dockerfile" "$HERE/remote.sh" "$HERE/ci-entry.sh" "$DEPLOY_HOST:$release/"
    on_server "install -m 0755 '$release/remote.sh' '$DEPLOY_DIR/remote.sh' &&
        install -m 0755 '$release/ci-entry.sh' '$DEPLOY_DIR/ci-entry.sh'"

    step "Swap on the server"
    on_server "bash '$DEPLOY_DIR/remote.sh' deploy '$COMMIT'"
}

# The CI key's line in root's authorized_keys: restrict turns off forwarding
# and the pty, command= replaces whatever the client asks for with ci-entry.sh.
# Any earlier line for the same key comment is replaced, so this can be rerun
# to rotate the key.
install_ci() {
    local pubkey=$1 key
    [ -f "$pubkey" ] || {
        echo "error: no public key at $pubkey" >&2
        exit 1
    }
    key=$(head -n 1 "$pubkey")
    case "$key" in
        ssh-ed25519\ *) ;;
        *)
            echo "error: $pubkey is not an ssh-ed25519 public key" >&2
            exit 1
            ;;
    esac
    key="$(echo "$key" | cut -d' ' -f1,2) coldforge-site-ci"

    step "Install ci-entry.sh and remote.sh in $DEPLOY_DIR"
    on_server "mkdir -p '$DEPLOY_DIR'"
    scp -q "${SSH_OPTS[@]}" "$HERE/remote.sh" "$HERE/ci-entry.sh" "$DEPLOY_HOST:$DEPLOY_DIR/"
    on_server "chmod 0755 '$DEPLOY_DIR/remote.sh' '$DEPLOY_DIR/ci-entry.sh'"

    step "Allow the CI key to run ci-entry.sh only"
    on_server "set -e
        f=/root/.ssh/authorized_keys
        touch \"\$f\" && chmod 600 \"\$f\"
        grep -v ' coldforge-site-ci\$' \"\$f\" > \"\$f.new\" || true
        echo 'restrict,command=\"$DEPLOY_DIR/ci-entry.sh\" $key' >> \"\$f.new\"
        chmod 600 \"\$f.new\" && mv \"\$f.new\" \"\$f\"
        grep -c ' coldforge-site-ci\$' \"\$f\" | sed 's/^/  CI key lines: /'"
}

check_public() {
    step "Check $SITE_URL"
    curl -sS -o /dev/null -w "HTTP %{http_code} in %{time_total}s over HTTP/%{http_version}\n" "$SITE_URL/"
}

case "${1:-origin/main}" in
    status)
        on_server "bash '$DEPLOY_DIR/remote.sh' status"
        ;;
    rollback)
        on_server "bash '$DEPLOY_DIR/remote.sh' rollback"
        check_public
        ;;
    install-ci)
        install_ci "${2:?usage: deploy/deploy.sh install-ci <public key file>}"
        ;;
    visits)
        on_server "bash '$DEPLOY_DIR/remote.sh' visits '${2:-7}'"
        ;;
    -h | --help)
        sed -n '2,30p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
        ;;
    *)
        build "${1:-origin/main}"
        ship
        check_public
        ;;
esac
