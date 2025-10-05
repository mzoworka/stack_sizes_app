#!/bin/bash
set -e
source ~/.cargo/env
mkdir -p ./build
ls -l .
BUILD_SSH_PARAM=""
if [[ "${EASYCI_PULL_AUTH_SOCK}" ]]; then
    BUILD_SSH_PARAM="--ssh default=$EASYCI_PULL_AUTH_SOCK"
fi

cargo clean -r
SSH_AUTH_SOCK=$EASYCI_PULL_AUTH_SOCK cargo build --release

cp ./target/release/stack_sizes_app ./build/stack_sizes_app

cargo clean -r
