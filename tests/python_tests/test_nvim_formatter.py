"""The nvim plugin's format command must never damage the buffer (F1)."""

import shutil
import subprocess
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
BINARY = next(
    (p for p in (ROOT / "target/release/sql-cli", ROOT / "target/release/sql-cli.exe") if p.exists()),
    None,
)
NVIM = shutil.which("nvim")

pytestmark = pytest.mark.skipif(not NVIM or not BINARY, reason="needs nvim and a release build")

SCRIPT = """
vim.opt.runtimepath:append(arg[1])
local lines = vim.fn.readfile(arg[2])
vim.api.nvim_buf_set_lines(0, 0, -1, false, lines)
vim.api.nvim_win_set_cursor(0, { 1, 0 })
vim.notify = function(msg) io.stderr:write(msg .. "\\n") end
require("sql-cli.formatter").format_query_at_cursor({ command = arg[3] }, {})
vim.fn.writefile(vim.api.nvim_buf_get_lines(0, 0, -1, false), arg[2])
"""


def format_buffer(tmp_path, text, command=None):
    script = tmp_path / "run.lua"
    script.write_text(SCRIPT, encoding="utf-8")
    buffer = tmp_path / "buffer.sql"
    buffer.write_text(text + "\n", encoding="utf-8", newline="\n")
    args = [NVIM, "--headless", "--clean", "-l", script, ROOT / "nvim-plugin", buffer, command or BINARY]
    done = subprocess.run([str(a) for a in args], capture_output=True, text=True, timeout=60)
    assert done.returncode == 0, done.stderr
    return buffer.read_text(encoding="utf-8").rstrip("\n"), done.stderr


def test_formats_a_query(tmp_path):
    text, _ = format_buffer(tmp_path, "select a from t where a = 1;")
    assert text == "SELECT a\nFROM t\nWHERE a = 1;"


@pytest.mark.parametrize(
    "query",
    [
        "SELECT a FROM t WHERE;",
        "SELECT a FROM t WHERE s = 'x  and  y' AND;",
    ],
)
def test_a_query_that_does_not_parse_is_left_alone(tmp_path, query):
    text, messages = format_buffer(tmp_path, query)
    assert text == query
    assert "left unchanged" in messages


def test_a_comment_inside_a_query_never_swallows_sql(tmp_path):
    # Refused today. Once such comments are supported this may be formatted,
    # but `b` must stay outside the comment either way.
    text, _ = format_buffer(tmp_path, "SELECT a, -- first\n b\nFROM t;")
    code = " ".join(line.split("--")[0] for line in text.splitlines())
    assert code.split() == ["SELECT", "a,", "b", "FROM", "t;"]
    assert "-- first" in text


def test_the_terminator_stays_out_of_a_trailing_comment(tmp_path):
    text, _ = format_buffer(tmp_path, "SELECT a FROM t -- note\n;")
    assert text == "SELECT a\nFROM t  -- note\n;"


def test_a_missing_binary_leaves_the_buffer_alone(tmp_path):
    text, messages = format_buffer(tmp_path, "select a from t;", command="no-such-sql-cli")
    assert text == "select a from t;"
    assert "sql-cli not found" in messages
