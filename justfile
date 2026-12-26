set shell := ["bash", "-euo", "pipefail", "-c"]
set dotenv-load
set dotenv-filename := ".env"
set positional-arguments
set quiet := false

repo_dir := justfile_directory()

default:
    @just --list

check-requirements:
    rustup --version
    cargo --version
    terraform --version
    aws --version

install: check-requirements
    rustup target add wasm32-unknown-unknown
    cargo install --locked trunk

start:
    trunk serve --open

dist:
    trunk build --release

start-dist:
    trunk serve --open