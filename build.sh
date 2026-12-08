#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p out cache
docker build --platform linux/arm64 -t harbouros-builder .
docker run --rm --privileged --platform linux/arm64 \
    -v "$PWD:/src:ro" -v "$PWD/out:/out" -v "$PWD/cache:/cache" \
    harbouros-builder /out/rootfs.tar
