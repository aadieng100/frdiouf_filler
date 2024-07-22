#!/bin/bash
clear
build=0
while [[ $# -gt 0 ]]; do
    case $1 in
        -b|--build)
            build=1
            shift
            ;;
        *)
            echo "Unknown option: $1"
            exit 1
            ;;
    esac
done

if [ $build -eq 0 ]; then
    echo "building solution"
    cargo build --release
fi


echo "running game"

# Initialize counters
player1_wins=0
player2_wins=0

# Run the game multiple times and count wins/losses
for i in {0..9}
do
    result=$(../linux_game_engine -f ../maps/map01 -p1 target/release/solution -p2 ../linux_robots/terminator)
    
    # Check the result and update counters
    if echo "$result" | grep -q "Player1 won"; then
        ((player1_wins++))
    elif echo "$result" | grep -q "Player2 won"; then
        ((player2_wins++))
    fi
done

# Display the results
echo "Player1 wins: $player1_wins"
echo "Player2 wins: $player2_wins"

