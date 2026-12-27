#!/usr/bin/env bash
#
# Check: no identifier a change adds to the code holds a term the glossary avoids
# (NUC-documents-are-fixed §5: code must use the glossary's terms).
#
# Reads the words each entry of docs/GLOSSARY.md lists under _Avoid:_, as the change has the
# glossary, by avoid_terms of scripts/lib/rules.sh. Reads the lines a change adds to a Rust source
# '*.rs' under crates/ or a protobuf schema '*.proto' under schema/; a renamed file by the lines its
# rename changes. It fails on each identifier on such a line in which an avoided word stands as a
# word part, by the line, the identifier, and the word. Other files, such as Cargo.toml or recorded
# device data, hold no identifier of the code and are not read. The qualifiers of an item are
# ignored: one marked 'alone' counts as the item without that word, and one marked 'in prose'
# counts in code too, since avoid_terms drops both. The glossary has neither today. An item that
# avoid_terms cannot read, of more than three words or with punctuation, stops the check, by the
# line of docs/GLOSSARY.md it starts on and the item, since a check that reads nothing passes on
# anything.
#
# Only identifiers count, never a comment, a doc comment, or a literal. A name inside a string
# literal is out of scope, SQL included: a column node_id in a CREATE TABLE string passes.
#
# Each file is read whole by a lexer, not line by line, so that a line inside a block comment or a
# string that spans lines is told from code: Rust's nested block comments, strings with escapes,
# byte and C strings, raw strings with any number of '#', char literals as against lifetimes, and
# raw identifiers 'r#x'; protobuf's block comments and strings in either quote. A lifetime or a
# label is an identifier.
#
# The word parts of an identifier are split at '_', between a lower case letter or a digit and a
# capital, before the last capital of a run that a lower case letter follows, as in HTTPNode, and
# between letters and digits; they are compared in lower case. A word counts as a part of its own,
# or with 's' or 'es' after it, so 'nodes' counts and 'anodes' does not. A word of several, such
# as 'network area', counts as that many parts in a row. A word does not count where it stands in
# a longer term of the glossary that holds it, such as 'edge' in an entry 'Edge port' and
# EdgePort.
#
# A line may allow its avoided words with a comment on it that holds 'allow-avoided-term:' and the
# reason after it, which may start with any character but a blank, such as 802.1AB, for a name
# an outside source fixes, such as a field of a standard MIB:
#     pub node_id: u32, // allow-avoided-term: the field lldpRemNodeId of a vendor MIB
# A name an outside crate fixes, such as petgraph's NodeIndex, needs the comment on each line that
# writes it, its 'use' line included. That is accepted as it stands; no allow by file or by 'use'.
#
# Pure bash + git + awk. Usage:
#     scripts/check-avoided-terms.sh [--root <dir>]
# The change is the working tree, untracked files included, against the merge base of HEAD with
# origin/main, else main, which is how its table of nuc.toml runs it, in CI too: on a pull request's
# merge checkout that is the pull request's change, on a push to main it is empty. Exit code 0 when
# no added identifier holds an avoided word, 1 otherwise, and 2 on an argument it does not read, a
# glossary it cannot read, or an item of it the check cannot read. With neither origin/main nor
# main, it notes that there is nothing to compare and exits 0, but 2 when the environment sets CI.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/bash.sh"

# shellcheck source-path=SCRIPTDIR source=lib/git.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/git.sh"
# shellcheck source-path=SCRIPTDIR source=lib/rules.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/rules.sh"

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/root.sh"
usage="scripts/check-avoided-terms.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "${ARGS[@]}"

name="Avoided terms check"
# With no main to compare with, a local run ends with a note; in CI, which sets CI, that would let
# every change through unread, as a checkout of depth 1 does, so it fails.
if ! base="$(main_merge_base HEAD)"; then
  if [[ -z "${CI:-}" ]]; then
    echo "$name: nothing to compare — no main to compare with."
    exit 0
  fi
  echo "$name: CI is set but neither origin/main nor main exists, so no change can be read;" \
    "check out with fetch-depth: 0." >&2
  exit 2
fi
range="$(git rev-parse --short "$base")..working tree"

# The glossary as the change has it.
avoid="$(avoid_terms docs/GLOSSARY.md 2>/dev/null)" \
  || { echo "$name ($range): could not read docs/GLOSSARY.md." >&2; exit 2; }
# An item the check cannot read stops it: a check that reads nothing passes on anything.
unread=()
while IFS=$'\t' read -r kind at item of; do
  [[ "$kind" == U ]] || continue
  unread+=("docs/GLOSSARY.md:$at: the item \"$item\" of $of is more than three words or holds\
 punctuation [code/avoided-term:unread]")
