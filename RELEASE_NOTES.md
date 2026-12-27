# SQL CLI v1.88.0

**Release Date:** December 27, 2026

## 📢 Release Notes

Unknown table names are now errors; use the file's name or data. UNION, INTERSECT and EXCEPT now read the right tables, and ORDER BY/LIMIT apply to the whole result. A real column now wins over a SELECT alias of the same name. Correlated subqueries are refused instead of giving wrong answers. The formatter no longer drops parts of a query. See CHANGELOG.md for details.

## 📊 Release Overview
- **Commits in this release:** 21
- **Files updated:** 99

## ✨ Highlights

### 🔍 Enhanced Debugging
- **Better Diagnostics**: Improved error messages and state dumps

## 📝 Changes by Category

### 🚀 New Features
- refuse every correlated subquery instead of answering wrongly (P3 step 3)

### 🐛 Bug Fixes
- ORDER BY and LIMIT after a UNION apply to the whole result (P78)
- an unknown table name is an error; UNION arms read their own FROM (P70, P76, P77)
- a real column wins over a SELECT alias (P72)
- a method call keeps its table prefix (P71)
- keep every clause and bracket, and refuse to change a query
- leave the buffer alone when formatting fails (F1)

### 📚 Documentation
- changelog for the parity and formatter fixes since v1.87.0

<details>
<summary>📋 View all commits</summary>

- Merge pull request #121 from TimelordUK/docs/changelog-and-handover (TimelordUK)
- docs: changelog for the parity and formatter fixes since v1.87.0 (TimelordUK)
- Merge pull request #120 from TimelordUK/fix/p78-union-tail (TimelordUK)
- fix(parity): ORDER BY and LIMIT after a UNION apply to the whole result (P78) (TimelordUK)
- Merge pull request #119 from TimelordUK/fix/p70-unknown-table (TimelordUK)
- fix(parity): an unknown table name is an error; UNION arms read their own FROM (P70, P76, P77) (TimelordUK)
- Merge pull request #118 from TimelordUK/feat/p3-correlated-errors (TimelordUK)
- test(parity): add worked correlated-subquery examples, checked against DuckDB (TimelordUK)
- feat(parity): refuse every correlated subquery instead of answering wrongly (P3 step 3) (TimelordUK)
- Merge pull request #116 from TimelordUK/fix/p72-alias-vs-column (TimelordUK)
- Merge pull request #117 from TimelordUK/ci/drop-macos-tests (TimelordUK)
- ci: stop testing on macOS, and add Mac binaries after the release (TimelordUK)
- fix(parity): a real column wins over a SELECT alias (P72) (TimelordUK)
- Merge pull request #115 from TimelordUK/fix/p71-method-call-prefix (TimelordUK)
- fix(parity): a method call keeps its table prefix (P71) (TimelordUK)
- Merge pull request #114 from TimelordUK/fix/formatter-dropped-clauses (TimelordUK)
- Merge pull request #113 from TimelordUK/fix/nvim-formatter-no-fallback (TimelordUK)
- fix(formatter): keep every clause and bracket, and refuse to change a query (TimelordUK)
- fix(nvim): leave the buffer alone when formatting fails (F1) (TimelordUK)
- Merge pull request #112 from TimelordUK/test/formatter-roundtrip (TimelordUK)
- test(formatter): pin what formatting a query keeps and loses (TimelordUK)

</details>

## 🎯 Key Features

- **Instant Data Preview**: CSV/JSON files load immediately
- **Visual Feedback**: Key press indicator, cell highlighting
- **Advanced Navigation**: Vim-style keys, viewport/cursor lock
- **Powerful Search**: Regular search (Ctrl+F), fuzzy filter (Ctrl+/)
- **Data Export**: Save as CSV or JSON
- **Debug Mode**: Press F5 for comprehensive state information

## 📦 Installation

Download the binary for your platform from the assets below.

---
**Thank you for using SQL CLI!** 🎉

Report issues: [GitHub Issues](https://github.com/TimelordUK/sql-cli/issues)
