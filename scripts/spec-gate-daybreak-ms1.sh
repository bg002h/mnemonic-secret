#!/usr/bin/env bash
# spec-gate-daybreak-ms1.sh — machine checks for design/SPEC_daybreak_ms1.md (Daybreak ms-1, MS-01..MS-18).
#
# Checks (from the spec's ```gate block and its sections):
#   cite base PATH:LINE TEXT   TEXT (fixed string) is on line LINE of PATH at the base commit
#   slug base SLUG             FOLLOWUPS at base has the line `[SLUG] status=open`
#   heading base SLUG          FOLLOWUPS at base has a `### `SLUG`` heading
#   pcite TEXT                 TEXT is inside an added (+) line of the reference patch (sha256 pinned)
#   run base|patch RC CMD      CMD (bash, `ms` on PATH = that build, PH = the abandon..about phrase,
#                              fresh temp dir) exits RC; each following `out stdout|stderr TEXT` is
#                              a fixed-string substring of that stream
#   errata                     every MS-01..MS-18 has a `Daybreak 2026-12-13 (... MS-xx` line in the
#                              seven edited specs
#   trace                      TRACE test names (section 7) are unique
#   tests-that-change          every section 4 test name is a `fn` at base
#
# NOT COVERED: behaviour that differs from both base and the patch (DP2 JSON shapes, BRIAN-1 texts,
# DP5 decode/combine --out, the strict-verb `?` text, the MS-15 text) is not executed: no binary has
# it yet; the plan's RED rows carry it. Prose, wording quality, the tk-R and gui-R lists, and
# whether a cite supports the sentence citing it are not checked.
#
# Usage: scripts/spec-gate-daybreak-ms1.sh [--self-test]
# Env:   MS_BASE_BIN, MS_PATCH_BIN  prebuilt `ms` binaries (else built under GATE_CACHE)
#        DAYBREAK_PATCH             the reference patch (default the Daybreak drop path)
#        GATE_CACHE                 build/work dir (default /scratch/cache/spec-gate-daybreak-ms1)
#        SPEC                       spec file (default design/SPEC_daybreak_ms1.md)
#        GATE_STATIC_ONLY=1         skip `run` rows (the self-test uses it)
set -uo pipefail

BASE=976f54b73d96b176d3bb40a17f38129275bb8a43
PATCH_SHA=fa9fde018fcbd4ed275597a6edb6577988ad099132a336401d9ef2f412030137
REPO=$(git -C "$(dirname "$0")/.." rev-parse --show-toplevel)
SPEC=${SPEC:-$REPO/design/SPEC_daybreak_ms1.md}
DAYBREAK_PATCH=${DAYBREAK_PATCH:-/scratch/code/codex-tmp/daybreak-2026-12-13/ms-patches/mnemonic-secret.patch}
GATE_CACHE=${GATE_CACHE:-/scratch/cache/spec-gate-daybreak-ms1}
PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'
export PH

if [ "${1:-}" = "--self-test" ]; then
  tmp=$(mktemp -d "$GATE_CACHE.selftest.XXXX" 2>/dev/null || mktemp -d)
  rc_all=0
  for bad in 'cite base crates/ms-cli/src/out.rs:99 THIS TEXT IS NOT ON THAT LINE' \
             'pcite THIS TEXT IS NOT IN THE PATCH' \
             'slug base no-such-followups-slug'; do
    awk -v bad="$bad" '{print} /^```gate$/{print bad}' "$SPEC" > "$tmp/spec.md"
    if SPEC="$tmp/spec.md" GATE_STATIC_ONLY=1 "$0" > "$tmp/out.txt" 2>&1; then
      echo "SELF-TEST FAIL: planted '$bad' passed"; rc_all=1
    else
      grep -q '^FAIL' "$tmp/out.txt" && echo "SELF-TEST ok: planted '$bad' fails ($(grep -c '^FAIL' "$tmp/out.txt") FAIL)"
    fi
  done
  SPEC="$SPEC" GATE_STATIC_ONLY=1 "$0" > "$tmp/clean.txt" 2>&1 || { echo "SELF-TEST FAIL: unplanted spec fails"; rc_all=1; }
  rm -rf "$tmp"
  [ $rc_all = 0 ] && echo "SELF-TEST PASS"
  exit $rc_all
