#!/usr/bin/env bash
# Run normally:        bash eg4.sh
# Run with tracing:    DEBUG=1 bash eg4.sh

if [[ ${DEBUG:-0} == 1 ]]; then
    export PS4='+ ${BASH_SOURCE##*/}:${LINENO}: ${FUNCNAME[0]:-main}(): '
    set -x
fi

log_debug() {
    [[ ${DEBUG:-0} == 1 ]] && echo "[debug] $*" >&2
    return 0
}

normalise() {
    local s=${1,,}
    log_debug "lower-cased '$1' to '$s'"
    echo "${s// /_}"
}

for raw in "Sales Report" "Model Results"; do
    echo "$raw -> $(normalise "$raw")"
done

echo
echo "Now the same script with DEBUG=1:"
if [[ ${DEBUG:-0} != 1 ]]; then
    DEBUG=1 bash "$0" 2>&1 | head -8
fi
