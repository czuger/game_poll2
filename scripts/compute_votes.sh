#!/bin/bash
# Usage: compute_votes.sh <base_directory> (the checkout, built with cargo build --release)

if [ $# -eq 0 ]; then
    echo "Usage: $0 <base_directory>"
    exit 1
fi

BASE_DIR="$1"

if [ ! -d "$BASE_DIR" ]; then
    echo "Error: Directory '$BASE_DIR' does not exist"
    exit 1
fi

cd "$BASE_DIR" && ./target/release/compute_votes
