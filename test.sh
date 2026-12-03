#!/bin/sh

case "${1:-}" in
'')
    exec cargo test "y$(date +%Y)::day$(date +%d)" --release
    ;;
all)
    exec cargo test --release
    ;;
*)
    echo "Usage: $0 [all]" >&2
    exit 1
    ;;
esac
