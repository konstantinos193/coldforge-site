#!/usr/bin/env bash
# Blue/green swap for the coldforge.app container. deploy.sh copies this to the
# server and runs it there.
#
#   remote.sh deploy <commit>        build releases/<commit> into an image, start
#                                    it in the idle colour, move Traefik to it
#   remote.sh deploy-image <commit>  the same with coldforge-site:<commit> already
#                                    pulled (GitHub Actions, through ci-entry.sh)
#   remote.sh rollback               start the previous colour again, move
#                                    Traefik back
#   remote.sh status                 show what is live
#
# Two containers, coldforge-site-blue and coldforge-site-green, sit on Traefik's
# Docker network. One is live; the other is the previous release, stopped and
# kept for rollback. Traefik's file provider watches its dynamic folder, and the
# swap rewrites one file there (coldforge.yml), so Traefik never restarts.
#
# The server is shared with other live apps. This touches nothing of theirs:
# only the two containers, the coldforge-site images, DEPLOY_DIR and ROUTE.
#
# Order of a deploy, each step leaving the live release serving if it fails:
#   1. start the new container and wait until it answers directly
#   2. rewrite ROUTE, and wait until Traefik's API shows the new upstream and
#      HTTPS through Traefik answers; otherwise put the old ROUTE back
#   3. only then stop the old container (SIGTERM, so it drains)
set -euo pipefail

APP=coldforge-site
DEPLOY_DIR=${DEPLOY_DIR:-/opt/coldforge-site}
ROUTE=${ROUTE:-/etc/traefik/dynamic/coldforge.yml}
DOMAIN=${DOMAIN:-coldforge.app}
NETWORK=${NETWORK:-riser}
TRAEFIK=${TRAEFIK:-traefik}
TRAEFIK_API_PORT=${TRAEFIK_API_PORT:-8080}
ENV_FILE=${ENV_FILE:-/etc/coldforge/site.env}
# The site's own port, set by PORT in ENV_FILE.
PORT=3000
# Switch to /_cf/health once the deployed framework has it.
HEALTH_PATH=${HEALTH_PATH:-/}
KEEP_RELEASES=${KEEP_RELEASES:-3}
LOCK=/var/lock/coldforge-site-deploy.lock

say() { printf '  %s\n' "$*"; }
fail() {
    printf 'error: %s\n' "$*" >&2
    exit 1
}

other() {
    if [ "$1" = blue ]; then echo green; else echo blue; fi
}

# blue, green, legacy (the single coldforge-site container from before this
# script), or none.
live_colour() {
    local host
    host=$(sed -n 's|.*url: *"http://\([^:/"]*\):.*|\1|p' "$ROUTE" 2>/dev/null | head -1)
    case "$host" in
        "$APP-blue") echo blue ;;
        "$APP-green") echo green ;;
        "$APP") echo legacy ;;
        *) echo none ;;
    esac
}

container_ip() {
    docker inspect -f "{{(index .NetworkSettings.Networks \"$NETWORK\").IPAddress}}" "$1" 2>/dev/null
}

# Waits for a container to answer HEALTH_PATH with a 2xx, straight to its
# address on the network, before Traefik is pointed at it.
wait_ready() {
    local name=$1 ip
    for _ in $(seq 1 30); do
        if [ "$(docker inspect -f '{{.State.Running}}' "$name" 2>/dev/null)" != true ]; then
            say "$name is not running"
            return 1
        fi
        ip=$(container_ip "$name" || true)
        if [ -n "$ip" ] && curl -fsS -o /dev/null --max-time 3 "http://$ip:$PORT$HEALTH_PATH" 2>/dev/null; then
            say "$name answers on $HEALTH_PATH"
            return 0
        fi
        sleep 1
    done
    say "$name did not answer on $HEALTH_PATH within 30s"
    return 1
}

# Replaces ROUTE in one rename. The temporary file has no .yml extension, so
# Traefik ignores it while it is being written.
install_route() {
    local tmp
    tmp=$(mktemp "$(dirname "$ROUTE")/.coldforge.next.XXXXXX")
    cat "$1" > "$tmp"
    chmod 0644 "$tmp"
    mv -f "$tmp" "$ROUTE"
}

write_route() {
    local name=$1 file="$DEPLOY_DIR/coldforge.yml.next"
    cat > "$file" <<EOF
# Traefik route for coldforge.app. Written by deploy/remote.sh in
# github.com/konstantinos193/coldforge-site on $(date -u '+%d/%m/%Y %H:%M UTC').
# The next deploy rewrites it; do not edit by hand.
#
# Live: $name. The other colour is the previous release, stopped, for rollback.
# Coldforge sets its own Cache-Control, so only the shared headers and
# compression are added here.

http:
  routers:
    $APP:
      rule: "Host(\`$DOMAIN\`)"
      service: $APP
      middlewares:
        - headers-app
        - compress
  services:
    $APP:
      loadBalancer:
        servers:
          - url: "http://$name:$PORT"
EOF
    install_route "$file"
    rm -f "$file"
}