fi

fails=0; checks=0
ok()   { checks=$((checks+1)); }
fail() { checks=$((checks+1)); fails=$((fails+1)); echo "FAIL $*"; }

[ -f "$DAYBREAK_PATCH" ] || { echo "FAIL patch missing: $DAYBREAK_PATCH"; exit 1; }
got=$(sha256sum "$DAYBREAK_PATCH" | cut -d' ' -f1)
[ "$got" = "$PATCH_SHA" ] || { echo "FAIL patch sha256 $got != $PATCH_SHA"; exit 1; }
git -C "$REPO" cat-file -e "$BASE^{commit}" || { echo "FAIL base $BASE missing"; exit 1; }
FOLLOWUPS=$(git -C "$REPO" show "$BASE:design/FOLLOWUPS.md")
ADDED=$(grep '^+' "$DAYBREAK_PATCH" | grep -v '^+++')

build() { # $1 = worktree dir; prints the binary path
  ( cd "$1" && cargo build --locked -q -p ms-cli >&2 ) || return 1
  echo "$1/target/debug/ms"
}
need_bins() {
  [ -n "${MS_BASE_BIN:-}" ] && [ -n "${MS_PATCH_BIN:-}" ] && return 0
  mkdir -p "$GATE_CACHE"
  if [ -z "${MS_BASE_BIN:-}" ]; then
    [ -d "$GATE_CACHE/base" ] || git -C "$REPO" worktree add -q --detach "$GATE_CACHE/base" "$BASE"
    MS_BASE_BIN=$(build "$GATE_CACHE/base") || { echo "FAIL base build"; exit 1; }
  fi
  if [ -z "${MS_PATCH_BIN:-}" ]; then
    if [ ! -d "$GATE_CACHE/patch" ]; then
      git -C "$REPO" worktree add -q --detach "$GATE_CACHE/patch" "$BASE"
      git -C "$GATE_CACHE/patch" apply "$DAYBREAK_PATCH" || { echo "FAIL patch does not apply"; exit 1; }
    fi
    MS_PATCH_BIN=$(build "$GATE_CACHE/patch") || { echo "FAIL patch build"; exit 1; }
  fi
}

# ---- the gate block ----
block=$(awk '/^```gate$/{f=1;next} /^```$/{f=0} f' "$SPEC")
[ -n "$block" ] || { echo "FAIL no gate block in $SPEC"; exit 1; }
[ "${GATE_STATIC_ONLY:-0}" = 1 ] || need_bins

