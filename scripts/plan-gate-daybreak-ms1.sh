#!/usr/bin/env bash
# plan-gate-daybreak-ms1.sh — machine checks for design/PLAN_daybreak_ms1.md and its coverage map.
#
# Usage: scripts/plan-gate-daybreak-ms1.sh <stage>
#   stages: filters rows coverage trace changes probes spec all
#   no stage, or an unknown stage, exits 2. `all` runs every stage and prints each as it runs.
#
# Stages (all run against the BASE commit's code, in a detached worktree under GATE_CACHE, so the
# gate keeps its meaning while the build changes the branch):
#   filters   every `- CMD <id> [n=N]: `cargo nextest run ... -E '<expr>'`` line of the plan: the same
#             expression given to `cargo nextest list --run-ignored all` on base matches exactly N tests.
#   rows      every RED row (`| Pn-nn | TRACE | file | test | base | ...`): the test's binary id (from the
#             file path) lists exactly `base` tests of that name on base (ignored tests included);
#             row ids are unique; a row with base=1 names a file that exists at base (P8 command rows: stage probes).
#   coverage  design/PLAN_daybreak_ms1-coverage.tsv: each quote (fixed string) occurs in the spec, each
#             target is a plan row id, a TRACE id, "covered by <row id>", or "not this plan's: <owner>";
#             no blank quote or target; at least 150 sentences.
#   trace     every TRACE id T01..T75 appears in the plan; every TRACE test name (spec section 7, fourth
#             column) appears in the plan; the two owed slugs are named.
#   changes   every test name of spec section 4 appears in the plan.
#   probes    base-binary commands whose printed output the plan quotes as "base sees" / RED (each is a
#             fixed-string check of rc and output on the base `ms`).
#   spec      the spec gate (`scripts/spec-gate-daybreak-ms1.sh` and `--self-test`) still passes.
#
# NOT COVERED: that a printed expected failing output other than the `probes` is what the real RED
# prints; that a test written to a row's description fails for the described reason; the guard rows'
# mutants; the mapping of a spec sentence to a row beyond "the quote occurs in the spec and the target
# row exists"; wording quality; spec sections 9 and 10; the P8 whole-repo gate and the nightly, miri
# and toolkit manual jobs (named in the plan, not run here).
#
# Env: GATE_CACHE (default /scratch/cache/spec-gate-daybreak-ms1; holds the `base` worktree),
#      MS_BASE_BIN (prebuilt base `ms`), PLAN_LIST_ALL (a prebuilt `nextest list --run-ignored all
#      --message-format oneline` of base), PLAN, SPEC, COVERAGE (file overrides; the self-test uses them).
set -uo pipefail

HERE=$(cd "$(dirname "$0")/.." && pwd)
REPO=$(git -C "$HERE" rev-parse --show-toplevel)
# old on purpose: the base commit of the finished plan design/PLAN_daybreak_ms1.md (landed in ms-cli 0.25.0); every stage reads that tree.
BASE=976f54b73d96b176d3bb40a17f38129275bb8a43
PLAN=${PLAN:-$REPO/design/PLAN_daybreak_ms1.md}
SPEC=${SPEC:-$REPO/design/SPEC_daybreak_ms1.md}
COVERAGE=${COVERAGE:-$REPO/design/PLAN_daybreak_ms1-coverage.tsv}
GATE_CACHE=${GATE_CACHE:-/scratch/cache/spec-gate-daybreak-ms1}
export PATH="$HOME/.cargo/bin:$PATH"
PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'
export PH

STAGES="filters rows coverage trace changes probes spec"
want=${1:-}
case " $STAGES all " in *" $want "*) [ -n "$want" ] || { echo "usage: $0 <stage|all> (stages: $STAGES)" >&2; exit 2; } ;;
  *) echo "usage: $0 <stage|all> (stages: $STAGES)" >&2; exit 2 ;; esac

fails=0; checks=0
ok()   { checks=$((checks+1)); }
fail() { checks=$((checks+1)); fails=$((fails+1)); echo "FAIL $*"; }

