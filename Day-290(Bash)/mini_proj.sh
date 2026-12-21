#!/usr/bin/env bash
# CSV Data Cleaning Pipeline
# Usage: bash mini_proj.sh [-o OUTPUT_DIR] [INPUT.csv]
set -euo pipefail

EXPECTED_HEADER="order_id,date,city,product,amount"
OUT_DIR=""
WORK=""

usage() {
    echo "Usage: $0 [-o OUTPUT_DIR] [INPUT.csv]   (uses a built-in messy sample if no input)"
}

make_sample() {
    cat > "$1" <<'EOF'
order_id,date,city,product,amount
1001,2026-12-01, Bengaluru ,Laptop,55000
1002,01/12/2026,MUMBAI,Mouse,450
1003,2026-12-02,delhi,Monitor,9500
1004,2026-12-02,Delhi,Keyboard,
1005,2026-12-03,Chennai,Laptop,abc
1002,01/12/2026,MUMBAI,Mouse,450
1006,03/12/2026,bengaluru,Mouse,499
1007,2026-12-04,Pune,Laptop,54000,EXTRA
1008,2026-12-04,  mumbai,Monitor,9800
1009,,Chennai,Keyboard,1200
1010,2026-12-05,Pune,Mouse,-50
EOF
}

validate_header() {
    local header
    header=$(head -n 1 "$1" | tr -d '\r')
    if [[ $header != "$EXPECTED_HEADER" ]]; then
        echo "Error: unexpected header: $header" >&2
        echo "Expected:                 $EXPECTED_HEADER" >&2
        exit 1
    fi
}

clean() {
    local input=$1 clean_out=$2 rejects=$3
    awk -F, -v OFS=, -v clean="$clean_out" -v rej="$rejects" '
    function trim(s) { gsub(/^[ \t\r]+|[ \t\r]+$/, "", s); return s }
    function title(s) { return toupper(substr(s, 1, 1)) tolower(substr(s, 2)) }
    NR == 1 { print > clean; print "line,reason," $0 > rej; next }
    {
        if (NF != 5) { print NR, "expected 5 columns, got " NF, $0 > rej; next }
        for (i = 1; i <= NF; i++) $i = trim($i)

        if ($5 == "") { print NR, "missing amount", $0 > rej; next }
        if ($5 !~ /^[0-9]+(\.[0-9]+)?$/) { print NR, "invalid amount", $0 > rej; next }
        if ($2 == "") { print NR, "missing date", $0 > rej; next }

        if ($2 ~ /^[0-9][0-9]\/[0-9][0-9]\/[0-9][0-9][0-9][0-9]$/) {
            split($2, d, "/"); $2 = d[3] "-" d[2] "-" d[1]       # DD/MM/YYYY -> YYYY-MM-DD
        } else if ($2 !~ /^[0-9]{4}-[0-9][0-9]-[0-9][0-9]$/) {
            print NR, "unrecognised date", $0 > rej; next
        }

        $3 = title($3)
        print > clean
    }' "$input"
}

dedupe() {
    local file=$1 tmp
    tmp=$(mktemp)
    { head -n 1 "$file"; tail -n +2 "$file" | sort -u -t, -k1,1n -k2,5; } > "$tmp"
    mv "$tmp" "$file"
}

report() {
    local input=$1 clean_out=$2 rejects=$3
    local total kept rejected dupes
    total=$(( $(wc -l < "$input") - 1 ))
    rejected=$(( $(wc -l < "$rejects") - 1 ))
    kept=$(( $(wc -l < "$clean_out") - 1 ))
    dupes=$(( total - rejected - kept ))

    echo "===== DATA QUALITY REPORT ====="
    printf "Input rows:       %d\n" "$total"
    printf "Clean rows:       %d\n" "$kept"
    printf "Rejected rows:    %d\n" "$rejected"
    printf "Duplicates removed: %d\n" "$dupes"

    if (( rejected > 0 )); then
        echo
        echo "Rejection reasons:"
        tail -n +2 "$rejects" | cut -d, -f2 | sort | uniq -c | sort -rn | awk '{c = $1; $1 = ""; printf "  %2d %s\n", c, substr($0, 2)}'
    fi

    echo
    echo "Revenue by city (clean data):"
    tail -n +2 "$clean_out" | awk -F, '{ r[$3] += $5; n[$3]++ } END { for (c in r) printf "  %-10s %3d order(s)  Rs %9.2f\n", c, n[c], r[c] }' | sort -k5 -rn
}

main() {
    local opt input
    while getopts ":o:h" opt; do
        case $opt in
            o) OUT_DIR=$OPTARG ;;
            h) usage; exit 0 ;;
            *) usage >&2; exit 2 ;;
        esac
    done
    shift $((OPTIND - 1))

    WORK=$(mktemp -d)
    trap 'rm -rf "$WORK"' EXIT

    if [[ $# -ge 1 ]]; then
        input=$1
        [[ -r $input ]] || { echo "Error: cannot read '$input'" >&2; exit 1; }
    else
        input="$WORK/sample_orders.csv"
        make_sample "$input"
        echo "(No input given: using a built-in messy sample with 11 rows)"
        echo
    fi

    validate_header "$input"
    clean "$input" "$WORK/clean.csv" "$WORK/rejects.csv"
    dedupe "$WORK/clean.csv"
    report "$input" "$WORK/clean.csv" "$WORK/rejects.csv"

    if [[ -n $OUT_DIR ]]; then
        mkdir -p "$OUT_DIR"
        cp "$WORK/clean.csv" "$WORK/rejects.csv" "$OUT_DIR/"
        echo
        echo "Wrote $OUT_DIR/clean.csv and $OUT_DIR/rejects.csv"
    else
        echo
        echo "Clean data:"
        column -s, -t < "$WORK/clean.csv" 2>/dev/null || cat "$WORK/clean.csv"
    fi
}

main "$@"
