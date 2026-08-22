#!/bin/bash

docker-compose up -d
echo "Waiting for database to be ready..."
sleep 10
cargo test