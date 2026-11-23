# Multi-stage build of the relay. Pin base images by digest before the first real release.
FROM rust:1-bookworm AS build
RUN rustup target add x86_64-unknown-linux-musl && apt-get update && apt-get install -y --no-install-recommends musl-tools && rm -rf /var/lib/apt/lists/*
WORKDIR /src
COPY . .
RUN cargo build --locked --release -p voiddesk-relay --target x86_64-unknown-linux-musl

FROM gcr.io/distroless/static-debian12:nonroot
COPY --from=build /src/target/x86_64-unknown-linux-musl/release/voiddesk-relay /voiddesk-relay
USER 65532:65532
EXPOSE 51981/tcp 51981/udp
ENTRYPOINT ["/voiddesk-relay"]