traefik_api() {
    local ip
    ip=$(container_ip "$TRAEFIK") || return 1
    curl -fsS --max-time 3 "http://$ip:$TRAEFIK_API_PORT/api/http/$1" 2>/dev/null
}

route_loaded() {
    traefik_api "services/$APP@file" | grep -qF "\"url\":\"http://$1:$PORT\"" &&
        traefik_api "routers/$APP@file" | grep -qF '"status":"enabled"'
}

restore_route() {
    if [ -f "$DEPLOY_DIR/coldforge.yml.prev" ]; then
        install_route "$DEPLOY_DIR/coldforge.yml.prev"
        say "previous route restored"
    else
        rm -f "$ROUTE"
        say "route removed (there was none before)"
    fi
}

# Points Traefik at a running, ready container and proves it took.
switch_to() {
    local name=$1 status=""
    rm -f "$DEPLOY_DIR/coldforge.yml.prev"
    if [ -f "$ROUTE" ]; then
        cp -p "$ROUTE" "$DEPLOY_DIR/coldforge.yml.prev"
    fi
    write_route "$name"
    for _ in $(seq 1 20); do
        route_loaded "$name" && break
        sleep 1
    done
    if ! route_loaded "$name"; then
        say "Traefik did not load the route to $name within 20s"
        docker logs --tail 10 "$TRAEFIK" 2>&1 | sed 's/^/    /' || true
        restore_route
        return 1
    fi
    say "Traefik routes $DOMAIN to $name"
    for _ in 1 2 3 4 5; do
        status=$(curl -s -o /dev/null -w '%{http_code}' --max-time 10 \
            --resolve "$DOMAIN:443:127.0.0.1" "https://$DOMAIN$HEALTH_PATH" || true)
        case "$status" in
            2??)
                say "https://$DOMAIN$HEALTH_PATH answers $status through Traefik"
                return 0
                ;;
        esac
        sleep 2
    done
    say "https://$DOMAIN$HEALTH_PATH answers ${status:-nothing} through Traefik"
    restore_route
    return 1
}

take_lock() {
    exec 9>"$LOCK"
    flock -w 600 9 || fail "another deploy of $APP held the lock for 10 minutes"
}

# The box is shared: do not add a container while it is already paging.
wait_for_memory() {
    local full waited=0
    [ -r /proc/pressure/memory ] || return 0
    while :; do
        full=$(sed -n 's/^full .*avg60=\([0-9]*\).*/\1/p' /proc/pressure/memory)
        [ "${full:-0}" -lt 25 ] && return 0
        if [ "$waited" -ge 180 ]; then
            say "memory pressure still ${full}% after 180s, going ahead"
            return 0
        fi
        [ "$waited" -eq 0 ] && say "memory pressure ${full}%, waiting for it to settle"
        sleep 15
        waited=$((waited + 15))
    done
}

record() {
    printf '%s %s %s %s\n' "$(date -u '+%Y-%m-%dT%H:%M:%SZ')" "$@" >> "$DEPLOY_DIR/deploys.log"
}

in_list() {
    local want=$1 item
    shift
    for item in "$@"; do
        [ "$item" = "$want" ] && return 0
    done
    return 1
}

