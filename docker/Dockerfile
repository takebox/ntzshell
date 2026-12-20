# syntax=docker/dockerfile:latest

# Git: git version 2.30.2
# /etc/os-release: Alpine Linux v3.20
# Kernel: Linux ca3abedc4fb1 5.17.15-76051715-generic #202206141358~1655919116~22.04~1db9e34 SMP PREEMPT Wed Jun 22 19 x86_64 Linux
# Build cmd: docker build --no-cache . -t ntzshell:latest
# Other tags: ntzshell:latest-alpine, ntzshell
FROM alpine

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

RUN echo '/usr/bin/ntz' >> /etc/shells \
    && adduser -D -s /usr/bin/ntz ntzshell \
    && mkdir -p /home/ntzshell/.config/ntzshell/ \
    && cd /tmp \
    && wget -qO - ${RELEASE_QUERY_API} \
    | grep browser_download_url \
    | cut -d '"' -f 4 \
    | grep ${ARCH}-unknown-linux-musl \
    | xargs -I{} wget {} \
    && mkdir ntz-latest && tar xvf ntz-*.tar.gz --directory=ntz-latest \
    && cp -aR ntz-latest/**/* /usr/bin/ \
    # Setup default config file for ntzshell
    && cd /home/ntzshell/.config/ntzshell \
    && chmod +x /usr/bin/ntz \
    && chown -R ntzshell:ntzshell /home/ntzshell/.config/ntzshell \
    # Reset Ntzshell config to default
    && su -c 'config reset -w' ntzshell \
    && ls /usr/bin/ntz_plugin* \
    | xargs -I{} su -c 'plugin add {}' ntzshell \
    && rm -rf /tmp/*

USER ntzshell

WORKDIR /home/ntzshell

ENTRYPOINT ["ntz"]
