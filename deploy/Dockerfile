# Multi-stage build of the relay. Base images are pinned by digest (multi-arch
# index); Dependabot proposes updates. Tag shown in the comment.
# rust:1-bookworm
FROM rust:1-bookworm@sha256:49b7b30d7c9511319995d1d5f6ad7a1859588064d6d8cb67dac487c548d71d86 AS build
RUN rustup target add x86_64-unknown-linux-musl && apt-get update && apt-get install -y --no-install-recommends musl-tools && rm -rf /var/lib/apt/lists/*
WORKDIR /src
COPY . .
RUN cargo build --locked --release -p voiddesk-relay --target x86_64-unknown-linux-musl

# gcr.io/distroless/static-debian12:nonroot
FROM gcr.io/distroless/static-debian12:nonroot@sha256:afa5c872c891853ca7fcf1f12c3edb23f7eeef36189728842dd51042ff57f7ab
COPY --from=build /src/target/x86_64-unknown-linux-musl/release/voiddesk-relay /voiddesk-relay
USER 65532:65532
EXPOSE 51981/tcp 51981/udp
ENTRYPOINT ["/voiddesk-relay"]
