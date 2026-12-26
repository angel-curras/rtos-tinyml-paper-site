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
    jq --version

install: check-requirements
    rustup target add wasm32-unknown-unknown
    cargo install --locked trunk miniserve

start port="8080":
    trunk serve --open --port {{port}}

dist:
    trunk build --release

start-dist port="8080" interface="127.0.0.1":
    miniserve "{{repo_dir}}/dist" --index index.html --port {{port}} --interfaces {{interface}}

serve: dist start-dist

clean:
    trunk clean

deploy:
    terraform -chdir="{{repo_dir}}/terraform" apply -auto-approve

release: clean dist deploy
