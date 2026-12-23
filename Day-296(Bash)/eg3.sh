#!/usr/bin/env bash
# An ERR trap reports which line and command failed.
# Note: Bash does NOT fire ERR for commands inside if, while, && or || conditions,
# so the failing job below runs as its own script.

dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT

cat > "$dir/job.sh" <<'END_JOB'
#!/usr/bin/env bash
set -Eeuo pipefail

on_error() {
    local code=$? line=$1
    echo "ERROR: status $code on line $line while running: $BASH_COMMAND" >&2
}
trap 'on_error $LINENO' ERR

load_data() {
    echo "loading data..."
    ls /definitely/missing/data.csv > /dev/null 2>&1
    echo "this line never runs"
}

echo "step 1 ok"
load_data
END_JOB

bash "$dir/job.sh" || echo "job.sh exited with status $?; the ERROR line above shows where it failed"
