#!/bin/bash
clear
cargo build --release
clear
echo "running game"
../linux_game_engine -f ../maps/map01 -p2 target/release/solution -p1 ../linux_robots/terminator

