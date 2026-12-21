#!/usr/bin/env bash
# Automated Backup Script
# Usage: bash mini_proj.sh [-n] [-k KEEP] SOURCE_DIR BACKUP_DIR
#        bash mini_proj.sh --demo
set -euo pipefail

KEEP=3
DRY_RUN=false
LOG_FILE=""

log() {
    local msg
    msg="[$(date '+%Y-%m-%d %H:%M:%S')] $*"
    echo "$msg"
    if [[ -n $LOG_FILE ]]; then
        echo "$msg" >> "$LOG_FILE"
    fi
}

usage() {
    cat <<EOF
Usage: $0 [-n] [-k KEEP] SOURCE_DIR BACKUP_DIR
       $0 --demo
  -n        dry run: show what would happen, change nothing
  -k KEEP   number of backups to keep (default: $KEEP)
EOF
}

make_backup() {
    local src=$1 dest=$2 stamp name archive
    stamp=$(date +%Y%m%d_%H%M%S_%N)   # nanoseconds keep name order = time order
    name=$(basename "$src")
    archive="$dest/${name}_${stamp}.tar.gz"

    # avoid overwriting if two backups run in the same second
    local i=1
    while [[ -e $archive ]]; do
        archive="$dest/${name}_${stamp}_$i.tar.gz"
        ((i++))
    done

    if $DRY_RUN; then
        log "DRY RUN: would create $archive"
        return
    fi

    tar -czf "$archive" -C "$(dirname "$src")" "$name"
    if tar -tzf "$archive" > /dev/null; then
        log "Created $(basename "$archive") ($(du -h "$archive" | cut -f1), $(tar -tzf "$archive" | wc -l) entries)"
    else
        log "ERROR: archive $archive failed verification"
        rm -f "$archive"
        return 1
    fi
}

rotate() {
    local dest=$1 name=$2
    local -a backups
    mapfile -t backups < <(find "$dest" -maxdepth 1 -name "${name}_*.tar.gz" | sort)
    local excess=$(( ${#backups[@]} - KEEP ))

    if (( excess <= 0 )); then
        log "Rotation: ${#backups[@]} backup(s) kept (limit $KEEP)"
        return
    fi
    for old in "${backups[@]:0:excess}"; do
        if $DRY_RUN; then
            log "DRY RUN: would delete $(basename "$old")"
        else
            rm -f "$old"
            log "Deleted old backup $(basename "$old")"
        fi
    done
}

run_backup() {
    local src=$1 dest=$2
    [[ -d $src ]] || { echo "Error: source '$src' is not a directory" >&2; exit 1; }
    mkdir -p "$dest"
    LOG_FILE="$dest/backup.log"
    log "Backing up $src -> $dest (keep $KEEP, dry run: $DRY_RUN)"
    make_backup "$src" "$dest"
    rotate "$dest" "$(basename "$src")"
}

DEMO_ROOT=""

demo() {
    DEMO_ROOT=$(mktemp -d)
    trap 'rm -rf "$DEMO_ROOT"' EXIT   # global: the trap runs after demo() returns
    local root=$DEMO_ROOT
    mkdir -p "$root/project/data" "$root/project/src"
    echo "id,value" > "$root/project/data/train.csv"
    seq 1 500 | awk '{print $1 "," $1 * 2}' >> "$root/project/data/train.csv"
    echo 'print("hello")' > "$root/project/src/main.py"

    echo "=== Demo: 5 backups with KEEP=3 ==="
    for _ in 1 2 3 4 5; do
        run_backup "$root/project" "$root/backups"
        echo "change $RANDOM" >> "$root/project/src/main.py"
    done

    echo
    echo "=== Dry run with KEEP=1 ==="
    KEEP=1
    DRY_RUN=true
    run_backup "$root/project" "$root/backups"

    echo
    echo "Backups left on disk:"
    find "$root/backups" -name '*.tar.gz' -printf '  %f\n' | sort
    echo "Log lines written: $(wc -l < "$root/backups/backup.log")"
}

main() {
    if [[ $# -eq 0 || ${1:-} == "--demo" ]]; then
        [[ $# -eq 0 ]] && echo "(No arguments: running the demo. Use -h for usage.)"
        demo
        return
    fi

    local opt
    while getopts ":nk:h" opt; do
        case $opt in
            n) DRY_RUN=true ;;
            k) [[ $OPTARG =~ ^[1-9][0-9]*$ ]] || { echo "Error: -k needs a positive number" >&2; exit 2; }
               KEEP=$OPTARG ;;
            h) usage; exit 0 ;;
            :) echo "Error: -$OPTARG needs a value" >&2; exit 2 ;;
            *) echo "Error: unknown option -$OPTARG" >&2; usage >&2; exit 2 ;;
        esac
    done
    shift $((OPTIND - 1))

    if [[ $# -ne 2 ]]; then
        usage >&2
        exit 2
    fi
    run_backup "$1" "$2"
}

main "$@"
