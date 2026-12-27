"""ORDER BY, LIMIT and INTO after a UNION apply to all of it (P78).

The parity corpus covers the results; these cover what DuckDB can't be asked.
"""

import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BINARY = next(
    (p for p in (ROOT / "target/release/sql-cli", ROOT / "target/release/sql-cli.exe") if p.exists()),
    ROOT / "target/release/sql-cli",
)


def run(*args):
    return subprocess.run(
        [str(BINARY), *args, "-o", "csv"], capture_output=True, text=True, timeout=60
    )


def rows(result):
    assert result.returncode == 0, result.stderr
    return [line for line in result.stdout.splitlines() if line and not line.startswith("#")]


def test_into_takes_the_whole_union(tmp_path):
    script = tmp_path / "s.sql"
    script.write_text(
        "SELECT 1 AS x UNION ALL SELECT 5 UNION ALL SELECT 3 ORDER BY x DESC LIMIT 2 INTO #t;\nGO\n"
        "SELECT SUM(x) AS total FROM #t;\nGO\n",
        encoding="utf-8",
    )
    assert rows(run("-f", str(script)))[-1] == "8"


def test_limit_before_union_says_what_to_do():
    result = run("-q", "SELECT 1 AS x LIMIT 1 UNION ALL SELECT 2")
    assert result.returncode != 0
    assert "derived table" in result.stderr


def test_the_suggested_derived_table_works():
    query = "SELECT * FROM (SELECT 1 AS x LIMIT 1) t UNION ALL SELECT 2 ORDER BY x DESC"
    assert rows(run("-q", query)) == ["x", "2", "1"]


def test_order_by_expression_after_union_is_refused():
    result = run("-q", "SELECT 1 AS x UNION ALL SELECT 2 ORDER BY x * -1")
    assert result.returncode != 0
    assert "output column" in result.stderr
