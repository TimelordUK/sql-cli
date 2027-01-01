# SQL CLI v1.89.0

**Release Date:** January 01, 2027

## 📊 Release Overview
- **Commits in this release:** 12
- **Files updated:** 49

## ✨ Highlights

## 📝 Changes by Category

### 🚀 New Features
- window functions over grouped rows (P26, P87, P88)
- evaluate QUALIFY in the engine (P83, P15, R15)
- compute HAVING's aggregates in the engine (P74, P82, R15)

### 🐛 Bug Fixes
- run queries the way the command line does (P80, P79)

### 🔧 Refactoring
- review the query rewriters, and delete the IN lifter (R15, P68, P81)

<details>
<summary>📋 View all commits</summary>

- Merge pull request #127 from TimelordUK/fix/p26-windows-over-groups (TimelordUK)
- feat(engine): window functions over grouped rows (P26, P87, P88) (TimelordUK)
- Merge pull request #126 from TimelordUK/fix/r15-native-qualify (TimelordUK)
- feat(engine): evaluate QUALIFY in the engine (P83, P15, R15) (TimelordUK)
- Merge pull request #125 from TimelordUK/fix/r16-many-groups (TimelordUK)
- perf(group-by): keep row numbers per group, not a view (R16) (TimelordUK)
- Merge pull request #124 from TimelordUK/fix/r15-native-having (TimelordUK)
- feat(engine): compute HAVING's aggregates in the engine (P74, P82, R15) (TimelordUK)
- Merge pull request #123 from TimelordUK/fix/p80-one-query-path (TimelordUK)
- fix(tui): run queries the way the command line does (P80, P79) (TimelordUK)
- Merge pull request #122 from TimelordUK/docs/r15-rewriter-review (TimelordUK)
- refactor(query-plan): review the query rewriters, and delete the IN lifter (R15, P68, P81) (TimelordUK)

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
