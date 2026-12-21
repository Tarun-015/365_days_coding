#!/usr/bin/env bash
# Cron fields: minute hour day-of-month month day-of-week  command

explain() {
    printf "%-18s %s\n" "$1" "$2"
}

echo "Example crontab lines (edit yours with: crontab -e)"
explain "0 2 * * *"        "every day at 02:00"
explain "*/15 * * * *"     "every 15 minutes"
explain "30 9 * * 1-5"     "09:30 on weekdays"
explain "0 0 1 * *"        "midnight on the 1st of each month"
explain "0 */6 * * *"      "every 6 hours"

echo
echo "A real entry for the Day 286 backup script would be:"
echo "0 2 * * * /usr/bin/env bash \$HOME/scripts/backup.sh -k 7 \$HOME/projects \$HOME/backups >> \$HOME/backup_cron.log 2>&1"
