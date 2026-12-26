# SQL CLI v1.87.0

**Release Date:** December 26, 2026

## 📊 Release Overview
- **Commits in this release:** 7
- **Files updated:** 38

## ✨ Highlights

## 📝 Changes by Category

### 🚀 New Features
- [NOT] EXISTS for uncorrelated subqueries (P3 step 2)

### 🐛 Bug Fixes
- a scalar subquery with no rows is NULL (P69)

### 🔧 Refactoring
- retire RecursiveWhereEvaluator (R13 slice 6d)
- WhereClause is one expression tree (R13 slice 6d)

<details>
<summary>📋 View all commits</summary>

- Merge pull request #110 from TimelordUK/feat/p3-exists (TimelordUK)
- feat(sql): [NOT] EXISTS for uncorrelated subqueries (P3 step 2) (TimelordUK)
- Merge pull request #109 from TimelordUK/fix/p3-scalar-subquery-no-rows (TimelordUK)
- fix(parity): a scalar subquery with no rows is NULL (P69) (TimelordUK)
- Merge pull request #108 from TimelordUK/refactor/r13-slice6d-retire-where-evaluator (TimelordUK)
- refactor(evaluator): retire RecursiveWhereEvaluator (R13 slice 6d) (TimelordUK)
- refactor(ast): WhereClause is one expression tree (R13 slice 6d) (TimelordUK)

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
