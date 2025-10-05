#!/bin/bash
set -e

cwd=$(pwd)
cat > ./logs/build.json << EOF
{
    "used": true,
    "logs": [],
    "files": [],
    "result": 1
}
EOF

cd ..
. ./build.sh
result=$?
cd $cwd
cat > ./logs/build.json << EOF
{
    "used": true,
    "logs": [],
    "files": ["./build/stack_sizes_app"],
    "result": $result
}
EOF
