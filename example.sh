#!/bin/sh

bin="./target/release/xks-dirs"

"${bin}" | bat --language=yaml
