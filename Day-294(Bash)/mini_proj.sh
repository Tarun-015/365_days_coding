#!/usr/bin/env bash
# System Health Monitor
# Usage: bash mini_proj.sh [-j] [-w WARN] [-c CRIT] [-m MOUNT]
set -euo pipefail

WARN=70
CRIT=90
MOUNT=/
JSON=false

usage() {
    cat <<EOF
Usage: $0 [-j] [-w WARN] [-c CRIT] [-m MOUNT]
  -j        print JSON instead of a text report
  -w WARN   warning threshold in percent (default $WARN)
  -c CRIT   critical threshold in percent (default $CRIT)
  -m MOUNT  filesystem to check (default $MOUNT)
Exit codes: 0 = all OK, 1 = warning, 2 = critical
EOF
}

cpu_usage() {
    local a b
    read -r -a a < <(grep '^cpu ' /proc/stat)
    sleep 0.5
    read -r -a b < <(grep '^cpu ' /proc/stat)
    # fields: user nice system idle iowait irq softirq steal
    local idle_a=$(( a[4] + a[5] )) idle_b=$(( b[4] + b[5] ))
    local total_a=0 total_b=0 i
    for i in 1 2 3 4 5 6 7 8; do
        total_a=$(( total_a + a[i] ))
        total_b=$(( total_b + b[i] ))
    done
    local dt=$(( total_b - total_a )) di=$(( idle_b - idle_a ))
    if (( dt == 0 )); then echo 0; else echo $(( 100 * (dt - di) / dt )); fi
}

mem_usage() {
    awk '/^MemTotal:/ {t = $2} /^MemAvailable:/ {a = $2} END { printf "%d", 100 * (t - a) / t }' /proc/meminfo
}

mem_detail() {
    awk '/^MemTotal:/ {t = $2} /^MemAvailable:/ {a = $2} END { printf "%.1f of %.1f GB used", (t - a) / 1048576, t / 1048576 }' /proc/meminfo
}

disk_usage() {
    df -P "$1" | awk 'NR == 2 { gsub("%", "", $5); print $5 }'
}

status() {
    local v=$1
    if (( v >= CRIT )); then echo "CRIT"
    elif (( v >= WARN )); then echo "WARN"
    else echo "OK"
    fi
}

top_processes() {
    ps -eo pid,comm,%mem --sort=-%mem 2>/dev/null | head -n 4 | tail -n 3
}

report_text() {
    local cpu=$1 mem=$2 disk=$3
    echo "===== SYSTEM HEALTH: $(hostname) at $(date '+%Y-%m-%d %H:%M:%S') ====="
    printf "%-8s %4s%%  %-4s\n" "CPU" "$cpu" "$(status "$cpu")"
    printf "%-8s %4s%%  %-4s  (%s)\n" "Memory" "$mem" "$(status "$mem")" "$(mem_detail)"
    printf "%-8s %4s%%  %-4s  (%s)\n" "Disk" "$disk" "$(status "$disk")" "$MOUNT"
    printf "%-8s %s\n" "Load" "$(cut -d' ' -f1-3 /proc/loadavg)"
    printf "%-8s %s\n" "Uptime" "$(awk '{ printf "%dh %dm", $1 / 3600, ($1 % 3600) / 60 }' /proc/uptime)"
    echo
    echo "Top processes by memory:"
    top_processes | awk '{ printf "  PID %-7s %-20s %s%%\n", $1, $2, $3 }'
    echo
    echo "Thresholds: WARN >= ${WARN}%, CRIT >= ${CRIT}%"
}

report_json() {
    local cpu=$1 mem=$2 disk=$3
    printf '{"time":"%s","cpu":{"pct":%d,"status":"%s"},"memory":{"pct":%d,"status":"%s"},"disk":{"mount":"%s","pct":%d,"status":"%s"},"load1":%s}\n' \
        "$(date -Iseconds)" "$cpu" "$(status "$cpu")" "$mem" "$(status "$mem")" \
        "$MOUNT" "$disk" "$(status "$disk")" "$(cut -d' ' -f1 /proc/loadavg)"
}

main() {
    local opt
    while getopts ":jw:c:m:h" opt; do
        case $opt in
            j) JSON=true ;;
            w) WARN=$OPTARG ;;
            c) CRIT=$OPTARG ;;
            m) MOUNT=$OPTARG ;;
            h) usage; exit 0 ;;
            *) usage >&2; exit 2 ;;
        esac
    done
    for v in "$WARN" "$CRIT"; do
        [[ $v =~ ^[0-9]+$ ]] && (( v <= 100 )) || { echo "Error: thresholds must be 0-100" >&2; exit 2; }
    done
    (( WARN < CRIT )) || { echo "Error: WARN must be below CRIT" >&2; exit 2; }
    [[ -r /proc/stat ]] || { echo "Error: /proc not available (Linux only)" >&2; exit 2; }
    df -P "$MOUNT" > /dev/null 2>&1 || { echo "Error: '$MOUNT' is not a valid mount point" >&2; exit 2; }

    local cpu mem disk
    cpu=$(cpu_usage)
    mem=$(mem_usage)
    disk=$(disk_usage "$MOUNT")

    if $JSON; then
        report_json "$cpu" "$mem" "$disk"
    else
        report_text "$cpu" "$mem" "$disk"
    fi

    local worst=0 v s
    for v in "$cpu" "$mem" "$disk"; do
        s=$(status "$v")
        [[ $s == CRIT ]] && worst=2
        [[ $s == WARN && $worst -lt 1 ]] && worst=1
    done
    exit "$worst"
}

main "$@"
