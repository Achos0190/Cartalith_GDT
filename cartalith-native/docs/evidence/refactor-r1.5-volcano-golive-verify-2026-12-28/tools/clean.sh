#!/bin/bash
# removes the workspace's own crates from the quick profile of the shared target (cargo gives two worktrees one name for them and takes the other's for fresh)
export CARGO_TARGET_DIR=C:/cw/pile-target; cd C:/cw/pile/cartalith-native
cargo clean --config 'profile.quick.inherits="release"' --profile quick $(ls crates | sed 's/^/-p /') 2>&1 | tail -2
