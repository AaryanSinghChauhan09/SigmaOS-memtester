#!/usr/bin/env bash
# SigmaOS interconnect hook for SigmaOS-memtester.
set -euo pipefail
cmd="${1:-status}"
case "$cmd" in
  status) echo "memtester: $(command -v memtester || echo 'sigmaos build pending')" ;;
  *) echo "usage: tools-sigmaos.sh {status}" >&2; exit 2 ;;
esac
