#!/usr/bin/env bash
set -e

ROOT="$(cd "$(dirname "$0")" && pwd)"

if [ "$1" = "run" ] && { [ "$2" = "web" ] || { [ -z "$2" ] && [ -f index.html ]; }; }; then
    cd "$ROOT/web_app"
    exec trunk serve
fi

exec cargo "$@"
