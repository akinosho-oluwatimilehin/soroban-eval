FROM rust:1-slim
ENV CARGO_TARGET_DIR=/opt/target
# The Stellar CLI builds contracts for deployment. Take new checksums from its release page.
ARG STELLAR_CLI=30.1.0
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl libdbus-1-3 libudev1 \
    && rm -rf /var/lib/apt/lists/* \
    && case "$(uname -m)" in \
         x86_64) sum=3b63e324c205273d06bced9a629b8b797b39bd160c75badfc261cebf0fcba67b ;; \
         aarch64) sum=d2cd5fae943762bd0546e76c533e73e6948d1e6bd6f07b64d5dd016cce88eb4f ;; \
       esac \
    && curl -fsSL -o /tmp/cli.tar.gz "https://github.com/stellar/stellar-cli/releases/download/v$STELLAR_CLI/stellar-cli-$STELLAR_CLI-$(uname -m)-unknown-linux-gnu.tar.gz" \
    && echo "$sum  /tmp/cli.tar.gz" | sha256sum -c - \
    && tar -xzf /tmp/cli.tar.gz -C /usr/local/bin stellar && rm /tmp/cli.tar.gz \
    && rustup target add wasm32v1-none
# Download and compile dependencies now, so grading can run with no network.
COPY tasks/001-timelock-vault/Cargo.toml tasks/001-timelock-vault/Cargo.lock /opt/deps/
RUN mkdir /opt/deps/src && printf '#![no_std]\nuse soroban_sdk as _;\n' > /opt/deps/src/lib.rs \
    && cd /opt/deps && cargo fetch --locked && cargo test --locked --no-run \
    && stellar contract build --locked \
    && useradd --create-home grader \
    && chmod -R a+rwX /opt/target /usr/local/cargo
ENV CARGO_NET_OFFLINE=true
USER grader
