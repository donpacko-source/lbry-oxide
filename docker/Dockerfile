# Image für LBRY Oxide. Es baut selbst nichts, sondern nimmt die fertigen Programme aus dem Release-Lauf:
#   amd64/lbry-oxide   Linux x86-64
#   arm64/lbry-oxide   Raspberry Pi (64 Bit) und andere ARM64-Geräte
FROM debian:bookworm-slim
ARG TARGETARCH
ARG VERSION=dev
LABEL org.opencontainers.image.source="https://github.com/donpacko-source/lbry-oxide" \
      org.opencontainers.image.title="LBRY Oxide" \
      org.opencontainers.image.description="Node, app and wallet for the LBRY network, with its interface in your home network" \
      org.opencontainers.image.licenses="MIT" \
      org.opencontainers.image.version="${VERSION}"
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates curl tini \
 && rm -rf /var/lib/apt/lists/*
COPY ${TARGETARCH}/lbry-oxide /usr/local/bin/lbry-oxide
COPY start.sh /usr/local/bin/start.sh
ENV LBRY_DOCKER=1 LBRY_NO_BROWSER=1 LBRY_DATA_DIR=/data HOME=/data LBRY_UI_PASSWORD=
VOLUME /data
WORKDIR /data
HEALTHCHECK --interval=1m --timeout=10s --start-period=1m CMD curl -fsS -o /dev/null "http://127.0.0.1:${LBRY_UI_PORT:-5580}/api/home"
ENTRYPOINT ["tini", "--", "/usr/local/bin/start.sh"]
