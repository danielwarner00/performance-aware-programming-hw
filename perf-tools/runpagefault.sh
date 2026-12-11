#!/bin/bash

set -e

BINARY=page-fault
# BINARY=page-fault-once

cargo build --bin "$BINARY" --release
# perf stat -e page-faults -- target/release/page-fault ../haversine/pairs.json
# have to run with sudo to record kernel-mode page faults
sudo perf stat -e page-faults,minor-faults,major-faults -- target/release/"$BINARY" ../haversine/pairs.json