need_base() {
  [ -n "${BASE_READY:-}" ] && return 0
  mkdir -p "$GATE_CACHE" || { echo "FAIL cannot create $GATE_CACHE"; exit 1; }
  # the base worktree is also read by the P7-seed and P8 probes, so it exists even when both overrides are given
  [ -d "$GATE_CACHE/base" ] || git -C "$REPO" worktree add -q --detach "$GATE_CACHE/base" "$BASE" || { echo "FAIL base worktree"; exit 1; }
  if [ -z "${MS_BASE_BIN:-}" ]; then
    ( cd "$GATE_CACHE/base" && cargo build --locked -q -p ms-cli >&2 ) || { echo "FAIL base build"; exit 1; }
    MS_BASE_BIN="$GATE_CACHE/base/target/debug/ms"
  fi
  if [ -z "${PLAN_LIST_ALL:-}" ]; then
    PLAN_LIST_ALL="$GATE_CACHE/plan-list-all.txt"
    if [ ! -s "$PLAN_LIST_ALL" ]; then
      ( cd "$GATE_CACHE/base" && cargo nextest list --locked --workspace --run-ignored all --message-format oneline > "$PLAN_LIST_ALL" 2>/dev/null ) \
        || { echo "FAIL base nextest list"; exit 1; }
    fi
  fi
  BASE_READY=1
}

count_listed() { # $1 binary id, $2 test name (exact, or the last path segment)
  awk -v b="$1" -v t="$2" '$1==b && ($2==t || $2 ~ ("::" t "$")) {n++} END{print n+0}' "$PLAN_LIST_ALL"
}

binary_of() { # file path -> nextest binary id
  case "$1" in
    crates/ms-cli/tests/*.rs)   b=${1#crates/ms-cli/tests/};   echo "ms-cli::${b%.rs}" ;;
    crates/ms-codec/tests/*.rs) b=${1#crates/ms-codec/tests/}; echo "ms-codec::${b%.rs}" ;;
    crates/ms-cli/src/*)        echo "ms-cli::bin/ms" ;;
    crates/ms-codec/src/*)      echo "ms-codec" ;;
    *) echo "?" ;;
  esac
}

stage_filters() {
  need_base
  local n=0 line id want_n expr got
  while IFS= read -r line; do
    id=$(sed -E 's/^- CMD ([A-Za-z0-9-]+) .*/\1/' <<<"$line")
    want_n=$(sed -E 's/^- CMD [A-Za-z0-9-]+ \[n=([0-9]+)\].*/\1/' <<<"$line")
    expr=$(sed -E "s/.*-E '([^']*)'.*/\1/" <<<"$line")
    n=$((n+1))
    got=$( cd "$GATE_CACHE/base" 2>/dev/null || cd "$REPO"; cargo nextest list --locked --workspace --run-ignored all --message-format oneline -E "$expr" 2>/dev/null | grep -c . )
    if [ "$got" = "$want_n" ]; then ok; echo "  filter $id: $got match(es) on base (expected $want_n)"; else fail "filter $id: $got match(es) on base, expected $want_n :: $expr"; fi
  done < <(grep -E '^- CMD [A-Za-z0-9-]+ \[n=[0-9]+\]: `cargo nextest run' "$PLAN" | grep -vE '^- CMD [^ ]+ \[n=[0-9]+\]: `cargo nextest run[^`]*\| \| ')
  [ "$n" -ge 15 ] && ok || fail "filters: only $n CMD lines in the plan (want at least 15)"
}

rows_of_plan() { grep -E '^\| P[0-9]-[0-9]+ \|' "$PLAN"; }

