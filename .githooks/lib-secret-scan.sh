# shellcheck shell=bash
# Shared secret-scanning gate for the pre-commit and pre-push hooks.
#
# Source: gitops-production/scripts/hooks/lib-secret-scan.sh
# Install: gitops-production/scripts/hooks/install.sh copies this next to the
#          hooks, at <repo>/.git/hooks/lib-secret-scan.sh.
#
# ⛔ ONE COPY, TWO HOOKS. The commit gate and the push gate must agree about
# what a secret is; two copies of this logic would drift within a month, and
# the divergence would be invisible until one of them let something through.
# tests/test-secret-scan-gate.py asserts both hooks source this file.
#
# The caller must define `ss_log <line>` before sourcing (both hooks have their
# own logger and their own log file). Everything here prints PLAIN TEXT — the
# colour variables are the caller's business, and referencing an undefined one
# under `set -u` would abort the hook.
#
# ═══════════════════════════════════════════════════════════════════════════
# TWO TIERS, and why the second only warns
# ═══════════════════════════════════════════════════════════════════════════
#   A (BLOCK) — the repo carries its own .betterleaks.toml. It has declared the
#               tool and owns its rules + baseline. Today: gitops-production.
#   B (WARN)  — no repo config; the fleet config that install.sh dropped in
#               <git-common-dir>/betterleaks-fleet.toml is used instead.
#
# For tier-B repos, CI is a PR-RANGE scan: it only ever judges lines a PR adds.
# A local hook that BLOCKS is a strict superset of that, and #2316/#2329 both
# recorded what happens then — a local gate stricter than CI teaches
# `--no-verify` within a day, after which nothing runs at all.
# `SECRETS_BLOCK=1` escalates tier B for anyone who wants it.
#
# ═══════════════════════════════════════════════════════════════════════════
# THE FOUR WAYS A SECRET SCANNER REPORTS A MEANINGLESS GREEN
# ═══════════════════════════════════════════════════════════════════════════
# Every one of these has happened in this fleet, so every one is handled
# explicitly rather than assumed away:
#
#   1. binary absent       -> tier A blocks (a repo shipping .betterleaks.toml
#                             demands the tool), tier B warns. Never silent.
#   2. scanner too old     -> gitleaks 8.21.2's `--redact` overwrote the
#      combined with a         Match/Secret fields its own baseline comparison
#      baseline                reads, so every baselined finding resurfaced
#                              (measured on gitops-production: 30 findings vs
#                              14). The swap to betterleaks dropped that
#                              specific bug, but the RULE it taught is kept:
#                              a baseline is only trustworthy on a version that
#                              was validated with it, so ss_at_least_1_10
#                              refuses to BLOCK on anything older.
#   3. "scanned ~0 bytes"  -> the exact signature of the pre-push stanza that
#                             reported "no leaks found / exit 0" for three
#                             months while scanning an empty index (#2797).
#   4. rules never loaded  -> a config typo that disables every rule looks
#                             IDENTICAL to a clean tree. Measured: with the
#                             rules stripped, a real staged token reported
#                             "no secrets". A canary decoy is the only cheap
#                             way to tell those two apart.
#
# ⚠️ NO ARRAYS for the optional --baseline-path. /bin/bash on the dev Macs is
# 3.2.57, where `"${arr[@]}"` on an EMPTY array under `set -u` is a fatal
# "unbound variable" — i.e. every tier-B repo, i.e. all but one. Keep the
# if/else even though it repeats the command line.

# shellcheck disable=SC2034  # SS_TIER/SS_BLOCKING are read by the SOURCING hooks.
SS_CFG=""
SS_BASELINE=""
SS_TIER=""
SS_BLOCKING=0

