# Imagen multi-etapa: builder Alpine (musl) + runtime mínimo.
# El audio en vivo es opcional; solo se instala ALSA cuando FEATURES incluye `live`.

ARG FEATURES=

FROM rust:1.93-alpine AS builder
ARG FEATURES
RUN apk add --no-cache musl-dev pkgconf \
    && if [ -n "$FEATURES" ]; then apk add --no-cache alsa-lib-dev; fi
WORKDIR /src
COPY . .
RUN if [ -n "$FEATURES" ]; then \
        cargo build --locked --release -p codetune-cli --features "$FEATURES"; \
    else \
        cargo build --locked --release -p codetune-cli; \
    fi

FROM alpine:3.20
ARG FEATURES
RUN if [ -n "$FEATURES" ]; then apk add --no-cache alsa-lib; fi \
    && adduser -D -u 1000 codetune
COPY --from=builder /src/target/release/codetune /usr/local/bin/codetune
USER codetune
WORKDIR /work
ENTRYPOINT ["codetune"]
