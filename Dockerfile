FROM debian:trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends mmdebstrap ca-certificates curl jq dpkg-dev && rm -rf /var/lib/apt/lists/*
WORKDIR /src
ENTRYPOINT ["bash", "/src/image/build-rootfs.sh"]