# Resolve which config governs this repo. Returns 1 if there is none at all.
ss_detect_config() {
    local gitdir
    gitdir="$(git rev-parse --git-common-dir 2>/dev/null || true)"

    SS_CFG=""
    SS_BASELINE=""
    SS_TIER="B"
    SS_BLOCKING=0

    if [ -f ".betterleaks.toml" ]; then
        SS_CFG=".betterleaks.toml"
        SS_TIER="A"
        SS_BLOCKING=1
        [ -f ".betterleaks.baseline.json" ] && SS_BASELINE=".betterleaks.baseline.json"
        return 0
    fi
    # Legacy name, same schema: betterleaks reads a `.gitleaks.toml` unchanged,
    # so a repo that has not been renamed yet still owns its rules and its
    # baseline. Falling through here would silently downgrade it to the fleet
    # config, which is the one outcome this tier exists to prevent.
    if [ -f ".gitleaks.toml" ]; then
        SS_CFG=".gitleaks.toml"
        SS_TIER="A"
        SS_BLOCKING=1
        [ -f ".gitleaks.baseline.json" ] && SS_BASELINE=".gitleaks.baseline.json"
        return 0
    fi
    if [ -n "$gitdir" ] && [ -f "$gitdir/betterleaks-fleet.toml" ]; then
        SS_CFG="$gitdir/betterleaks-fleet.toml"
        [ "${SECRETS_BLOCK:-0}" = "1" ] && SS_BLOCKING=1
        return 0
    fi

    ss_log "WARN  No secret-scan config: neither ./.betterleaks.toml nor ${gitdir:-.git}/betterleaks-fleet.toml"
    ss_log "      Re-run gitops-production/scripts/hooks/install.sh to install the fleet config."
    return 1
}

# betterleaks is a 1.x product; 1.10.1 is the version CI pins and the one that
# was validated for baseline suppression under --redact at the 2026-11-13 swap.
# A baseline is only as trustworthy as the build that produced it, so anything
# older may proceed but may not BLOCK.
ss_at_least_1_10() {
    local v major minor
    v="$(betterleaks version 2>/dev/null | tr -d '[:space:]')"
    v="${v#v}"
    major="${v%%.*}"
    minor="${v#*.}"; minor="${minor%%.*}"
    case "${major}${minor}" in ''|*[!0-9]*) return 2 ;; esac
    [ "$major" -gt 1 ] && return 0
    [ "$major" -eq 1 ] && [ "$minor" -ge 10 ] && return 0
    return 1
}

# Proves the detector is alive against THIS config, in ~200ms.
#
# OUTSIDE the worktree deliberately (mktemp -d): a decoy written into the tree
# would be picked up by the real scan and manufacture a finding.
#
# The decoy is SPLIT across two literals on purpose — written whole, this file
# would itself contain a live-shaped 43-char token and the gate would flag its
# own source. Do not tidy it into one string. Same value as
# .github/workflows/secret-scan.yml and .github/actions/secret-scan/action.yml,
# so all three canaries move together on a scanner bump.
ss_canary() {
    local dir out rc _e
    dir="$(mktemp -d)" || return 2
    local _d1='Xq7-Zm2_Kt9Rb4Nv6Ws1Yc8Pf3Hj5Ld0'
    local _d2='Ge-Ao_Iu2Qz'
    printf 'do_post canary %s%s\n' "$_d1" "$_d2" > "$dir/decoy.sh"
    # ⚠️ SAVE AND RESTORE errexit, never `set +e; …; set -e`. pre-push runs with
    # `set -e` and pre-commit deliberately does NOT ("re-enabling errexit would
    # silently change the error semantics of every line after this one"). A bare
    # `set -e` here would turn pre-commit into a different hook from this point on.
    case $- in *e*) _e=1 ;; *) _e=0 ;; esac
    set +e
    out="$(betterleaks dir "$dir" --config "$SS_CFG" --redact --no-banner --verbose 2>&1)"
    rc=$?
    [ "$_e" = "1" ] && set -e
    rm -rf "$dir"
    # Both halves matter: a non-zero exit proves SOMETHING fired, the RuleID
    # grep proves it was the rule this whole lane exists for.
    [ "$rc" -eq 0 ] && return 1
    printf '%s' "$out" | grep -q 'nonagentic-licenses-token' || return 1
    return 0
}

# Preflight: binary, version-vs-baseline, canary.
# Returns 0 = proceed, 1 = gate FAILED (caller must block if SS_BLOCKING).
ss_preflight() {
    if ! command -v betterleaks >/dev/null 2>&1; then
        if [ "$SS_TIER" = "A" ]; then
            ss_log "FAIL  betterleaks is not installed, and this repo ships a .betterleaks.toml."
            ss_log "      brew install betterleaks   (CI pins 1.10.1 — see .github/workflows/secret-scan.yml)"
            return 1
        fi
        ss_log "WARN  betterleaks not installed — NOT scanned for secrets. brew install betterleaks"
        return 2
    fi

    if [ -n "$SS_BASELINE" ] && ! ss_at_least_1_10; then
        ss_log "WARN  betterleaks $(betterleaks version 2>/dev/null) < 1.10 with a baseline: this"
        ss_log "      build was never validated against it, so the result is not trustworthy"
        ss_log "      in either direction. Downgrading to warn-only. brew upgrade betterleaks"
        SS_BLOCKING=0
    fi

    if ! ss_canary; then
        ss_log "FAIL  CANARY FAILED — a planted licence-shaped token was NOT detected by"
        ss_log "      nonagentic-licenses-token using $SS_CFG. The rules are not loading, so a"
        ss_log "      clean result below would mean nothing."
        return 1
    fi
    return 0
}

