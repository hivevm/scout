# shellcheck shell=bash
# How the project's own scripts read the glossary: avoid_terms, which
# scripts/check-avoided-terms.sh sources.

# avoid_terms <glossary> — the items an entry of the glossary lists under _Avoid:_, its lines
# joined, split at commas and semicolons, without a leading 'and', a trailing period, italics, code
# span backticks, or a placeholder in angle brackets. Each item it reads is 'A<TAB>word<TAB>term':
# one to three words in lower case, letters beyond ASCII among them; an item that ends in 'alone'
# or 'in prose' reads as the item without those words. Each item it cannot read, of more than three
# words or with punctuation, is 'U<TAB>line<TAB>item<TAB>term', by the line it starts on, and each
# term is 'T<TAB>term' in lower case. An entry is its '- **Term**' line and the indented lines
# after it; prose outside one lists nothing (NUC-documents-are-fixed §5); an indented list item
# ends a list.
avoid_terms() {
  [[ -f "$1" ]] || return 0
  awk '
    # take <list> <line> — the items of a list from that line, "\003" where a line of it breaks.
    function take(s, line,  n, i, k, w, q, at, parts, parts2) {
      n = split(s, parts, /[,;]/); for (i = 1; i <= n; i++) {
        w = " " parts[i] " "; q = w; sub(/[^[:space:]\003].*/, "", q); at = line + gsub(/\003/, "", q); line += gsub(/\003/, "", w); gsub(/[*`]/, "", w)
        while (match(w, /[^[:alnum:]]_|_[^[:alnum:]]/)) w = substr(w, 1, RSTART - 1 + (substr(w, RSTART, 1) != "_")) substr(w, RSTART + 1 + (substr(w, RSTART, 1) != "_"))
        w = tolower(w); gsub(/[[:space:]]+/, " ", w); gsub(/^ (and )?| ?[.]? ?$/, "", w)
        if (w == "" || w ~ /[<>]/) continue
        q = ""; if (w ~ / alone$/) { q = "alone"; sub(/ alone$/, "", w) } else sub(/ in prose$/, "", w)
        k = split(w, parts2, " ")
        if (k > 3 || w ~ /^[-.\047]/ || w ~ /[\[\]!"#$%&()*+,\/:;<=>?@\\^_`{|}~]/) printf "U\t%d\t%s\t%s\n", at, w (q ? " " q : ""), term
        else printf "A\t%s\t%s\n", w, term
      }
    }
    function done() { if (open) take(list, from); open = 0 }
    /^- \*\*[^*]+\*\*/ { done(); term = $0; sub(/^- \*\*/, "", term); sub(/\*\*.*/, "", term); entry = 1; printf "T\t%s\n", tolower(term) }
    !/^- \*\*/ && !/^[[:space:]]+[^[:space:]]/ { done(); entry = 0; term = "" }
    /^[[:space:]]+([-*+]|[0-9]+\.)[[:space:]]/ { done() }
    entry && open && !index($0, "_Avoid:_") && /^[[:space:]]+[^[:space:]-]/ { list = list "\003" $0; next }
    entry && term != "" && index($0, "_Avoid:_") { done(); open = 1; from = NR; list = substr($0, index($0, "_Avoid:_") + 8) }
    END { done() }
  ' "$1"
}
