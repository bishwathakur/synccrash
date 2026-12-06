#!/bin/sh
set -eu
case "$0" in */*) script_dir=${0%/*} ;; *) script_dir=. ;; esac
CDPATH= cd -P "$script_dir/.."

check_replay() {
    expected_exit=$1
    expected_verdict=$2
    expected_counts=$3
    shift 3

    printf '\ncargo run --quiet --offline --locked -- %s\n' "$*"
    code=0
    output=$(cargo run --quiet --offline --locked -- "$@") || code=$?
    printf '%s\n' "$output"

    if [ "$code" -ne "$expected_exit" ] ||
        ! printf '%s\n' "$output" | grep -Fqx "$expected_verdict" ||
        ! printf '%s\n' "$output" | grep -Fqx "$expected_counts"; then
        printf 'Unexpected demo result (exit %s, expected %s).\n' "$code" "$expected_exit" >&2
        return 1
    fi
}

check_replay 1 'seed=42 scenario=lost-ack mode=buggy FAIL' \
    'expected=2 actual=3 effects=[2, 1] acknowledged=[true, true]' \
    replay 42 lost-ack --buggy
check_replay 0 'seed=42 scenario=lost-ack mode=fixed PASS' \
    'expected=2 actual=2 effects=[1, 1] acknowledged=[true, true]' \
    replay 42 lost-ack
printf '\nDemo verified: same seed, 3 scans before the fix, 2 after.\n'
