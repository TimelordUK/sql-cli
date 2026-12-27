"""A method call's receiver resolves like any other column (P71)."""

import subprocess
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
BINARY = next(
    (p for p in (ROOT / "target/release/sql-cli", ROOT / "target/release/sql-cli.exe") if p.exists()),
    ROOT / "target/release/sql-cli",
)

JOIN = (
    "WITH WEB l AS (URL 'file://l.csv' FORMAT CSV), WEB r AS (URL 'file://r.csv' FORMAT CSV) "
    "SELECT l.id FROM l JOIN r ON l.id = r.id WHERE "
)


@pytest.fixture
def data(tmp_path):
    (tmp_path / "l.csv").write_text("id,name\n1,aa\n2,bb\n", encoding="utf-8")
    (tmp_path / "r.csv").write_text("id,name\n1,zz\n2,aa\n", encoding="utf-8")
    return tmp_path


def run(cwd, *args):
    return subprocess.run(
        [str(BINARY), *args, "-o", "csv"], cwd=cwd, capture_output=True, text=True, timeout=60
    )


def ids(done):
    assert done.returncode == 0, done.stderr
    lines = [line for line in done.stdout.splitlines() if line and not line.startswith("#")]
    return lines[1:]


@pytest.mark.parametrize(
    "condition, expected",
    [
        ("l.name.Contains('aa')", ["1"]),
        ("r.name.Contains('aa')", ["2"]),
        ("r.name.Trim().StartsWith('zz')", ["1"]),
        ("r.name.IndexOf('a') = 0", ["2"]),
    ],
)
def test_the_prefix_picks_the_table(data, condition, expected):
    assert ids(run(data, "-q", JOIN + condition)) == expected


def test_an_outer_column_as_receiver_is_seen_as_correlated(data):
    # This ran as if uncorrelated and returned every row.
    query = "SELECT id FROM l x WHERE EXISTS (SELECT 1 FROM l y WHERE x.name.Contains('a'))"
    done = run(data, "l.csv", "-q", query)
    assert done.returncode != 0
    assert "Correlated subqueries are not supported yet" in done.stdout + done.stderr
