#!/bin/sh

case "${1:-}" in
'')
    exec cargo test "y$(date +%Y)::"
    ;;
all)
    exec cargo test
    ;;
*)
    echo "Usage: $0 [all]" >&2
    exit 1
    ;;
esac
