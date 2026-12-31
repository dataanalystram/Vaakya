# Vaakya engine image: Rust server (TinyASR + captions-behind-you) + pinned ffmpeg 8.1 + font pack + MODNet.
# Build from the repo root:  docker build -f engine/Dockerfile -t vaakya-engine .
# Run:  docker run -p 8787:8787 -v /srv/vaakya/tinyasr:/models/tinyasr vaakya-engine
# TinyASR packs are mounted, not baked in (they are ~35 MB per language and change independently).

FROM rust:1-bookworm AS build
WORKDIR /src
COPY engine/ engine/
COPY fonts/ fonts/
RUN cd engine && cargo build --release -p vaakya-server --no-default-features --features tinyasr,matte \
 && cp target/release/vaakya-server /vaakya-server

FROM debian:bookworm-slim AS assets
RUN apt-get update -qq && apt-get install -y -qq --no-install-recommends ca-certificates curl xz-utils python3 \
 && rm -rf /var/lib/apt/lists/*
COPY scripts/fetch_ffmpeg.sh scripts/fetch_modnet.sh /tmp/
RUN bash /tmp/fetch_ffmpeg.sh /opt/ffmpeg && bash /tmp/fetch_modnet.sh /opt/modnet

FROM debian:bookworm-slim
RUN apt-get update -qq && apt-get install -y -qq --no-install-recommends ca-certificates tini \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --uid 10001 --home /data vaakya && mkdir -p /data /models/tinyasr && chown vaakya /data
COPY --from=build /vaakya-server /usr/local/bin/vaakya-server
COPY --from=assets /opt/ffmpeg/ffmpeg /opt/ffmpeg/ffprobe /usr/local/bin/
COPY --from=assets /opt/modnet/model.onnx /models/modnet.onnx
COPY fonts/ /opt/vaakya/fonts/
ENV VAAKYA_BIND=0.0.0.0:8787 \
    VAAKYA_ASR=tiny \
    VAAKYA_TINYASR_DIR=/models/tinyasr \
    VAAKYA_MATTE_MODEL=/models/modnet.onnx \
    VAAKYA_FONTS_DIR=/opt/vaakya/fonts \
    VAAKYA_FONT_CACHE=/data/font-cache \
    VAAKYA_DATA_DIR=/data/var \
    VAAKYA_REQUIRE_SIGNED=1
USER vaakya
WORKDIR /data
EXPOSE 8787
ENTRYPOINT ["/usr/bin/tini", "--", "/usr/local/bin/vaakya-server"]
