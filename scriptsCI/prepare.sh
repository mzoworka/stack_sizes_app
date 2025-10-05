#!/bin/bash
set -e
cwd=$(pwd)
cat > ./logs/prepare.json << EOF
{
    "used": true,
    "logs": [],
    "files": [],
    "result": 1
}
EOF

result=$?
cd $cwd
cat > ./logs/prepare.json << EOF
{
    "used": true,
    "logs": [],
    "files": [],
    "result": $result
}
EOF
