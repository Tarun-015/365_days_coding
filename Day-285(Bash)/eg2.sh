#!/usr/bin/env bash
# -e: exit on error   -u: error on unset variables   -o pipefail: a pipeline fails if any part fails
set -euo pipefail

echo "Step 1: runs"

# A failing command inside an if or with || does not stop the script
if ! ls /missing 2>/dev/null; then
    echo "Step 2: handled a failure safely"
fi

result=$( (false | true) && echo ok || echo "pipeline failed" )
echo "Step 3: with pipefail, 'false | true' -> $result"

# Unset variables stop the script under -u, so give defaults explicitly
echo "Step 4: OPTIONAL is '${OPTIONAL:-not set}'"
echo "Done"
