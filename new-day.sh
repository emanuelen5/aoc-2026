#!/usr/bin/env bash

# Script to create a new day directory and optionally download the input
# Usage: ./new-day.sh <day_number>
# Example: ./new-day.sh 1

set -e

if [ -z "$1" ]; then
    echo "Usage: $0 <day_number>"
    echo "Example: $0 1"
    exit 1
fi

DAY=$(printf "%02d" "$1")
dayname="day$DAY"
DIR="inputs/$dayname"

if [ -d "$DIR" ]; then
    echo "Directory $DIR already exists!"
    exit 1
fi

echo "Creating directory structure for Day $DAY..."

# Create the day directory
mkdir -p "$DIR"
echo "✓ Created $DIR/"

# Copy template to the day directory
cp template.rs "src/$dayname.rs"

# Replace placeholder in the template
sed -i "s/dayXX/$dayname/g" "src/$dayname.rs"
echo "✓ Created src/$dayname.rs"

# Add module declaration to lib.rs
sed -i "s|// pub mod $dayname;|pub mod $dayname;|" src/lib.rs
sed -i '/BEGIN placeholder test/,/END placeholder test/d' src/lib.rs
sed -i "s|// \(.* run_day!($dayname,\)|\1|" src/main.rs
echo "✓ Updated src/lib.rs and src/main.rs"

# Create input.txt placeholder
touch "$DIR/input.txt"
echo "✓ Created $DIR/input.txt (empty)"

# Create empty example file
touch "$DIR/example1.txt"
echo "✓ Created $DIR/example1.txt"

# Stage the scaffolding so it is ready to commit
git add "src/$dayname.rs" "$DIR/example1.txt" src/lib.rs src/main.rs
echo "✓ Staged the new files and the src/lib.rs and src/main.rs changes"
echo ""

download-input() {
    local session
    session=$(cat .session)
    echo "Attempting to download input for day $1..."

    if curl -s -f -b "session=$session" "https://adventofcode.com/2026/day/$1/input" -o "$DIR/input.txt"; then
        echo "✓ Downloaded input to $DIR/input.txt"
    else
        echo "✗ Failed to download input. Please add it manually to $DIR/input.txt"
    fi

}

# Check if session cookie exists for downloading input
if [ ! -f ".session" ]; then
    echo "No .session file found. See readme how to set it up" >&2
else
    download-input "$1"
fi

echo ""
echo "Ready to start! Edit src/$dayname.rs and run:"
echo "  ./run-day.sh $1"