stage_rows() {
  need_base
  local n=0 line row file test base b got dups
  while IFS= read -r line; do
    row=$(awk -F'|' '{gsub(/ /,"",$2); print $2}' <<<"$line")
    file=$(awk -F'|' '{gsub(/ /,"",$4); print $4}' <<<"$line")
    test=$(awk -F'|' '{gsub(/ /,"",$5); print $5}' <<<"$line")
    base=$(awk -F'|' '{gsub(/ /,"",$6); print $6}' <<<"$line")
    case "$row" in P8-*) ok; continue ;; esac   # P8 rows are commands (checked by stage probes)
    b=$(binary_of "$file")
    [ "$b" != "?" ] || { fail "row $row: file $file maps to no binary"; continue; }
    got=$(count_listed "$b" "$test"); n=$((n+1))
    if [ "$got" = "$base" ]; then ok; else fail "row $row: $b $test lists $got on base, plan says $base"; fi
    case "$file" in *.rs) git -C "$REPO" cat-file -e "$BASE:$file" 2>/dev/null && { [ "$base" = 0 ] && [[ "$file" == */daybreak.rs || "$file" == */decode_combine_out.rs ]] && fail "row $row: new file $file exists at base" || ok; } || { case "$file" in */daybreak.rs|*/decode_combine_out.rs) ok;; *) [ "$base" = 0 ] && ok || fail "row $row: file $file missing at base but base=$base";; esac; } ;; esac
  done < <(rows_of_plan)
  dups=$(rows_of_plan | awk -F'|' '{gsub(/ /,"",$2); print $2}' | sort | uniq -d)
  [ -z "$dups" ] && ok || fail "duplicate row ids: $dups"
  [ "$n" -ge 90 ] && ok || fail "only $n RED rows parsed (want at least 90)"
  echo "  $n RED rows checked against the base test list"
}

stage_coverage() {
  [ -f "$COVERAGE" ] || { fail "no coverage file $COVERAGE"; return; }
  local rows lineno quote section target n=0 row
  rows=$(rows_of_plan | awk -F'|' '{gsub(/ /,"",$2); print $2}')
  while IFS=$'\t' read -r quote section target; do
    lineno=$((${lineno:-0}+1))
    [ "$quote" = "quote" ] && continue
    n=$((n+1))
    if [ -z "$quote" ] || [ -z "$target" ]; then fail "coverage line $lineno: empty quote or target"; continue; fi
    if grep -qF -- "$quote" "$SPEC"; then ok; else fail "coverage: quote not in spec: $quote"; fi
    case "$target" in
      "not this plan's: "*) ok ;;
      "covered by "*) row=${target#covered by }; row=${row%% *}
          if grep -qxF -- "$row" <<<"$rows" || [[ "$row" =~ ^T[0-9][0-9]$ ]] && grep -qE "\b$row\b" "$PLAN"; then ok; else fail "coverage: covered-by target $row is no plan row or TRACE id :: $quote"; fi ;;
      *) row=${target%% *}
         if grep -qxF -- "$row" <<<"$rows" || { [[ "$row" =~ ^T[0-9][0-9]$ ]] && grep -qE "\b$row\b" "$PLAN"; }; then ok; else fail "coverage: target $row is no plan row or TRACE id :: $quote"; fi ;;
    esac
  done < "$COVERAGE"
  [ "$n" -ge 150 ] && ok || fail "coverage has only $n sentences (want at least 150)"
  echo "  $n coverage sentences checked"
}

stage_trace() {
  local i id
  for i in $(seq 1 75); do
    id=$(printf 'T%02d' "$i")
    if grep -qE "\b$id\b" "$PLAN"; then ok; else fail "TRACE id $id not in the plan"; fi
  done
  local names
  names=$(awk '/^## 7\. TRACE/{f=1;next} /^## 8\./{f=0} f && /^\| T[0-9]/' "$SPEC" | awk -F'|' '{print $4}' | grep -oE '`[A-Za-z0-9_.:/-]+`' | tr -d '`' | sed 's/.*:://' | grep -E '^[a-z0-9_]+$' | sort -u)
  local nn=0
  for id in $names; do
    nn=$((nn+1))
    if grep -qF -- "$id" "$PLAN"; then ok; else fail "TRACE test name $id not in the plan"; fi
  done
  [ "$nn" -ge 70 ] && ok || fail "only $nn TRACE test names read from the spec"
  for id in ms1-w4-share-and-prefix-text-decided ms-combine-note-nocardlength; do
    if grep -qF -- "$id" "$PLAN"; then ok; else fail "owed slug $id not named in the plan"; fi
  done
  echo "  75 TRACE ids and $nn TRACE test names looked up in the plan"
}

