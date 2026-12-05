build:
    cargo build --release
    mkdir -p dist
    cp target/release/$(basename "$PWD") dist/

run: build
    ./dist/invoicer