# ss_changed_paths <scanner args...> — the paths the pending git-mode scan covers.
#
# The vacuity floor needs to know WHICH files the scan was asked about, so a
# `scanned ~0 bytes` result can be attributed: every path the scanner skips by rule
# is a correct zero, not a broken scanner. Derived from the same mode the scan uses,
# so the two cannot drift apart.
ss_changed_paths() {
    local mode1="${1:-}" mode2="${2:-}" arg3="${3:-}" rc=0 out=""
    case "$mode1 $mode2" in
        "git --staged")
            out="$(git diff --cached --name-only --diff-filter=d 2>/dev/null)" || rc=$?
            ;;
        "git --log-opts")
            # The callers append `-m` to the range; strip exactly that suffix.
            local range="${arg3% -m}"
            [ -n "$range" ] || return 1
            # shellcheck disable=SC2086  # a rev range is built for word-splitting
            out="$(git log --name-only --pretty=format: $range 2>/dev/null | sort -u)" || rc=$?
            ;;
        *)
            return 1
            ;;
    esac
    [ "$rc" -eq 0 ] || return 1
    printf '%s\n' "$out" | sed '/^[[:space:]]*$/d'
}

# ss_vacuity_explained_by_paths <scanner args...>
#
# Returns 0 when the scanner ALSO examines 0 bytes for the same paths in `dir` mode.
# That proves the zero came from a path rule — lockfiles, generated trees, the config's
# own allowlist — rather than from a broken git mode: the same files under the same
# basenames are skipped again. If `dir` mode reads any of them, the git-mode scan is
# the defect and the caller must keep failing closed.
#
# Measured 2026-11-13: betterleaks skips a staged `Cargo.lock` by its OWN rules (both
# the fleet config and a repo config that never mentions it), so a lock-only commit
# scanned 0 bytes and the floor blocked it while the scanner was perfectly healthy.
ss_vacuity_explained_by_paths() {
    local paths dir out p n=0 rc=0 _e cfg_only=1
    paths="$(ss_changed_paths "$@")" || return 1
    [ -n "$paths" ] || return 1
    dir="$(mktemp -d)" || return 1
    while IFS= read -r p; do
        [ -n "$p" ] || continue
        case "$p" in
            .betterleaks.toml|.gitleaks.toml|.betterleaks.baseline.json|.gitleaks-baseline.json|.secrets.baseline) ;;
            *) cfg_only=0 ;;
        esac
        mkdir -p "$dir/$(dirname "$p")" 2>/dev/null || continue
        if [ "${2:-}" = "--staged" ]; then
            git show ":$p" > "$dir/$p" 2>/dev/null || continue
        else
            cp "$p" "$dir/$p" 2>/dev/null || continue
        fi
        n=$((n + 1))
        [ "$n" -ge 50 ] && break
    done <<EOF
$paths
EOF
    if [ "$n" -eq 0 ]; then
        rm -rf "$dir"
        return 1
    fi
    # A finding here (rc != 0) means the path is NOT skipped: fail closed.
    case $- in *e*) _e=1 ;; *) _e=0 ;; esac
    set +e
    out="$(betterleaks dir "$dir" --config "$SS_CFG" --redact --no-banner --verbose 2>&1)"
    rc=$?
    [ "$_e" = "1" ] && set -e
    rm -rf "$dir"
    [ "$rc" -eq 0 ] || return 1
    if [ "$cfg_only" -eq 1 ]; then
        # ⛔ Config-only changes are NOT short-circuited. git mode excludes the
        # scanner's own config/baseline by basename, but `dir` mode reads it as
        # ordinary data (measured 2026-11-15: 13,444 bytes for the fleet config),
        # so the probe still examines the change — including a credential pasted
        # into the config. Pass on "examined, no findings", never on "examined
        # nothing". Without this branch a commit touching only `.betterleaks.toml`
        # could not pass: git mode yields 0 bytes and dir mode yields content,
        # which is the "mode defect" shape the caller must otherwise refuse.
        return 0
    fi
    printf '%s' "$out" | grep -qE 'scanned ~0 bytes'
}

