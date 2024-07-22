# Filler Game

## Overview
This project involves running a Filler game, an algorithmic competition where two robots place pieces on a grid according to specific rules. The goal is to occupy the largest surface area on the grid to win the game. This README provides instructions to build and test the project using Docker and Cargo.

## Prerequisites
- Docker
- Rust (Cargo)

## Building the docker image and run the container
First, navigate to the `docker_image` directory and build the Docker image:
```bash
cd docker_image
../solution/builder.sh
```

## Testing the Player Against Other Robots
```bash
  cd solution
  ./run.sh
```

## Notes
- Ensure that all necessary files (linux_game_engine, maps, and robots) are available in the expected directories.
- Adjust the commands if your file paths differ from the ones provided.

## Autor
[François P Diouf](https://learn.zone01dakar.sn/git/frdiouf)