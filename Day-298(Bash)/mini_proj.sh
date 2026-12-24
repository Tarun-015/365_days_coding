#!/usr/bin/env bash
# Command-Line Task Manager
# Usage: bash mini_proj.sh <add|list|done|delete|stats|help> [args]
set -euo pipefail

TODO_FILE=${TODO_FILE:-$HOME/.todo.tsv}
TODAY=$(date +%Y-%m-%d)

usage() {
    cat <<EOF
Usage: $0 COMMAND [ARGS]

  add "TEXT" [-p high|medium|low] [-d YYYY-MM-DD]   add a task
  list [--all]                                      show pending (or all) tasks
  done ID                                           mark a task as done
  delete ID                                         remove a task
  stats                                             summary
  help                                              this message

Tasks are stored in \$TODO_FILE (currently: $TODO_FILE)
Run with no arguments for a demo.
EOF
}

die() { echo "Error: $*" >&2; exit 1; }

ensure_file() {
    [[ -f $TODO_FILE ]] || printf "id\tstatus\tpriority\tdue\ttask\n" > "$TODO_FILE"
}

next_id() {
    awk -F'\t' 'NR > 1 && $1 > max { max = $1 } END { print max + 1 }' "$TODO_FILE"
}

cmd_add() {
    local text=${1:-} priority=medium due="-"
    [[ -n $text ]] || die 'add needs a task description, e.g. add "Finish report"'
    shift
    while [[ $# -gt 0 ]]; do
        case $1 in
            -p) priority=${2:-}; shift 2 ;;
            -d) due=${2:-}; shift 2 ;;
            *) die "unknown option '$1'" ;;
        esac
    done
    [[ $priority =~ ^(high|medium|low)$ ]] || die "priority must be high, medium or low"
    if [[ $due != "-" ]]; then
        [[ $due =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}$ ]] && date -d "$due" > /dev/null 2>&1 || die "invalid date '$due' (use YYYY-MM-DD)"
    fi
    [[ $text != *$'\t'* ]] || die "task text cannot contain tabs"

    ensure_file
    local id
    id=$(next_id)
    printf "%s\tpending\t%s\t%s\t%s\n" "$id" "$priority" "$due" "$text" >> "$TODO_FILE"
    echo "Added task #$id [$priority] $text"
}

cmd_list() {
    ensure_file
    local show_all=${1:-}
    awk -F'\t' -v all="$show_all" -v today="$TODAY" '
    NR == 1 { next }
    all != "--all" && $2 != "pending" { next }
    {
        rank = ($3 == "high") ? 1 : ($3 == "medium") ? 2 : 3
        flag = ($2 == "pending" && $4 != "-" && $4 < today) ? " OVERDUE" : ""
        mark = ($2 == "done") ? "[x]" : "[ ]"
        printf "%d\t%s\t%s %3d  %-6s  %-10s  %s%s\n", rank, ($4 == "-" ? "9999" : $4), mark, $1, $3, $4, $5, flag
    }' "$TODO_FILE" | sort -t$'\t' -k1,1n -k2,2 | cut -f3-
}

update_status() {
    local id=$1 action=$2 tmp
    [[ $id =~ ^[0-9]+$ ]] || die "task ID must be a number"
    ensure_file
    awk -F'\t' -v id="$id" '$1 == id { found = 1 } END { exit !found }' "$TODO_FILE" || die "no task with ID $id"
    tmp=$(mktemp)
    if [[ $action == "done" ]]; then
        awk -F'\t' -v OFS='\t' -v id="$id" '$1 == id { $2 = "done" } { print }' "$TODO_FILE" > "$tmp"
    else
        awk -F'\t' -v id="$id" '$1 != id' "$TODO_FILE" > "$tmp"
    fi
    mv "$tmp" "$TODO_FILE"
}

cmd_done()   { update_status "${1:-}" "done";   echo "Marked task #$1 as done"; }
cmd_delete() { update_status "${1:-}" delete; echo "Deleted task #$1"; }

cmd_stats() {
    ensure_file
    awk -F'\t' -v today="$TODAY" '
    NR == 1 { next }
    { total++; by_status[$2]++; if ($2 == "pending") { by_prio[$3]++; if ($4 != "-" && $4 < today) overdue++ } }
    END {
        if (total == 0) { print "No tasks yet."; exit }
        printf "Total tasks: %d   Done: %d   Pending: %d   Overdue: %d\n", total, by_status["done"], by_status["pending"], overdue
        printf "Completion rate: %.0f%%\n", 100 * by_status["done"] / total
        printf "Pending by priority: high %d, medium %d, low %d\n", by_prio["high"], by_prio["medium"], by_prio["low"]
    }' "$TODO_FILE"
}

# Run a subcommand in a subshell, so an error in one demo step does not end the demo
run() { ( main "$@" ); }

demo() {
    TODO_FILE=$(mktemp)
    export TODO_FILE
    trap 'rm -f "$TODO_FILE"' EXIT
    rm -f "$TODO_FILE"
    echo "(Demo: using a temporary task file)"
    echo
    run add "Finish Day 18 logistic regression notebook" -p high -d "$TODAY"
    run add "Review SQL window functions" -p medium -d "$(date -d "$TODAY +3 days" +%Y-%m-%d)"
    run add "Update resume" -p high -d "$(date -d "$TODAY -2 days" +%Y-%m-%d)"
    run add "Read about gradient boosting" -p low
    run add "Push Day 300 of 365" -p high
    echo
    echo "--- Pending tasks:"
    run list
    echo
    run "done" 1
    run delete 4
    echo
    echo "--- All tasks:"
    run list --all
    echo
    echo "--- Stats:"
    run stats
    echo
    echo "--- Error handling:"
    run "done" 99 || true
    run add "Bad date" -d 2026-02-30 || true
}

main() {
    local cmd=${1:-}
    [[ $# -gt 0 ]] && shift
    case $cmd in
        "") demo ;;
        add) cmd_add "$@" ;;
        list) cmd_list "$@" ;;
        done) cmd_done "$@" ;;
        delete) cmd_delete "$@" ;;
        stats) cmd_stats ;;
        help|-h|--help) usage ;;
        *) usage >&2; exit 2 ;;
    esac
}

main "$@"
