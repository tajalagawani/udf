#!/bin/bash

# Urban Optimizer Development Server Script

set -e

PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$PROJECT_ROOT"

echo "Starting Urban Optimizer API in development mode..."

cd "$PROJECT_ROOT/api"

# Install dependencies if needed
if [ ! -d "node_modules" ]; then
    echo "Installing npm dependencies..."
    npm install
fi

# Start development server
npm run dev
