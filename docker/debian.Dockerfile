# syntax=docker/dockerfile:latest

# Git: git version 2.46.0
# /etc/os-release: Debian GNU/Linux 12 (bookworm)
# Kernel: Linux 8aa16b289a9f 5.15.153.1-microsoft-standard-WSL2 #1 SMP Fri Mar 29 23:14:13 UTC 2024 x86_64 GNU/Linux
# Build cmd: docker build --no-cache --file debian.Dockerfile . -t ntzshell:latest
# Other tags: ntzshell:latest-debian
FROM debian:bookworm-slim

ARG TARGETARCH
ARG ARCH=${TARGETARCH/arm64/aarch64}
ARG ARCH=${ARCH/arm/armv7}
ARG ARCH=${ARCH/amd64/x86_64}

ARG BUILD_REF
ARG BUILD_DATE
ARG RELEASE_QUERY_API="https://api.github.com/repos/ntzshell/ntzshell/releases/latest"

LABEL maintainer="The Ntzshell Project Developers" \
    org.opencontainers.image.licenses="MIT" \
    org.opencontainers.image.title="Ntzshell" \
    org.opencontainers.image.created=$BUILD_DATE \
    org.opencontainers.image.revision=$BUILD_REF \
    org.opencontainers.image.authors="The Ntzshell Project Developers" \
    org.opencontainers.image.vendor="Ntzshell Project" \
    org.opencontainers.image.description="A new type of shell" \
    org.opencontainers.image.source="https://github.com/ntzshell/ntzshell" \
    org.opencontainers.image.documentation="https://www.ntzshell.sh/book/"

RUN apt update && apt install -y wget \
    && cd /tmp \
    && wget -qO - ${RELEASE_QUERY_API} \
    | grep browser_download_url \
    | cut -d '"' -f 4 \
    | grep ${ARCH}-unknown-linux-gnu \
    | xargs -I{} wget -q {} \
    && mkdir ntz-latest && tar xvf ntz-*.tar.gz --directory=ntz-latest \
    && cp -aR ntz-latest/**/* /usr/bin/ \
    #  Setup ntzshell user
    && echo '/usr/bin/ntz' >> /etc/shells \
    && useradd -p '' -s /usr/bin/ntz ntzshell \
    && mkdir -p /home/ntzshell/.config/ntzshell/ \
    # Setup default config file for ntzshell
    && cd /home/ntzshell/.config/ntzshell \
    && chmod +x /usr/bin/ntz \
    && chown -R ntzshell:ntzshell /home/ntzshell/.config/ntzshell \
    # Reset Ntzshell config to default
    && su -c 'config reset -w' ntzshell \
    && ls /usr/bin/ntz_plugin* \
    | xargs -I{} su -c 'plugin add {}' ntzshell \
    && rm -rf /tmp/* \
    && rm -rf /var/lib/apt/lists/*

USER ntzshell

WORKDIR /home/ntzshell

ENTRYPOINT ["ntz"]
