"""What a FROM name may be: a CTE, a #temp table, the loaded file, or DUAL (P70).

Any other name used to read the loaded file without a word.
"""

import subprocess
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
BINARY = next(
    (p for p in (ROOT / "target/release/sql-cli", ROOT / "target/release/sql-cli.exe") if p.exists()),
    ROOT / "target/release/sql-cli",
)


@pytest.fixture
def folder(tmp_path):
    (tmp_path / "trades.csv").write_text("id\n1\n2\n3\n", encoding="utf-8")
    (tmp_path / "my-file.csv").write_text("id\n7\n", encoding="utf-8")
    return tmp_path


def run(cwd, *args):
    return subprocess.run(
        [str(BINARY), *args, "-o", "csv"], cwd=cwd, capture_output=True, text=True, timeout=60
    )


def rows(done):
    assert done.returncode == 0, done.stdout + done.stderr
    return [line for line in done.stdout.splitlines() if line and not line.startswith("#")][1:]


@pytest.mark.parametrize("name", ["trades", "Trades", "data", "DATA"])
def test_the_file_answers_to_its_name_and_to_data(folder, name):
    assert rows(run(folder, "trades.csv", "-q", f"SELECT id FROM {name}")) == ["1", "2", "3"]


def test_a_file_name_that_is_not_an_identifier(folder):
    assert rows(run(folder, "my-file.csv", "-q", "SELECT id FROM my_file")) == ["7"]


def test_a_cte_wins_over_the_file(folder):
    query = "WITH data AS (SELECT 9 AS id) SELECT id FROM data"
    assert rows(run(folder, "trades.csv", "-q", query)) == ["9"]


def test_dual_is_one_row_even_with_a_file_loaded(folder):
    query = "SELECT id FROM trades WHERE id = (SELECT COUNT(*) FROM dual)"
    assert rows(run(folder, "trades.csv", "-q", query)) == ["1"]


def test_the_error_lists_the_names_there_are(folder):
    done = run(folder, "trades.csv", "-q", "WITH good AS (SELECT id FROM trades) SELECT * FROM bad")
    assert done.returncode != 0
    assert "Unknown table 'bad'. Available: good, trades" in done.stdout + done.stderr


def test_no_file_loaded(folder):
    done = run(folder, "-q", "SELECT * FROM bad")
    assert done.returncode != 0
    assert "Unknown table 'bad': no file is loaded" in done.stdout + done.stderr


def test_a_script_can_use_a_temp_table_and_the_file_together(folder):
    # The subquery used to read #small, the table of the outer FROM.
    script = folder / "s.sql"
    script.write_text(
        "SELECT id INTO #small FROM trades WHERE id = 1;\nGO\n"
        "SELECT id FROM #small WHERE 3 IN (SELECT id FROM trades);\nGO\n",
        encoding="utf-8",
    )
    assert rows(run(folder, "trades.csv", "-f", str(script))) == ["1"]


def test_a_file_cte_works_in_an_inner_query(folder):
    # The engine reads FILE and WEB CTEs only at the top level, so this depends on
    # CTEHoister. Keep it passing when the hoister goes (R15).
    query = "SELECT COUNT(*) AS n FROM (WITH f AS (FILE PATH '.' GLOB '*.csv') SELECT name FROM f WHERE is_dir = false) t"
    result = run(folder, "-q", query)
    assert result.returncode == 0, result.stderr
    assert result.stdout.split()[1] == "2"