# ss_scan <log-file> <has-content: 0|1> <scanner args...>
#
# <has-content> drives the vacuity floor: "scanned ~0 bytes" is only a defect
# when there was something to scan. A deletion-only commit, or a push whose
# range legitimately adds nothing, yields 0 bytes and must not false-fail.
#
# Returns 0 = clean, 1 = findings, 2 = vacuous.
ss_scan() {
    local logfile="$1" has_content="$2"; shift 2
    local out rc _e

    # --redact unconditionally: this output is appended to a .local-ci-*.txt on
    # disk, and a live credential must not be copied into a second file.
    #
    # --legacy-print: betterleaks' default verbose renderer prints an
    # `attributes:` tree, so the `RuleID|File:|Line:` grep at the bottom of this
    # function would print NOTHING and a blocked commit would give the developer
    # no idea what tripped it. --legacy-print restores the gitleaks key/value
    # block. It requires --verbose, which is always passed here.
    case $- in *e*) _e=1 ;; *) _e=0 ;; esac
    set +e
    if [ -n "$SS_BASELINE" ]; then
        out="$(betterleaks "$@" --config "$SS_CFG" --baseline-path "$SS_BASELINE" \
                 --redact --no-banner --legacy-print --verbose 2>&1)"
        rc=$?
    else
        out="$(betterleaks "$@" --config "$SS_CFG" \
                 --redact --no-banner --legacy-print --verbose 2>&1)"
        rc=$?
    fi
    [ "$_e" = "1" ] && set -e

    printf '%s\n' "$out" >> "$logfile"

    if [ "$has_content" = "1" ] && printf '%s' "$out" | grep -qE 'scanned ~0 bytes'; then
        # A zero-byte git scan has two causes. If the same paths also scan zero in
        # `dir` mode, the scanner skipped them by rule (lockfiles, generated trees,
        # the config allowlist) and the result is correct. If `dir` mode reads them,
        # the git mode is broken and the floor must still fail closed.
        if ss_vacuity_explained_by_paths "$@"; then
            ss_log "OK    No scannable content: the git-mode scan skipped every changed path"
            ss_log "      by rule ($SS_CFG, the scanner's own config/baseline, or its"
            ss_log "      built-in exclusions)."
            return 0
        fi
        ss_log "FAIL  betterleaks scanned ~0 bytes although there was content to scan."
        ss_log "      Nothing was examined, so this is not a pass."
        return 2
    fi

    # Mirror of action.yml's fail-closed half. The floor above can only fire on
    # a string the scanner CHOOSES to print; if that string is gone the floor is
    # unevaluatable, not satisfied — and "I could not check" must never read as
    # "it passed".
    #
    # This matters MORE here than in CI, not less. CI pins betterleaks 1.10.1 by
    # sha256 (action.yml), so its output format is frozen until someone
    # deliberately bumps the pin. The hooks take whatever `brew install
    # betterleaks` produced and float with every `brew upgrade` — which is
    # exactly why ss_at_least_1_10 exists. So a format change lands HERE first,
    # on the only tier that can actually PREVENT a secret leaving the machine
    # (branch protection is unavailable on this plan).
    #
    # The canary cannot cover this: ss_canary runs `betterleaks dir` on a temp
    # directory, a different scan MODE from the `git --staged` / `git
    # --log-opts` calls below. A mode-specific vacuity passes the canary and
    # exits 0 — the #2797 shape exactly. Measured 2026-08-17 with a stub
    # gitleaks that dropped the line: main's lib said "OK No secrets found"
    # and LANDED a commit with a live-shaped token staged.
    #
    # Order matters: `scanned ~0 bytes` also matches `scanned ~`, so the
    # specific test above must short-circuit before this general one.
    if [ "$has_content" = "1" ] && ! printf '%s' "$out" | grep -qE 'scanned ~'; then
        ss_log "FAIL  betterleaks printed no 'scanned ~N bytes' line, so the vacuity floor"
        ss_log "      could not be evaluated. Failing closed rather than trusting an"
        ss_log "      unverifiable pass. Check: betterleaks version"
        return 2
    fi

    if [ "$rc" -eq 0 ]; then
        ss_log "OK    No secrets found"
        return 0
    fi

    printf '%s' "$out" | grep -E 'RuleID|File:|Line:' | head -40 | while IFS= read -r l; do
        ss_log "      $l"
    done
    return 1
}
