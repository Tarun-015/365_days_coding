#!/usr/bin/env bash

name="Tarun"
day=288

cat <<EOF
Hello $name,
This is day $day.
Variables are expanded inside an unquoted here-document.
EOF

cat <<'EOF'
In a quoted here-document nothing is expanded: $name stays as $name.
EOF
