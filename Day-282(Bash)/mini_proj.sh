#!/usr/bin/env bash
# Log File Analyzer
# Usage: bash mini_proj.sh [access.log] [slow_ms]
set -euo pipefail

SLOW_MS_DEFAULT=800

usage() {
    cat <<EOF
Usage: $0 [LOG_FILE] [SLOW_MS]
  LOG_FILE  access log with lines: IP DATE METHOD PATH STATUS RESPONSE_MS
            (a sample log is generated if omitted)
  SLOW_MS   threshold for slow requests in milliseconds (default: $SLOW_MS_DEFAULT)
EOF
}

make_sample_log() {
    local out=$1
    local ips=(10.0.0.1 10.0.0.2 10.0.0.3 192.168.1.7 172.16.0.9 10.0.0.1 10.0.0.1)
    local paths=(/ /login /api/predict /api/predict /products /cart /api/health /checkout)
    local statuses=(200 200 200 200 200 201 304 404 500 200)
    local i ip path status ms
    RANDOM=42
    for ((i = 0; i < 300; i++)); do
        ip=${ips[RANDOM % ${#ips[@]}]}
        path=${paths[RANDOM % ${#paths[@]}]}
        status=${statuses[RANDOM % ${#statuses[@]}]}
        ms=$((40 + RANDOM % 600))
        [[ $path == /api/predict ]] && ms=$((ms + RANDOM % 900))
        printf "%s 2026-12-20T%02d:%02d:00 GET %s %s %d\n" "$ip" $((i / 60 + 9)) $((i % 60)) "$path" "$status" "$ms"
    done > "$out"
}

section() {
    printf "\n== %s ==\n" "$1"
}

analyze() {
    local log=$1 slow=$2 label=$3
    local total unique errors

    total=$(wc -l < "$log")
    unique=$(awk '{print $1}' "$log" | sort -u | wc -l)
    errors=$(awk '$5 >= 400' "$log" | wc -l)

    echo "===== LOG REPORT: $label ====="
    echo "Total requests:  $total"
    echo "Unique visitors: $unique"
    awk -v e="$errors" -v t="$total" 'BEGIN { printf "Error rate:      %.1f%% (%d of %d)\n", 100 * e / t, e, t }'

    section "Status codes"
    awk '{print $5}' "$log" | sort | uniq -c | sort -rn | awk '{ printf "  %s  %4d\n", $2, $1 }'

    section "Top 5 endpoints"
    awk '{print $4}' "$log" | sort | uniq -c | sort -rn | head -5 | awk '{ printf "  %-14s %4d\n", $2, $1 }'

    section "Top 3 IP addresses"
    awk '{print $1}' "$log" | sort | uniq -c | sort -rn | head -3 | awk '{ printf "  %-14s %4d\n", $2, $1 }'

    section "Response time"
    awk '{ s += $6; if ($6 > m) m = $6 } END { printf "  Average: %.0f ms   Max: %d ms\n", s / NR, m }' "$log"

    section "Slow requests (> ${slow} ms) by endpoint"
    awk -v t="$slow" '$6 > t { c[$4]++ } END { for (p in c) printf "  %-14s %4d\n", p, c[p] }' "$log" | sort -k2 -rn
}

main() {
    if [[ ${1:-} == "-h" || ${1:-} == "--help" ]]; then
        usage
        exit 0
    fi

    local slow=${2:-$SLOW_MS_DEFAULT} label=""
    log=${1:-}   # global on purpose: the EXIT trap runs after main returns

    if ! [[ $slow =~ ^[0-9]+$ ]]; then
        echo "Error: SLOW_MS must be a whole number, got '$slow'" >&2
        exit 2
    fi

    if [[ -z $log ]]; then
        log=$(mktemp)
        trap 'rm -f "$log"' EXIT
        make_sample_log "$log"
        label="sample log (300 generated requests)"
    elif [[ ! -r $log ]]; then
        echo "Error: cannot read '$log'" >&2
        exit 1
    fi

    analyze "$log" "$slow" "${label:-$(basename "$log")}"
}

main "$@"