# Keeps the images both colours use (live and rollback) plus the newest
# KEEP_RELEASES uploads from deploy.sh. An image from CI has no release folder,
# so it goes once neither colour runs it.
prune() {
    local used keep=() dir tag
    # shellcheck disable=SC2207
    used=($(docker ps -a --filter "name=^$APP-(blue|green)\$" --format '{{.Image}}' | sed "s|^$APP:||"))
    # Release folders are named by commit, so plain ls is safe here.
    if [ -d "$DEPLOY_DIR/releases" ]; then
        # shellcheck disable=SC2207,SC2012
        keep=($(ls -1t "$DEPLOY_DIR/releases" | head -n "$KEEP_RELEASES"))
    fi
    for dir in "$DEPLOY_DIR"/releases/*/; do
        tag=$(basename "$dir")
        in_list "$tag" "${used[@]}" "${keep[@]}" || rm -rf "$dir"
    done
    for tag in $(docker images "$APP" --format '{{.Tag}}'); do
        if ! in_list "$tag" "${used[@]}" "${keep[@]}"; then
            docker rmi "$APP:$tag" > /dev/null 2>&1 && say "removed image $APP:$tag"
        fi
    done
    return 0
}

check_commit() {
    [[ $1 =~ ^[0-9a-f]{7,40}$ ]] || fail "not a commit: $1"
}

# From deploy.sh: build the image here from the uploaded binary, then swap.
deploy() {
    local commit=$1 release="$DEPLOY_DIR/releases/$1"
    check_commit "$commit"
    [ -f "$release/site" ] && [ -f "$release/Dockerfile" ] || fail "$release has no site binary and Dockerfile"
    take_lock
    wait_for_memory

    docker build --quiet -t "$APP:$commit" "$release" > /dev/null
    say "image $APP:$commit built"
    swap "$commit" deploy
}

# From ci-entry.sh: the image was built by GitHub Actions and is already pulled
# and tagged $APP:<commit>.
deploy_image() {
    local commit=$1
    check_commit "$commit"
    docker image inspect "$APP:$commit" > /dev/null 2>&1 || fail "no image $APP:$commit on this server"
    take_lock
    wait_for_memory
    swap "$commit" ci-deploy
}

# Starts $APP:<commit> in the idle colour, moves Traefik to it, stops the old
# one. Each step leaves the live release serving if it fails.
swap() {
    local commit=$1 how=$2 live old new
    live=$(live_colour)
    case "$live" in
        blue | green) old=$APP-$live new=$APP-$(other "$live") ;;
        legacy) old=$APP new=$APP-blue ;;
        none) old="" new=$APP-blue ;;
    esac
    say "live: ${old:-nothing}; starting $new"

    # The idle colour holds the release before the live one; it gives way now.
    docker rm -f "$new" > /dev/null 2>&1 || true
    docker run -d --name "$new" --network "$NETWORK" --restart unless-stopped \
        --memory 128m --memory-swap 128m --cpus 0.5 --pids-limit 256 \
        --read-only --cap-drop ALL --security-opt no-new-privileges \
        --env-file "$ENV_FILE" \
        --label "org.opencontainers.image.revision=$commit" \
        "$APP:$commit" > /dev/null

    if ! wait_ready "$new"; then
        docker logs --tail 30 "$new" 2>&1 | sed 's/^/    /' || true
        docker rm -f "$new" > /dev/null
        fail "$commit did not start; ${old:-nothing} is still live"
    fi
    if ! switch_to "$new"; then
        docker rm -f "$new" > /dev/null
        fail "Traefik did not take $new; ${old:-nothing} is still live"
    fi

    if [ -n "$old" ]; then
        docker stop -t 15 "$old" > /dev/null
        say "stopped $old (kept for rollback)"
    fi
    # First run of this script: the old single container becomes the stopped
    # other colour, so rollback works from the start.
    if [ "$live" = legacy ]; then
        docker rename "$APP" "$APP-green"
        say "renamed $APP to $APP-green"
    fi

    record "$how" "$commit" "$new"
    prune
    say "done: $DOMAIN serves $commit from $new"
}

rollback() {
    local live current previous
    take_lock
    live=$(live_colour)
    case "$live" in
        blue | green) ;;
        *) fail "the route points at $live; rollback needs a blue/green deploy first" ;;
    esac
    current=$APP-$live
    previous=$APP-$(other "$live")
    docker inspect "$previous" > /dev/null 2>&1 || fail "$previous does not exist, nothing to roll back to"

    docker start "$previous" > /dev/null
    if ! wait_ready "$previous" || ! switch_to "$previous"; then
        docker stop -t 15 "$previous" > /dev/null || true
        fail "rollback failed; $current is still live"
    fi
    docker stop -t 15 "$current" > /dev/null
    say "stopped $current (run rollback again to return to it)"
    record rollback "$(docker inspect -f '{{.Config.Image}}' "$previous" | sed "s|^$APP:||")" "$previous"
}

status() {
    say "route: $(live_colour)"
    docker ps -a --filter "name=^$APP" --format 'table {{.Names}}\t{{.Image}}\t{{.Status}}' | sed 's/^/  /'
    if [ -f "$DEPLOY_DIR/deploys.log" ]; then
        say "recent:"
        tail -n 5 "$DEPLOY_DIR/deploys.log" | sed 's/^/    /'
    fi
}

case "${1:-}" in
    deploy) deploy "${2:?usage: remote.sh deploy <commit>}" ;;
    deploy-image) deploy_image "${2:?usage: remote.sh deploy-image <commit>}" ;;
    rollback) rollback ;;
    status) status ;;
    *) fail "usage: remote.sh deploy <commit> | deploy-image <commit> | rollback | status" ;;
esac
