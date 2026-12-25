#!/bin/bash
# run-rows.sh ROWS BIN_DIR OUT
# ROWS: one row per line, "ID<TAB>command". Each command runs under bash -c in a fresh empty dir with the
# repo's debug binaries first on PATH, so a row names a binary by its bare name (`ms`, `mk`, ...), exactly as
# the FIX doc prints it. Prints per row: the command, exit code, stdout and stderr (each capped at 12 lines).
# Does not cover: terminal (tty) behaviour; rows needing a tty are not runnable here.
rows=$1 bindir=$2 out=$3
: > "$out"
while IFS=$'\t' read -u 3 -r id cmd; do
  [ -z "$id" ] && continue
  case "$id" in \#*) continue ;; esac
  mkdir -p "${ROWTMP:-/scratch/cache/tmp/run-rows}" && d=$(mktemp -d "${ROWTMP:-/scratch/cache/tmp/run-rows}/row.XXXXXX") || exit 2
  ( cd "$d" && PATH="$bindir:$PATH" env -u DISPLAY -u WAYLAND_DISPLAY -u BASH_ENV SHELL=/bin/bash bash -c "$cmd" >"$d.out" 2>"$d.err" </dev/null 3<&-; echo $? >"$d.rc" )
  {
    echo "### $id"
    echo "\$ $cmd"
    echo "exit=$(cat "$d.rc")"
    echo "--- stdout"; head -12 "$d.out"
    echo "--- stderr"; head -12 "$d.err"
  } >>"$out"
  rm -r -- "$d" "$d.out" "$d.err" "$d.rc"
done 3<"$rows"
