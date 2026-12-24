#!/usr/bin/env bash
# 365-Day Challenge Progress Tracker (Day 300 milestone)
# Usage: bash mini_proj.sh [-j] [-t TARGET] [REPO_DIR]
#   REPO_DIR defaults to the folder that contains this Day folder.
set -euo pipefail

TARGET=365
JSON=false

usage() {
    echo "Usage: $0 [-j] [-t TARGET] [REPO_DIR]"
}

# Prints "number<TAB>topic" for every Day-N folder, sorted by number
scan() {
    local repo=$1
    find "$repo" -mindepth 1 -maxdepth 1 -type d -name 'Day-*' -printf '%f\n' |
        sed -nE 's/^Day-([0-9]+)(\((.*)\))?$/\1\t\3/p' |
        sort -t$'\t' -k1,1n
}

progress_bar() {
    local pct=$1 width=40 filled
    filled=$(( pct * width / 100 ))
    printf '['
    printf '%*s' "$filled" '' | tr ' ' '#'
    printf '%*s' $(( width - filled )) '' | tr ' ' '.'
    printf '] %d%%\n' "$pct"
}

find_gaps() {
    local days=$1 last
    last=$(tail -n 1 <<< "$days" | cut -f1)
    comm -23 <(seq 1 "$last" | sort) <(cut -f1 <<< "$days" | sort -u) | sort -n | paste -sd' ' -
}

find_duplicates() {
    cut -f1 <<< "$1" | sort -n | uniq -d | paste -sd' ' -
}

timeline() {
    # Group consecutive days with the same (normalised) topic
    awk -F'\t' '
    function norm(t) { t = tolower(t); return (t == "") ? "(no topic)" : t }
    {
        topic = norm($2)
        if (topic != cur) {
            if (NR > 1) printf "%s\t%s\t%s\n", start, prev, cur
            cur = topic; start = $1
        }
        prev = $1
    }
    END { if (NR > 0) printf "%s\t%s\t%s\n", start, prev, cur }'
}

file_types() {
    find "$1" -path "$1/.git" -prune -o -type f -path "*/Day-*" -name '*.*' -print |
        sed -E 's/.*\.//' | tr 'A-Z' 'a-z' | sort | uniq -c | sort -rn | head -8
}

main() {
    local opt
    while getopts ":jt:h" opt; do
        case $opt in
            j) JSON=true ;;
            t) [[ $OPTARG =~ ^[1-9][0-9]*$ ]] || { echo "Error: -t needs a positive number" >&2; exit 2; }
               TARGET=$OPTARG ;;
            h) usage; exit 0 ;;
            *) usage >&2; exit 2 ;;
        esac
    done
    shift $((OPTIND - 1))

    local here repo
    here=$(cd "$(dirname "$0")" && pwd)
    repo=${1:-$(dirname "$here")}
    [[ -d $repo ]] || { echo "Error: '$repo' is not a directory" >&2; exit 1; }

    local days
    days=$(scan "$repo")
    if [[ -z $days ]]; then
        echo "No Day-N folders found in $repo" >&2
        exit 1
    fi

    local highest folders unique pct remaining gaps dups
    highest=$(tail -n 1 <<< "$days" | cut -f1)
    folders=$(wc -l <<< "$days")
    unique=$(cut -f1 <<< "$days" | sort -u | wc -l)
    pct=$(( unique * 100 / TARGET ))
    remaining=$(( TARGET - highest ))
    gaps=$(find_gaps "$days")
    dups=$(find_duplicates "$days")

    if $JSON; then
        jq -n --argjson target "$TARGET" --argjson highest "$highest" --argjson unique "$unique" \
              --argjson folders "$folders" --arg gaps "$gaps" --arg dups "$dups" \
              '{target: $target, highest_day: $highest, unique_days: $unique, folders: $folders,
                percent: (($unique / $target * 1000 | round) / 10),
                missing: ($gaps | split(" ") | map(select(. != "")) | map(tonumber)),
                duplicates: ($dups | split(" ") | map(select(. != "")) | map(tonumber))}'
        return
    fi

    echo "===== ${TARGET}-DAY CHALLENGE PROGRESS ====="
    echo "Repository:   $(basename "$repo")"
    echo "Latest day:   $highest"
    echo "Day folders:  $folders ($unique unique day numbers)"
    echo "Remaining:    $remaining days to reach $TARGET"
    progress_bar "$pct"
    echo
    echo "Missing day numbers:   ${gaps:-none}"
    echo "Duplicate day numbers: ${dups:-none}"

    echo
    echo "Timeline (consecutive days with the same topic, stretches of 5+ days):"
    timeline <<< "$days" | awk -F'\t' '$2 - $1 >= 4 { printf "  Days %3d-%-3d  %-22s (%d days)\n", $1, $2, $3, $2 - $1 + 1 }'

    echo
    echo "Files by type:"
    file_types "$repo" | awk '{ printf "  .%-6s %4d\n", $2, $1 }'

    if (( highest >= 300 )); then
        echo
        echo "Day 300 reached. $remaining to go."
    fi
}

main "$@"
