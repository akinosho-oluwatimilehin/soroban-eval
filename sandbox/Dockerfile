FROM rust:1-slim
ENV CARGO_TARGET_DIR=/opt/target
# Download and compile dependencies now, so grading can run with no network.
COPY tasks/001-timelock-vault/Cargo.toml tasks/001-timelock-vault/Cargo.lock /opt/deps/
RUN mkdir /opt/deps/src && touch /opt/deps/src/lib.rs \
    && cd /opt/deps && cargo test --locked --no-run \
    && useradd --create-home grader \
    && chmod -R a+rwX /opt/target /usr/local/cargo
USER grader