stage_changes() {
  local l tok name n=0
  while IFS= read -r l; do
    l=${l%% (*}; l=${l%% -> *}; l=${l%% becomes *}
    for tok in $(grep -oE '`[A-Za-z0-9_./:-]+`' <<<"$l" | tr -d '`'); do
      name=${tok##*::}
      [[ "$name" =~ ^[a-z0-9_]+$ ]] || continue
      n=$((n+1))
      if grep -qF -- "$name" "$PLAN"; then ok; else fail "section 4 test $name not in the plan"; fi
    done
  done < <(awk '/^## 4\. Tests that change/{f=1;next} /^## 5\./{f=0} f && /^- /' "$SPEC")
  # the unit tests that change but are named in the 1.19 text and section 4's last bullets
  echo "  $n section 4 names looked up in the plan"
}

probe() { # id rc command substring...   (substring starting with '!' must be ABSENT)
  local id=$1 want=$2 cmd=$3; shift 3
  local d out rc s
  d=$(mktemp -d "$GATE_CACHE/probe.XXXX") || { fail "probe $id: mktemp"; return; }
  mkdir -p "$d/bin"; ln -s "$MS_BASE_BIN" "$d/bin/ms"
  printf '%s\n' "$PH" > "$d/p.txt"
  printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f > "$d/c.ms1"
  out=$( cd "$d" && PATH="$d/bin:$PATH" env -u BASH_ENV SHELL=/bin/bash bash -c "$cmd" 2>&1 < /dev/null ); rc=$?
  if [ "$rc" != "$want" ]; then fail "probe $id: rc $rc, want $want :: $cmd"; rm -rf "$d"; return; fi
  for s in "$@"; do
    if [ "${s:0:1}" = "!" ]; then
      if grep -qF -- "${s:1}" <<<"$out"; then fail "probe $id: output contains '${s:1}'"; else ok; fi
    else
      if grep -qF -- "$s" <<<"$out"; then ok; else fail "probe $id: output lacks '$s'"; fi
    fi
  done
  ok; rm -rf "$d"
}

stage_probes() {
  need_base
  local C=ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f
  local JA=ms10entrsqgqsqqqqqqqqqqqqqqqqqqqqqqqqqj9tawneveyd9j
  local PL=ms10hashsqvqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqhw8rk80wzr5sk
  local SH=ms12j22wq7f3qw66rtt202q3w2dlsfg5x0znh87ch7e7k2pxdm
  local UNC='error: more than 8 errors; uncorrectable'
  local L=laaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa12e0ds56ptqt4x
  probe T70-51   2  "printf '%s\n' ${C%?}xf | ms repair --ms1 -"          "$UNC"
  probe T70-49   2  "printf '%s\n' ${C%??} | ms repair --ms1 -"            "$UNC"
  probe T71-52   2  "printf '%s\n' ms10entrsqgqsqqqqqqqqqqqqqqqqqxqqqqqqqqj9tawneveyd9j | ms repair --ms1 -" "$UNC"
  probe T71-76   2  "printf '%s\n' ms10hashsqvqqqqqqqqqqqqqqqqqqqqqqqqqqqqqxqqqqqqqqqqqqqqqqqqqqqqhw8rk80wzr5sk | ms repair --ms1 -" "$UNC"
  probe T72      20 "printf '%s\n' ms10entrsqqqsqqqqqqqqqqqqqqqqqqqqqqqqqj9tawneveyd9j | ms repair --ms1 -" "$JA"
  probe owed-49  2  "printf '%s\n' ${SH%?} | ms repair --ms1 -"            "$UNC"
  probe owed-51  2  "printf '%s\n' ${SH}q | ms repair --ms1 -"             "$UNC"
  local Z=${C:0:9}z${C:10}   # the P2-18 leg's fixture: <C> with its 10th character z and its last character removed (49)
  probe z-prefix 2  "printf '%s\n' ${Z%?} | ms repair --ms1 -" "$UNC"
  probe T74      2  "printf '%s\n' \"\$PH\" | ms split --phrase - -k 2 -n 3 2>/dev/null > s3.txt; s1=\$(sed -n 1p s3.txt); s2=\$(sed -n 2p s3.txt); printf '%s\n%s\n' \"\${s1%?}\" \"\$s2\" > t74.txt; ms combine --in t74.txt" \
        'note: share 1 of 2 does not pass its checksum, with more errors than `ms repair` can correct' '!is not an ms1 share string'
  probe T01      0  "ms encode --phrase - < p.txt"                        "redirect or encrypt (e.g. '> file.txt' or '| age -e ...')"
  probe T02      0  "ms encode --phrase - --out c2.ms1 --json < p.txt"     '"ms1":"'
  probe T06      20 "printf '%s\n' ${C%?}p | ms repair --ms1 - --out r.ms1" '# Repair report'
  probe T07      0  "printf old > o.txt; ms encode --phrase - --out o.txt < p.txt; cat o.txt" 'ms: replaced o.txt' "$C"
  probe T09      64 "ms repair --ms1 - --replace < c.ms1"                  "unexpected argument"
  probe T10      64 "ms hashlock --kind sha256 --random --replace --out z.txt" "unexpected argument"
  probe T11      64 "ms encode --phrase - --also-print-secret < p.txt"     "unexpected argument"
  probe T12      64 "ms decode --out f < c.ms1"                            "unexpected argument '--out'"
  probe T26      64 "ms decode --out - --json < c.ms1"                     "unexpected argument '--out'"
  probe T26-enc  64 "ms encode --phrase - --out - --json < p.txt"          '"message":"--out - and --json both write to stdout; give --out FILE, or leave out --out."'
  probe T27      64 "ms derive --phrase-stdin"                             "on \`derive\`, stdin carries the ms1, not a BIP-39 phrase."
  probe T33      0  "printf '%s\n' $JA | ms verify -"                      "OK: valid v0.1 entr (12 words, 51 chars)"
  probe T62      0  "printf '%s\n' $JA | ms verify - --json"               '"message":"valid v0.1 entr (12 words, 51 chars)"'
  probe T35      0  "printf '%s\n' \"\$PH\" | ms split --phrase - -k 2 -n 3" '!BIP-39 passphrase'
  probe T35-json 0  "printf '%s\n' \"\$PH\" | ms split --phrase - -k 2 -n 3 2>/dev/null > s3.txt; ms combine --in s3.txt --json 2>&1 >/dev/null" '!carry no wordlist language'
  probe T37      101 "printf '%s\n' $L | ms inspect -"                     "panicked"
  probe T65      101 "printf '%s\n' $L | ms combine -"                     "panicked"
  probe T37-leg  2  "printf '%s\n' $L | ms decode -"                       "error: string length 54 not in v0.1 set [50, 56, 62, 69, 75]"
  probe T37-rep  2  "printf '%s\n' $L | ms repair --ms1 -"                 'error: wrong HRP: got "laaa", expected "ms"'
  probe T38      20 "printf '%s\n' ms10entrSqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7p | ms repair --ms1 -" "$C"
  probe T38-leg  20 "printf '%s\n' MS10ENTRsQQQQQQQQQQQQQQQQQQQQQQQQQQQQCJ9SXRAQ34V7P | ms repair --ms1 -" "$C"
  probe T39-json 2  "printf '%s\n' $C | sed 's/qqqqq/ppppp/' | ms repair --ms1 - --json" '"kind":"TooManyErrors"' '"details":{"bound":8}' '"message":"more than 8 errors; uncorrectable"'
  probe T43-lc   2  "printf '%s\n' $C | sed 's/^ms10entrsq/ms10entrs?/' | ms repair --ms1 -" "error: invalid character '?' (not in codex32 alphabet)"
  probe T45-lc   2  "printf '%s\n' $C | sed 's/^ms10entrsq/ms10entrs?/' | ms decode -" "mixed case at character '?'"
  probe T43-hrp  2  "printf '%s\n' 'm?10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f' | ms repair --ms1 -" 'error: wrong HRP: got "m?", expected "ms"'
  probe T43-sep  2  "printf '%s\n' 'ms?0entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f' | ms repair --ms1 -" 'error: wrong HRP: got "'
  probe T45-up   2  "printf '%s\n' MS10ENTRS?QQQQQQQQQQQQQQQQQQQQQQQQQQQCJ9SXRAQ34V7F | ms decode -" "error: invalid character '?' (not in codex32 alphabet)"
  probe T46      0  "ms split --help"                                      "Bounds: 2 ≤ K ≤ N ≤ 31."
  probe T48      0  "ms split --help"                                      "8 refused (a secret on argv; --out exists or is stdout)"
  probe T32-help 0  "ms combine --help"                                    "ms combine --in shares.txt --json | jq .phrase"
  probe T64      0  "printf '%s\n' \"\$PH\" | ms split --phrase - -k 2 -n 3 2>/dev/null > s3.txt; ms combine --in s3.txt --to entropy --json 2>/dev/null" '!language_defaulted'
  probe T73      2  "printf '%s\n' ${C%?}xf | ms verify -"                 "BCH checksum invalid (short code); engraving error or transcription typo" '!may fix it'
  probe T75      2  "printf 'ms1%s\n' \$(printf 'q%.0s' \$(seq 123)) | ms inspect -" "error: BCH checksum invalid (long code); engraving error or transcription typo" '!may fix it'
  probe T67      0  "ms encode --phrase - --out /dev/stdout < p.txt | cat" "$C" '!warning'
  probe T69      0  "script -qec 'ms encode --phrase - < p.txt' /dev/null" "redirect or encrypt (e.g. '> file.txt' or '| age -e ...')"
  probe T34-plate 20 "printf '%s\n' ms10hashsqvqpqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqhw8rk80wzr5sk | ms repair --ms1 -" "a corrected seed card cannot be self-verified"
  probe T34-share 20 "printf '%s\n' $SH | ms repair --ms1 -"                "confirm the recovered seed's address/xpub against a known-good copy before use" '!hashlock digest'
  probe T52      64 "printf '%s\n' trail | ms hashlock --hashlock-phrase-stdin --emit-record --no-engraving-card --out h.ms1" "in text mode the record goes on the card"
  probe P7-seed  0  "grep -c 'seed.txt' $GATE_CACHE/base/crates/ms-cli/README.md" "4"
  probe P8-01    0  "grep -m1 '^version' $GATE_CACHE/base/crates/ms-codec/Cargo.toml" 'version = "0.10.3"'
  probe P8-02    0  "grep -m1 '^version' $GATE_CACHE/base/crates/ms-cli/Cargo.toml"   'version = "0.24.0"'
  probe P8-03    0  "grep -n '^ms-codec = ' $GATE_CACHE/base/crates/ms-cli/Cargo.toml" 'version = "=0.10.3"'
  # old on purpose: the tag the README of that base commit names; the row records what base shows.
  probe P8-04    0  "grep -o -n -m1 'tag ms-cli-v[0-9.]*' $GATE_CACHE/base/crates/ms-cli/README.md" '10:tag ms-cli-v0.24.0'
  probe P8-05    0  "grep -o -n -m1 '^Status: ms-codec [0-9.]* / ms-cli [0-9.]*' $GATE_CACHE/base/README.md" '5:Status: ms-codec 0.10.3 / ms-cli 0.24.0'
  echo "  probes run on $MS_BASE_BIN"
}

stage_spec() {
  local out rc
  out=$(bash "$HERE/scripts/spec-gate-daybreak-ms1.sh" 2>&1); rc=$?
  echo "  $(tail -1 <<<"$out")"
  [ $rc = 0 ] && ok || fail "spec gate rc $rc"
  out=$(bash "$HERE/scripts/spec-gate-daybreak-ms1.sh" --self-test 2>&1); rc=$?
  echo "  $(tail -1 <<<"$out")"
  [ $rc = 0 ] && ok || fail "spec gate --self-test rc $rc"
}

run_stage() {
  echo "== stage: $1"
  "stage_$1"
}

if [ "$want" = all ]; then for s in $STAGES; do run_stage "$s"; done; else run_stage "$want"; fi
echo "plan-gate-daybreak-ms1: $checks checks, $fails failed"
[ $fails = 0 ]
