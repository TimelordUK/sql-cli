# Formatter Fidelity

F-numbered log of what the SQL formatter loses or breaks. The rule: **formatting
must not change the query**. Pinned by `tests/formatter_roundtrip_tests.rs`.

## How it is checked

Format a query, parse the result, compare the ASTs, then format again and expect
the same text. No hand-written output is needed, so any query is a test case.

- **Constructs**: one construct per query, pinned as keeps / broken / changed.
- **Parity corpus**: every query, against
  `tests/comparison/formatter_known_failures.txt`. After an expected change,
  rerun with `UPDATE_FORMATTER_BASELINE=1` and read the diff.
- **Examples**: counted, not asserted.
- **CTE extraction** and **comment positions** have their own pinned tables.

"Broken" means the output does not parse. "Changed" means it parses as a
different query, which is worse because nothing tells you.

Two things this cannot see: what the parser discards before the AST exists
([P71](SQL_PARITY.md#p71)), and noise that parses back to the same AST (F13).

## The formatter checks itself

`-F` parses its own output and compares it with the original (`format_checked`
in `ast_formatter.rs`). If they differ, it prints an error and exits non-zero,
and the nvim plugin leaves the buffer alone. So an open finding below means **a
query is refused**, never that it is silently changed. CTE extraction (F2) does
not go through this check.

Accepted as style: comment layout, the case of a generator's name, and the
layout of a JSON request body.

## Where it stands

| Queries | Keeps | Changed | Broken | Does not parse |
|---|---|---|---|---|
| Parity corpus, 2026-12-26 | 216 | 36 | 11 | 4 |
| Parity corpus, 2026-12-27 | 253 | 0 | 10 | 4 |
| Examples, 2026-12-26 | 1074 | 158 | 35 | 8 |
| Examples, 2026-12-27 | 1232 | 0 | 35 | 8 |

This counts what the formatter writes, before its self-check refuses it.

A further 164 example queries format without `--preserve-comments` and are
refused with it. The nvim plugin always passes that flag.

## There are several writers

| Writer | Used by |
|---|---|
| `src/sql/parser/ast_formatter.rs` | `-F`, the nvim plugin, `--show-transformations` |
| `format_select_statement` in `src/analysis/mod.rs` | `--extract-cte`, `--query-at-position` |
| `format_sql_simple` in `nvim-plugin/lua/sql-cli/formatter.lua` | the plugin, whenever `-F` fails |
| `src/sql/parser/formatter.rs` | TUI debug and history views; display only, not surveyed |

## Findings

| # | What happens | Result |
|---|---|---|
| F1 | A comment inside a query is refused, and the plugin's fallback then damages it | changed |
| F2 | Extracting a CTE drops most of its clauses | changed |
| ~~F3~~ | `UNION`, `INTERSECT`, `EXCEPT` and everything after them are dropped | ✅ fixed 2026-12-27 |
| ~~F4~~ | Brackets are dropped | ✅ fixed 2026-12-27 |
| ~~F5~~ | A plain table's alias is dropped | ✅ fixed 2026-12-27 |
| ~~F6~~ | `QUALIFY` is dropped | ✅ fixed 2026-12-27 |
| ~~F7~~ | `PIVOT` after `FROM` is dropped | ✅ fixed 2026-12-27 |
| ~~F8~~ | `x.*` becomes `*` | ✅ fixed 2026-12-27 |
| ~~F9~~ | `DELIMITER` is dropped from a WEB CTE | ✅ fixed 2026-12-27 |
| F10 | Quotes are lost: `'it''s'`, `AS "Total Sales"`, `"my table"`, and quoted names in `EXCLUDE`, `PARTITION BY` and before a method | refused |
| F11 | Forms written wrongly: `CAST`, `TRY_CAST`, `UNNEST`, tuple `IN`, an aliased derived table in a JOIN, `DateTime()` | refused |
| F12 | JSON request bodies are re-indented and their keys sorted | same JSON |
| F13 | Noise: `COUNT('*')`, `a \|\| b` written as `TEXTJOIN('', 1, a, b)`, `AS expr_1`, default window frames written out, a blank line after `SELECT` under a `WITH` | same query |
| F14 | Scripts with several statements or `GO` are refused | refused |
| F15 | With `--preserve-comments` the lexer has its own keyword table, so some queries are refused only there | refused |

### F1 — Comments inside a query
`docs/COMMENT_PRESERVATION_COMPLETE.md` covers phases 1–4: comments before a
statement and at its end. Phase 5, comments inside it, was never built.
`SelectItem` has comment fields, but the parser always fills them with nothing
and the formatter never reads them. Anywhere else, the comment token reaches
the grammar, which stops there.

The plugin then falls back to `format_sql_simple`, which works on text:
- `SELECT a, -- first⏎ b` becomes `SELECT a, -- first b`. `b` is now a comment.
- `'x  and  y'` is split over two lines inside the string.
- Whole-line comments move to the top, away from what they describe.

**Suggested fix.** First, make the plugin leave the text alone when `-F` fails;
that is small and stops the damage. Then keep comments out of the grammar
entirely: let `advance()` set comments aside, and attach them to the node being
built. Teaching each parse function to expect a comment token would mean
changing all of them, and missing one means a refused query.

### F2 — CTE extraction
`--extract-cte` writes only the select list, a table name, `WHERE` and `LIMIT`.
JOIN, GROUP BY, HAVING, ORDER BY, OFFSET, DISTINCT, set operations, derived
tables, table functions, aliases, column prefixes, a CTE column list and
`DELIMITER` all vanish. Keeping `LIMIT` but not `ORDER BY` returns different rows.

**Suggested fix.** Delete this writer and call the AST formatter, with its
self-check.

### F11 — No fallback
The last arm of `format_expression` prints Rust debug text for any variant it
does not know. Remove it, so that a new variant is a compile error.

### F12 — JSON bodies: decide first
Indenting the body looks deliberate, and the server gets the same JSON. Sorting
the keys probably was not intended. Either keep the indenting and preserve key
order, or leave the body as written. Numbers too long for a 64-bit float also
lose digits, which the self-check does not see.

### F15 — Two keyword tables
`next_token_skip_comments` and `next_token_with_comments` in `lexer.rs` each
decide what is a keyword. `DATETIME` is one only in the first, `RANGE` only in
the second, and the second also takes `ORDER` and `GROUP` without `BY`, so
`SELECT group FROM t` is refused there. `RANGE` window frames were refused too
until 2026-12-27, which meant a formatted window query could not be formatted
again.

**Suggested fix.** One keyword function for both, together with F1's parser half.

## Order

Parity work comes first (agreed 2026-12-27). What is left here fails visibly,
except F2.

1. F2: move extraction onto the AST formatter. The only silent one left.
2. F10 and F11.
3. F1, parser half, and F15: comments anywhere, one keyword table.
4. F12 (after the decision), F13, F14.