done <<< "$avoid"
if ((${#unread[@]})); then
  echo "$name ($range): docs/GLOSSARY.md lists under _Avoid:_ ${#unread[@]} item(s) the check" \
    "cannot read:" >&2
  printf '  - %s\n' "${unread[@]}" >&2
  echo "Write each as one to three words without punctuation, or move it out of the list." >&2
  exit 2
fi
if ! grep -q $'^A\t' <<< "$avoid"; then
  echo "$name ($range): docs/GLOSSARY.md lists no word under _Avoid:_, so nothing to look for."
  exit 0
fi

# The lines the change adds, file by file: 'path<TAB>n n n'. A renamed file counts by the lines its
# rename changes; an untracked file of the working tree by all its lines.
specs=(':(glob)crates/**/*.rs' ':(glob)schema/**/*.proto')
added="$(
  git -c core.quotePath=false diff -U0 -M --no-color --no-ext-diff --diff-filter=AMR \
    "$base" -- "${specs[@]}" \
  | awk '
      function out() { if (file != "" && lines != "") printf "%s\t%s\n", file, lines; lines = "" }
      /^\+\+\+ / { out(); file = substr($0, 5); sub(/^b\//, "", file); next }
      /^@@ / {
        split($3, r, ","); start = substr(r[1], 2) + 0; n = (2 in r) ? r[2] + 0 : 1
        for (i = 0; i < n; i++) lines = lines " " (start + i)
      }
      END { out() }'
  git -c core.quotePath=false ls-files --others --exclude-standard -- "${specs[@]}" \
    | while IFS= read -r f; do
        [[ -f "$f" ]] || continue
        printf '%s\t%s\n' "$f" "$(awk '{ printf " %d", NR }' "$f")"
      done
)"

findings=()
while IFS=$'\t' read -r file lines; do
  [[ -n "$file" && -n "$lines" ]] || continue
  lang=rust
  [[ "$file" == *.proto ]] && lang=proto
  # The avoided words and the glossary's terms reach awk through the environment: an awk of the
  # BWK line refuses a newline in a '-v' value.
  while IFS= read -r f; do [[ -z "$f" ]] || findings+=("$f"); done < <(
    cat -- "$file" 2>/dev/null \
    | AVOID="$avoid" LINES="$lines" LC_ALL=C awk -v file="$file" -v lang="$lang" '
      BEGIN {
        n = split(ENVIRON["LINES"], ls, " "); for (i = 1; i <= n; i++) if (ls[i] != "") wanted[ls[i]] = 1
        n = split(ENVIRON["AVOID"], rows, "\n"); na = 0; nt = 0
        for (i = 1; i <= n; i++) {
          split(rows[i], kv, "\t")
          if (kv[1] == "A") { word[++na] = kv[2]; term[na] = kv[3] }
          else if (kv[1] == "T") terms[++nt] = kv[2]
        }
        st = "code"; depth = 0; hashes = 0; quote = ""
        IDS = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz_"
        for (i = 128; i < 256; i++) IDS = IDS sprintf("%c", i)
        IDC = IDS "0123456789"
      }
      function isid(c) { return c != "" && index(IDS, c) > 0 }
      function isidc(c) { return c != "" && index(IDC, c) > 0 }
      function isup(c) { return c >= "A" && c <= "Z" }
      function islow(c) { return (c >= "a" && c <= "z") || (c != "" && index(IDS, c) > 53) }
      function isdig(c) { return c >= "0" && c <= "9" }
      # split_parts <identifier> — its word parts, in lower case, into P[1..NP].
      function split_parts(id,  i, c, prev, next_c, cur) {
        NP = 0; cur = ""
        for (i = 1; i <= length(id); i++) {
          c = substr(id, i, 1); prev = substr(id, i - 1, 1); next_c = substr(id, i + 1, 1)
          if (c == "_") { if (cur != "") P[++NP] = tolower(cur); cur = ""; continue }
          if (cur != "" && ((isup(c) && (islow(prev) || isdig(prev))) \
              || (isup(c) && isup(prev) && islow(next_c)) \
              || (isdig(c) != isdig(prev)))) { P[++NP] = tolower(cur); cur = "" }
          cur = cur c
        }
        if (cur != "") P[++NP] = tolower(cur)
      }
      # at_parts <words> <from> — whether the parts from that index are the words, the last one
      # with "s" or "es" after it too.
      function at_parts(s, from,  w, k, j, p) {
        k = split(s, w, " ")
        if (from < 1 || from + k - 1 > NP) return 0
        for (j = 1; j <= k; j++) {
          p = P[from + j - 1]
          if (p != w[j] && !(j == k && (p == w[j] "s" || p == w[j] "es"))) return 0
        }
        return 1
      }
      # in_term <i> <from> — whether the word of item i, at that part, stands in a longer term of
      # the glossary that holds it.
      function in_term(i, from,  k, t, tw, m, o, j, ok) {
        k = split(word[i], w2, " ")
        for (t = 1; t <= nt; t++) {
          if (terms[t] == word[i]) continue
          m = split(terms[t], tw, " ")
          for (o = 0; o + k <= m; o++) {
            ok = 1
            for (j = 1; j <= k; j++) if (tw[o + j] != w2[j]) { ok = 0; break }
            if (ok && m > k && at_parts(terms[t], from - o)) return 1
          }
        }
        return 0
      }
      function ident(id,  i, j) {
        if (!(NR in wanted)) return
        split_parts(id)
        for (i = 1; i <= na; i++) {
          if ((NR, i) in told) continue
          for (j = 1; j <= NP; j++) {
            if (at_parts(word[i], j) && !in_term(i, j)) {
              told[NR, i] = 1
              found[++nf] = file ":" NR ": the identifier " id " holds \"" word[i] "\", which docs/GLOSSARY.md lists under _Avoid:_ — write \"" term[i] "\" [code/avoided-term:listed]"
              break
            }
          }
        }
      }
      # raw_end <line> <i> — the end of a raw string closed at i: a quote and the hashes it opened
      # with; 0 where it does not close there.
      function raw_end(s, i,  k) {
        if (substr(s, i, 1) != "\"") return 0
        for (k = 1; k <= hashes; k++) if (substr(s, i + k, 1) != "#") return 0
        return i + hashes
      }
      # char_end <line> <q> — where the Rust char literal that opens with the quote at q closes, or
      # q itself where the quote opens a lifetime or a label. A char is an escape, one ASCII byte,
      # or up to four bytes of a letter beyond ASCII.
      function char_end(s, q,  k) {
        if (substr(s, q + 1, 1) == "\\") {
          k = q + 2; if (substr(s, k, 1) == "\\" || substr(s, k, 1) == "\047") k++
          while (k <= length(s) && substr(s, k, 1) != "\047") k++
          return k
        }
        if (substr(s, q + 2, 1) == "\047") return q + 2
        if (substr(s, q + 1, 1) > "\177") for (k = 3; k <= 5; k++) if (substr(s, q + k, 1) == "\047") return q + k
        return q
      }
      {
        s = $0; len = length(s); i = 1; cmt = ""; nf = 0
        while (i <= len) {
          c = substr(s, i, 1); c2 = substr(s, i, 2)
          if (st == "block") {
            if (c2 == "*/") { depth--; i += 2; if (!depth) st = "code"; continue }
            if (lang == "rust" && c2 == "/*") { depth++; i += 2; continue }
            cmt = cmt c; i++; continue
          }
          if (st == "str") {
            if (hashes >= 0 && quote == "\"" && (e = raw_end(s, i))) { st = "code"; i = e + 1; continue }
            if (hashes < 0 && c == "\\") { i += 2; continue }
            if (hashes < 0 && c == quote) { st = "code"; i++; continue }
            i++; continue
          }
          if (c2 == "//") { cmt = cmt substr(s, i + 2); break }
          if (c2 == "/*") { st = "block"; depth = 1; i += 2; continue }
          if (c == "\"") { st = "str"; quote = c; hashes = -1; i++; continue }
          if (c == "\047") {
            if (lang == "proto") { st = "str"; quote = c; hashes = -1; i++; continue }
            # A char literal is skipped; a lifetime or a label goes on as an identifier.
            i = char_end(s, i) + 1; continue
          }
          if (isdig(c)) { while (i <= len && isidc(substr(s, i, 1))) i++; continue }
          if (isid(c)) {
            j = i; while (j <= len && isidc(substr(s, j, 1))) j++
            id = substr(s, i, j - i); nc = substr(s, j, 1)
            if (lang == "rust") {
              # Byte and C strings, byte chars, raw strings, and raw identifiers.
              if ((id == "b" || id == "c") && nc == "\"") { st = "str"; quote = nc; hashes = -1; i = j + 1; continue }
              if (id == "b" && nc == "\047") { i = char_end(s, j) + 1; continue }
              if (id == "r" || id == "br" || id == "cr") {
                k = j; while (substr(s, k, 1) == "#") k++
                if (substr(s, k, 1) == "\"") { st = "str"; quote = "\""; hashes = k - j; i = k + 1; continue }
                if (id == "r" && k == j + 1 && isid(substr(s, k, 1))) { i = k; continue }
              }
            }
            ident(id); i = j; continue
          }
          i++
        }
        if (nf && !(cmt ~ /allow-avoided-term:[[:space:]]*[^[:space:]]/)) for (k = 1; k <= nf; k++) print found[k]
      }'
  )
done <<< "$added"

if ((${#findings[@]} == 0)); then
  echo "$name ($range): no identifier the change adds under crates/ or schema/ holds a term docs/GLOSSARY.md avoids."
  exit 0
fi
echo "$name ($range): ${#findings[@]} identifier(s) the change adds hold a term docs/GLOSSARY.md avoids (NUC-documents-are-fixed §5):" >&2
printf '  - %s\n' "${findings[@]}" >&2
echo "Write the glossary's term, or allow a name an outside source fixes with 'allow-avoided-term: <reason>' in a comment on its line." >&2
exit 1
