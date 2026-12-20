#!/usr/bin/env bash

ls /definitely/not/here 2>/dev/null
echo "Exit code of failed ls: $?"

true
echo "Exit code of true: $?"

if grep -q "root" /etc/passwd; then
    echo "grep found a match (exit 0)"
fi

check_number() {
    [[ $1 =~ ^[0-9]+$ ]] || return 3
}
check_number "abc"
echo "check_number abc returned: $?"
