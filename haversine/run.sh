#!/bin/bash

set -e

cargo build --profile release-debug --bin haversine "$@"

time target/release-debug/haversine pairs.json
