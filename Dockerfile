FROM rust:bookworm as builder

WORKDIR /operator
COPY . /operator

RUN cd operator; cargo build --release 


FROM debian:bookworm-slim

RUN apt-get update && apt-get upgrade && apt-get install -y \
    libssl3 \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /operator/target/release/operator /usr/local/bin/operator

ENTRYPOINT ["/usr/local/bin/operator"]
