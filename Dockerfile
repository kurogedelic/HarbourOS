FROM debian:trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends mmdebstrap ca-certificates curl jq dpkg-dev git make gcc gcc-14 cpp gcc-14-for-host libc6-dev device-tree-compiler kmod bc bison flex libssl-dev libelf-dev python3 rsync cpio xz-utils zstd dosfstools mtools e2fsprogs fdisk && rm -rf /var/lib/apt/lists/*
WORKDIR /src
ENTRYPOINT ["bash", "/src/image/build-image.sh"]
