#!/bin/bash
clear
cargo build --release
clear
echo "running game"
../linux_game_engine -f ../maps/map01 -p1 target/release/solution -p2 ../linux_robots/bender