run_pending=""; run_out=""; run_err=""; run_dir=""
while IFS= read -r line; do
  kind=${line%% *}; rest=${line#* }
  case "$kind" in
    cite)
      where=${rest#base }; loc=${where%% *}; text=${where#* }
      path=${loc%:*}; n=${loc##*:}
      if git -C "$REPO" show "$BASE:$path" 2>/dev/null | sed -n "${n}p" | grep -qF -- "$text"; then ok
      else fail "cite $path:$n :: $text"; fi ;;
    slug)
      s=${rest#base }
      if grep -qF -- "[$s] status=open" <<<"$FOLLOWUPS"; then ok; else fail "slug $s not open at base"; fi ;;
    heading)
      s=${rest#base }
      if grep -qF -- "### \`$s\`" <<<"$FOLLOWUPS"; then ok; else fail "heading $s missing at base"; fi ;;
    pcite)
      if grep -qF -- "$rest" <<<"$ADDED"; then ok; else fail "pcite :: $rest"; fi ;;
    run)
      [ "${GATE_STATIC_ONLY:-0}" = 1 ] && { run_pending=skip; continue; }
      which=${rest%% *}; rest2=${rest#* }; want=${rest2%% *}; cmd=${rest2#* }
      bin=$MS_BASE_BIN; [ "$which" = patch ] && bin=$MS_PATCH_BIN
      run_dir=$(mktemp -d "$GATE_CACHE/run.XXXX"); mkdir -p "$run_dir/bin"; ln -s "$bin" "$run_dir/bin/ms"
      ( cd "$run_dir" && PATH="$run_dir/bin:$PATH" bash -c "$cmd" > "$run_dir/stdout" 2> "$run_dir/stderr" < /dev/null ); rc=$?
      if [ "$rc" = "$want" ]; then ok; else fail "run $which rc=$rc want $want :: $cmd"; fi
      run_out="$run_dir/stdout"; run_err="$run_dir/stderr"; run_pending=yes ;;
    out)
      [ "$run_pending" = skip ] && continue
      stream=${rest%% *}; text=${rest#* }
      f=$run_out; [ "$stream" = stderr ] && f=$run_err
      if grep -qF -- "$text" "$f"; then ok; else fail "out $stream lacks :: $text"; fi ;;
    "") ;;
    *) fail "unknown gate line :: $line" ;;
  esac
done <<<"$block"
[ "${GATE_STATIC_ONLY:-0}" = 1 ] || rm -rf "$GATE_CACHE"/run.*

# ---- errata coverage ----
specs="SPEC_ms_cli_v0_1.md SPEC_ms_hashlock.md FIX_stdio_contract.md SPEC_ms_v0_1.md SPEC_codex32_vendor_fork_cluster.md SPEC_ms_v0_2_kofn.md SPEC_wave2_secret_hygiene_ms.md"
for i in $(seq -w 1 18); do
  if (cd "$REPO/design" && cat $specs) | grep -qE "Daybreak 2026-12-13 \([^)]*MS-$i"; then ok; else fail "errata: no Daybreak line for MS-$i"; fi
done

# ---- TRACE uniqueness (section 7 table, third column) ----
names=$(awk '/^## 7\. TRACE/{f=1;next} /^## 8\./{f=0} f && /^\| T[0-9]/' "$SPEC" \
  | awk -F'|' '{print $4}' | grep -oE '`[A-Za-z0-9_.:/-]+`' | tr -d '`' | sed 's/.*:://' | grep -E '^[a-z0-9_]+$' | sort)
dups=$(uniq -d <<<"$names")
if [ -z "$dups" ]; then ok; else fail "TRACE duplicate test names: $dups"; fi
[ "$(wc -l <<<"$names")" -ge 49 ] && ok || fail "TRACE has fewer than 49 test names"

# ---- tests that change exist at base (section 4) ----
while IFS= read -r l; do
  l=${l%% (*}; l=${l%% -> *}; l=${l%% becomes *}
  path=$(grep -oE '`crates/[^`]+\.rs' <<<"$l" | head -1 | tr -d '`')
  for tok in $(grep -oE '`[A-Za-z0-9_./:-]+`' <<<"$l" | tr -d '`'); do
    name=${tok##*::}
    [[ "$name" =~ ^[a-z0-9_]+$ ]] || continue
    if [ -n "$path" ]; then
      git -C "$REPO" show "$BASE:$path" 2>/dev/null | grep -qE "fn $name\b" && ok || fail "tests-that-change: fn $name not in $path at base"
    else
      git -C "$REPO" grep -qE "fn $name\b" "$BASE" -- crates && ok || fail "tests-that-change: fn $name not found at base"
    fi
  done
done < <(awk '/^## 4\. Tests that change/{f=1;next} /^## 5\./{f=0} f && /^- /' "$SPEC")

echo "spec-gate-daybreak-ms1: $checks checks, $fails failed"
[ $fails = 0 ]
