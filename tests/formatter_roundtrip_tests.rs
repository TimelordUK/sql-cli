//! What the SQL formatter (`-F`, the nvim plugin) keeps and what it loses.
//!
//! The check needs no hand-written output: formatting must not change the
//! query. So parsing the formatted text must give the AST the original gave,
//! and formatting the result again must change nothing.
//!
//! Known failures are pinned with their finding number in
//! `docs/FORMATTER_FIDELITY.md`. A fix makes a pin fail; change the pin then.
//!
//! Not visible here: anything the parser discards before the AST exists, and
//! noise that parses back to the same AST, such as `COUNT('*')`.

use sql_cli::analysis::extract_cte;
use sql_cli::sql::parser::ast::SelectStatement;
use sql_cli::sql::parser::ast_formatter::{
    comment_texts, format_checked, format_select_with_config, same_query,
};
use sql_cli::sql::recursive_parser::{FormatConfig, Parser, ParserMode};
use sql_cli::sql::script_parser::ScriptParser;
use std::collections::BTreeMap;
use std::path::PathBuf;

use Expect::{Broken, Changed, Keeps};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Expect {
    /// Same AST, and formatting again is a no-op.
    Keeps,
    /// The output does not parse: the user is left with a broken query.
    Broken(&'static str),
    /// The output parses, as a different query. The dangerous one.
    Changed(&'static str),
}

impl Expect {
    fn outcome(self) -> &'static str {
        match self {
            Keeps => "keeps",
            Broken(_) => "broken",
            Changed(_) => "changed",
        }
    }
}

fn parse(sql: &str) -> Result<SelectStatement, String> {
    Parser::with_mode(sql, ParserMode::Standard).parse()
}

fn format(stmt: &SelectStatement, config: &FormatConfig) -> String {
    format_select_with_config(stmt, config)
}

fn check(sql: &str, config: &FormatConfig) -> Result<(&'static str, String), String> {
    let before = parse(sql)?;
    let text = format(&before, config);
    let outcome = match parse(&text) {
        Err(_) => "broken",
        Ok(after) if !same_query(&before, &after) => "changed",
        Ok(after) if format(&after, config) != text => "unstable",
        Ok(_) => "keeps",
    };
    Ok((outcome, text))
}

/// One construct per query, so that a failure names its cause.
#[rustfmt::skip]
const CONSTRUCTS: &[(Expect, &str)] = &[
    (Keeps, "SELECT * FROM t"),
    (Keeps, "SELECT a, b FROM t"),
    (Keeps, "SELECT DISTINCT a FROM t"),
    (Keeps, "SELECT a AS x, b AS y FROM t"),
    (Keeps, "SELECT a + 1 AS n FROM t"),
    (Broken("F10"), "SELECT a AS \"Total Sales\" FROM t"),
    (Broken("F10"), "SELECT a + 1 AS \"Total Sales\" FROM t"),
    (Keeps, "SELECT x.* FROM t x"),
    (Keeps, "SELECT x.*, y.b FROM t x JOIN u y ON x.id = y.id"),
    (Keeps, "SELECT * EXCLUDE (a, b) FROM t"),
    (Broken("F10"), "SELECT * EXCLUDE (\"Customer Id\") FROM t"),
    (Keeps, "SELECT COUNT(*) FROM t"),
    (Keeps, "SELECT COUNT(DISTINCT a) FROM t"),
    (Keeps, "SELECT 1 + 2"),
    (Keeps, "SELECT a, b, c, d, e, f, g FROM t"),
    (Broken("F11"), "SELECT UNNEST(a, '|') AS x FROM t"),
    (Keeps, "SELECT \"Customer Id\" FROM t"),
    (Keeps, "SELECT x.\"Customer Id\" FROM t x"),
    (Keeps, "SELECT x.a FROM t x"),
    (Keeps, "SELECT * FROM t WHERE s = 'plain'"),
    (Broken("F10"), "SELECT * FROM t WHERE s = 'it''s'"),
    (Keeps, "SELECT * FROM t WHERE s = 'say \"hi\"'"),
    (Keeps, "SELECT * FROM t WHERE s = 'a\\b'"),
    (Keeps, "SELECT * FROM t WHERE s = ''"),
    (Keeps, "SELECT * FROM t WHERE n = -5"),
    (Keeps, "SELECT * FROM t WHERE n = 1.5e3"),
    (Keeps, "SELECT * FROM t WHERE b = true AND c = NULL"),
    (Keeps, "SELECT * FROM t x"),
    (Keeps, "SELECT * FROM t AS x"),
    (Changed("F10"), "SELECT * FROM \"my table\""),
    (Keeps, "SELECT * FROM #tmp"),
    (Keeps, "SELECT * FROM (SELECT a FROM t) d"),
    (Keeps, "SELECT * FROM (SELECT a FROM (SELECT a FROM t) i) d"),
    (Keeps, "SELECT * FROM RANGE(1, 10)"),
    (Keeps, "SELECT * FROM RANGE(1, 10) AS r"),
    (Keeps, "SELECT value FROM SPLIT('a,b', ',')"),
    (Keeps, "SELECT * FROM READ_CSV('a.csv', ';')"),
    (Keeps, "SELECT a INTO #tmp FROM t"),
    (Keeps, "SELECT a FROM t WHERE a > 1 INTO #tmp"),
    (Keeps, "SELECT * FROM t JOIN u ON t.id = u.id"),
    (Keeps, "SELECT * FROM t INNER JOIN u ON t.id = u.id"),
    (Keeps, "SELECT * FROM t LEFT JOIN u ON t.id = u.id"),
    (Keeps, "SELECT * FROM t RIGHT JOIN u ON t.id = u.id"),
    (Keeps, "SELECT * FROM t FULL OUTER JOIN u ON t.id = u.id"),
    (Keeps, "SELECT * FROM t CROSS JOIN u"),
    (Keeps, "SELECT * FROM t x JOIN u y ON x.id = y.id"),
    (Keeps, "SELECT * FROM t x JOIN u y ON x.id = y.id AND x.n >= y.n"),
    (Keeps, "SELECT * FROM t x JOIN u y ON x.id = y.id JOIN v z ON z.id = y.id"),
    (Broken("F11"), "SELECT * FROM t x JOIN (SELECT id FROM u) y ON x.id = y.id"),
    (Keeps, "SELECT * FROM t x JOIN u y ON LOWER(x.a) = TRIM(y.a)"),
    (Keeps, "SELECT * FROM t x JOIN u y ON x.\"my id\" = y.\"my id\""),
    (Keeps, "SELECT * FROM t WHERE (a = 1 OR b = 2) AND c = 3"),
    (Keeps, "SELECT * FROM t WHERE a = 1 AND (b = 2 OR c = 3)"),
    (Keeps, "SELECT * FROM t WHERE a = 1 OR b = 2 AND c = 3"),
    (Keeps, "SELECT * FROM t WHERE NOT (a = 1 OR b = 2)"),
    (Keeps, "SELECT * FROM t WHERE NOT (a = 1 AND b = 2)"),
    (Keeps, "SELECT * FROM t WHERE NOT a = 1"),
    (Keeps, "SELECT (a + b) * c AS n FROM t"),
    (Keeps, "SELECT a + b * c AS n FROM t"),
    (Keeps, "SELECT a - (b - c) AS n FROM t"),
    (Keeps, "SELECT a - b - c AS n FROM t"),
    (Keeps, "SELECT a / (b * c) AS n FROM t"),
    (Keeps, "SELECT -(a + b) AS n FROM t"),
    (Keeps, "SELECT (a > b) = c AS n FROM t"),
    (Keeps, "SELECT * FROM t WHERE (a + b) BETWEEN 1 AND 2"),
    (Keeps, "SELECT * FROM t WHERE (a + b) IN (1, 2)"),
    (Keeps, "SELECT * FROM t WHERE (a OR b) IS NULL"),
    (Keeps, "SELECT (a + b).ToString() AS s FROM t"),
    (Keeps, "SELECT (a > 1 AND b > 1) AS f FROM t"),
    (Keeps, "SELECT * FROM t WHERE a = (b = c)"),
    (Keeps, "SELECT * FROM t WHERE (NOT a) = b"),
    (Keeps, "SELECT * FROM t WHERE NOT (NOT a = 1)"),
    (Keeps, "SELECT * FROM t WHERE a = 1 AND (b = 2 AND c = 3)"),
    (Keeps, "SELECT * FROM t WHERE a.Trim() = 'x' AND (a = 'y' OR b IN (1, 2))"),
    (Keeps, "SELECT (a - b) % (c + 1) AS n FROM t"),
    (Keeps, "SELECT * FROM t x JOIN u y ON x.id * (x.n + 1) = y.id"),
    (Keeps, "SELECT * FROM t x PIVOT (MAX(a) FOR b IN ('x', 'y')) AS p WHERE x > 1"),
    (Keeps, "SELECT a FROM t WHERE a > 1 UNION SELECT a FROM u EXCEPT SELECT a FROM v ORDER BY a LIMIT 1"),
    (Keeps, "WITH WEB w AS (URL 'http://h/a' FORMAT CSV DELIMITER '''') SELECT * FROM w"),
    (Keeps, "SELECT * FROM t WHERE a <> 1"),
    (Keeps, "SELECT * FROM t WHERE a != 1"),
    (Keeps, "SELECT a % 2 AS n FROM t"),
    (Keeps, "SELECT a || '-' || b AS s FROM t"),
    (Keeps, "SELECT * FROM t WHERE a IS NULL"),
    (Keeps, "SELECT * FROM t WHERE a IS NOT NULL"),
    (Keeps, "SELECT * FROM t WHERE a LIKE 'x%'"),
    (Keeps, "SELECT * FROM t WHERE a NOT LIKE 'x%'"),
    (Keeps, "SELECT * FROM t WHERE a ILIKE 'x%'"),
    (Keeps, "SELECT * FROM t WHERE a BETWEEN 1 AND 2"),
    (Keeps, "SELECT * FROM t WHERE a NOT BETWEEN 1 AND 2"),
    (Keeps, "SELECT * FROM t WHERE a BETWEEN 1 AND 2 AND b = 3"),
    (Keeps, "SELECT * FROM t WHERE a IN (1, 2)"),
    (Keeps, "SELECT * FROM t WHERE a NOT IN (1, 2)"),
    (Keeps, "SELECT ROUND(a, 2) AS n FROM t"),
    (Keeps, "SELECT LEFT(a, 2) AS n FROM t"),
    (Broken("F11"), "SELECT CAST(a AS INTEGER) AS n FROM t"),
    (Broken("F11"), "SELECT TRY_CAST(a AS DOUBLE) AS n FROM t"),
    (Keeps, "SELECT CONVERT(100, 'km', 'miles') AS n"),
    (Keeps, "SELECT STRING_AGG(a, ', ') AS s FROM t"),
    (Keeps, "SELECT * FROM t WHERE d > DateTime(2025, 10, 20)"),
    (Changed("F11"), "SELECT * FROM t WHERE d > DateTime()"),
    (Keeps, "SELECT * FROM t WHERE a.Contains('x')"),
    (Keeps, "SELECT * FROM t WHERE a.Trim().StartsWith('x')"),
    (Keeps, "SELECT * FROM t x WHERE x.a.Contains('b')"),
    (Keeps, "SELECT * FROM t WHERE \"my col\".Contains('x')"),
    (Keeps, "SELECT a.Length() AS n FROM t"),
    (Keeps, "SELECT CASE WHEN a > 1 THEN 'x' ELSE 'y' END AS c FROM t"),
    (Keeps, "SELECT CASE WHEN a > 1 THEN 'x' END AS c FROM t"),
    (Keeps, "SELECT CASE a WHEN 1 THEN 'x' WHEN 2 THEN 'y' ELSE 'z' END AS c FROM t"),
    (Keeps, "SELECT CASE WHEN a > 1 THEN CASE WHEN b > 1 THEN 1 ELSE 2 END ELSE 3 END AS c FROM t"),
    (Keeps, "SELECT SUM(CASE WHEN a > 1 THEN 1 ELSE 0 END) AS c FROM t"),
    (Keeps, "SELECT * FROM t WHERE CASE WHEN a > 1 THEN true ELSE false END"),
    (Keeps, "SELECT ROW_NUMBER() OVER (ORDER BY a) AS n FROM t"),
    (Keeps, "SELECT ROW_NUMBER() OVER (PARTITION BY a, b ORDER BY c DESC) AS n FROM t"),
    (Broken("F10"), "SELECT ROW_NUMBER() OVER (PARTITION BY \"my col\" ORDER BY c) AS n FROM t"),
    (Keeps, "SELECT ROW_NUMBER() OVER (PARTITION BY x.a ORDER BY c) AS n FROM t x"),
    (Keeps, "SELECT SUM(a) OVER (ORDER BY b ROWS BETWEEN 2 PRECEDING AND CURRENT ROW) AS n FROM t"),
    (Keeps, "SELECT SUM(a) OVER (ORDER BY b ROWS UNBOUNDED PRECEDING) AS n FROM t"),
    (Keeps, "SELECT SUM(a) OVER (ORDER BY b RANGE BETWEEN UNBOUNDED PRECEDING AND 1 FOLLOWING) AS n FROM t"),
    (Keeps, "SELECT SUM(a) OVER () AS n FROM t"),
    (Keeps, "SELECT LAG(a, 1, 0) OVER (ORDER BY b NULLS LAST) AS n FROM t"),
    (Keeps, "SELECT a, COUNT(*) AS n FROM t GROUP BY a"),
    (Keeps, "SELECT a FROM t GROUP BY a, LOWER(b)"),
    (Keeps, "SELECT a, COUNT(*) AS n FROM t GROUP BY a HAVING COUNT(*) > 1"),
    (Keeps, "SELECT a, COUNT(*) AS n FROM t GROUP BY a HAVING (COUNT(*) > 1 OR a = 2) AND a < 9"),
    (Keeps, "SELECT a, ROW_NUMBER() OVER (ORDER BY a) AS n FROM t QUALIFY n = 1"),
    (Keeps, "SELECT * FROM t ORDER BY a"),
    (Keeps, "SELECT * FROM t ORDER BY a DESC, b ASC"),
    (Keeps, "SELECT * FROM t ORDER BY a NULLS FIRST"),
    (Keeps, "SELECT * FROM t ORDER BY a DESC NULLS LAST"),
    (Keeps, "SELECT * FROM t ORDER BY 1"),
    (Keeps, "SELECT * FROM t ORDER BY (a + b) * 2"),
    (Keeps, "SELECT * FROM t LIMIT 10 OFFSET 5"),
    (Keeps, "SELECT a FROM t UNION SELECT a FROM u"),
    (Keeps, "SELECT a FROM t UNION ALL SELECT a FROM u"),
    (Keeps, "SELECT a FROM t INTERSECT SELECT a FROM u"),
    (Keeps, "SELECT a FROM t EXCEPT SELECT a FROM u"),
    (Keeps, "SELECT a FROM t UNION SELECT a FROM u UNION ALL SELECT a FROM v"),
    (Keeps, "SELECT a FROM t UNION ALL SELECT a FROM u ORDER BY a DESC LIMIT 3 OFFSET 1"),
    (Keeps, "SELECT a FROM t UNION SELECT a FROM u INTERSECT SELECT a FROM v ORDER BY a"),
    (Keeps, "SELECT a FROM (SELECT a FROM t UNION ALL SELECT a FROM u) d"),
    (Keeps, "SELECT * FROM t WHERE a = (SELECT MAX(a) FROM t)"),
    (Keeps, "SELECT * FROM t WHERE a IN (SELECT a FROM u WHERE b = 1)"),
    (Keeps, "SELECT * FROM t WHERE a NOT IN (SELECT a FROM u)"),
    (Broken("F11"), "SELECT * FROM t WHERE (a, b) IN (SELECT a, b FROM u)"),
    (Broken("F11"), "SELECT * FROM t WHERE (a, b) NOT IN (SELECT a, b FROM u)"),
    (Keeps, "SELECT * FROM t WHERE EXISTS (SELECT 1 FROM u)"),
    (Keeps, "SELECT * FROM t WHERE NOT EXISTS (SELECT 1 FROM u)"),
    (Keeps, "SELECT * FROM t WHERE a IN (WITH c AS (SELECT a FROM u) SELECT a FROM c)"),
    (Keeps, "SELECT (SELECT MAX(a) FROM t) AS m FROM t"),
    (Keeps, "WITH c AS (SELECT a FROM t) SELECT * FROM c"),
    (Keeps, "WITH c AS (SELECT a FROM t), d AS (SELECT a FROM c) SELECT * FROM d"),
    (Keeps, "WITH c(x, y) AS (SELECT a, b FROM t) SELECT * FROM c"),
    (Keeps, "WITH c AS (SELECT a FROM t) SELECT * FROM c x JOIN c y ON x.a = y.a"),
    (Keeps, "WITH c AS (SELECT a FROM t UNION ALL SELECT a FROM u) SELECT * FROM c"),
    (Keeps, "WITH c AS (SELECT a FROM t UNION SELECT a FROM u ORDER BY a LIMIT 2) SELECT * FROM c"),
    (Keeps, "WITH c AS (SELECT a FROM t) SELECT a INTO #tmp FROM c"),
    (Keeps, "WITH WEB w AS (URL 'http://h/a.csv') SELECT * FROM w"),
    (Keeps, "WITH WEB w AS (URL 'http://h/a' FORMAT JSON) SELECT * FROM w"),
    (Keeps, "WITH WEB w AS (URL 'http://h/a' METHOD POST BODY 'x=1') SELECT * FROM w"),
    (Keeps, "WITH WEB w AS (URL 'http://h/a' METHOD POST BODY '{\"a\": 1}') SELECT * FROM w"),
    (Keeps, "WITH WEB w AS (URL 'http://h/a' METHOD POST BODY $JSON${\"a\": [1, 2]}$JSON$) SELECT * FROM w"),
    (Keeps, "WITH WEB w AS (URL 'http://h/a' METHOD POST BODY $JSON${\"b\": 1, \"a\": 2}$JSON$) SELECT * FROM w"),
    (Keeps, "WITH WEB w AS (URL 'http://h/a' METHOD POST BODY $JSON${\"n\": ${COUNT}}$JSON$) SELECT * FROM w"),
    (Broken("F10"), "WITH WEB w AS (URL 'http://h/a' METHOD POST BODY 'it''s') SELECT * FROM w"),
    (Keeps, "WITH WEB w AS (URL 'http://h/a' FORMAT JSON JSON_PATH 'Result') SELECT * FROM w"),
    (Keeps, "WITH WEB w AS (URL 'http://h/a' CACHE 300) SELECT * FROM w"),
    (Keeps, "WITH WEB w AS (URL 'http://h/a' FORMAT CSV DELIMITER ';') SELECT * FROM w"),
    (Keeps, "WITH WEB w AS (URL 'http://h/a' FORMAT CSV DELIMITER '\\t') SELECT * FROM w"),
    (Keeps, "WITH WEB w AS (URL 'http://h/a' HEADERS ('Accept': 'x', 'Auth': 'Bearer y')) SELECT * FROM w"),
    (Keeps, "WITH WEB w AS (URL 'http://h/a' HEADERS (Authorization: 'x')) SELECT * FROM w"),
    (Keeps, "WITH WEB w AS (URL 'http://h/a' FORM_FILE 'f' 'a.csv' FORM_FIELD 'k' 'v') SELECT * FROM w"),
    (Keeps, "WITH WEB w AS (URL 'http://h/a' FORM_FIELD 'k' $JSON${\"a\": 1}$JSON$) SELECT * FROM w"),
    (Keeps, "WITH WEB w AS (URL 'http://h/a'), c AS (SELECT a FROM w) SELECT * FROM c"),
    (Keeps, "WITH c AS (SELECT a FROM t), WEB w AS (URL 'http://h/a') SELECT * FROM w"),
    (Keeps, "WITH WEB w AS (URL 'http://h/a'), WEB v AS (URL 'http://h/b') SELECT * FROM w"),
    (Keeps, "WITH f AS (FILE PATH './d') SELECT * FROM f"),
    (Keeps, "WITH f AS (FILE PATH './d' RECURSIVE GLOB '*.csv' MAX_DEPTH 2 MAX_FILES 10) SELECT * FROM f"),
    (Keeps, "WITH f AS (FILE PATH './d' FOLLOW_LINKS INCLUDE_HIDDEN) SELECT * FROM f"),
    (Keeps, "SELECT * FROM t PIVOT (MAX(a) FOR b IN ('x', 'y'))"),
    (Keeps, "SELECT * FROM t PIVOT (MAX(a) FOR b IN ('x', 'y')) AS p"),
    (Keeps, "SELECT * FROM (SELECT a, b FROM t) AS s PIVOT (MAX(a) FOR b IN ('x', 'y')) AS p"),
];

#[test]
fn constructs_match_their_pins() {
    let compact = FormatConfig {
        indent: "  ".to_string(),
        items_per_line: 10,
        uppercase_keywords: false,
        compact: true,
    };
    let mut wrong = Vec::new();
    for (style, config) in [
        ("default", FormatConfig::default()),
        ("compact lowercase", compact),
    ] {
        for (expect, sql) in CONSTRUCTS {
            let (outcome, text) = check(sql, &config).unwrap_or_else(|e| panic!("{sql}\n{e}"));
            if outcome != expect.outcome() {
                wrong.push(format!(
                    "[{style}] expected {expect:?}, got {outcome}: {sql}\n{text}\n"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// `-F` checks its own output. Every failure pinned above must be refused, and
/// nothing else. With `--preserve-comments` only the second half holds: that
/// lexer reads some words differently (`DateTime()` becomes a plain function
/// call), so a pinned failure may format correctly there.
#[test]
fn a_query_the_formatter_would_change_is_refused() {
    for mode in [ParserMode::Standard, ParserMode::PreserveComments] {
        for (expect, sql) in CONSTRUCTS {
            let result = format_checked(sql, mode, &FormatConfig::default());
            if mode == ParserMode::Standard || *expect == Keeps {
                assert_eq!(result.is_ok(), *expect == Keeps, "{sql}\n{result:?}");
            }
        }
    }
    let two = "SELECT a FROM t -- one\n-- two";
    let result = format_checked(two, ParserMode::PreserveComments, &FormatConfig::default());
    assert!(result.unwrap_err().contains("loses a comment"));
}

/// `--extract-cte` has its own writer, separate from the formatter. The CTE it
/// writes must be the CTE that was asked for.
#[rustfmt::skip]
const EXTRACTED: &[(Expect, &str)] = &[
    (Keeps, "SELECT a, b FROM t WHERE a > 1 LIMIT 3"),
    (Changed("F2"), "SELECT DISTINCT a FROM t"),
    (Changed("F2"), "SELECT x.a FROM t x"),
    (Changed("F2"), "SELECT t.a FROM t"),
    (Changed("F2"), "SELECT a FROM t JOIN u ON t.id = u.id"),
    (Changed("F2"), "SELECT a, COUNT(*) AS n FROM t GROUP BY a"),
    (Changed("F2"), "SELECT a FROM t ORDER BY a LIMIT 3"),
    (Changed("F2"), "SELECT a FROM t LIMIT 3 OFFSET 2"),
    (Changed("F2"), "SELECT a FROM t UNION ALL SELECT a FROM u"),
    (Changed("F2"), "SELECT a FROM (SELECT a FROM t) d"),
    (Changed("F2"), "SELECT value FROM RANGE(1, 5)"),
];

#[rustfmt::skip]
const EXTRACTED_CUSTOM: &[(Expect, &str)] = &[
    (Keeps, "WITH WEB c AS (URL 'http://h/a' METHOD POST FORMAT JSON CACHE 5 HEADERS ('k': 'v') BODY 'x' JSON_PATH 'R') SELECT * FROM c"),
    (Keeps, "WITH WEB c AS (URL 'http://h/a' METHOD POST BODY $JSON${\"b\": 1, \"a\": [1, 2]}$JSON$) SELECT * FROM c"),
    (Keeps, "WITH WEB c AS (URL 'http://h/a' FORM_FILE 'f' 'a.csv' FORM_FIELD 'k' 'v') SELECT * FROM c"),
    (Changed("F2"), "WITH WEB c AS (URL 'http://h/a' FORMAT CSV DELIMITER ';') SELECT * FROM c"),
    (Changed("F2"), "WITH c(x) AS (SELECT a FROM t) SELECT * FROM c"),
    (Keeps, "WITH c AS (FILE PATH './d' RECURSIVE GLOB '*.csv' MAX_DEPTH 2 MAX_FILES 10 FOLLOW_LINKS INCLUDE_HIDDEN) SELECT * FROM c"),
];

#[test]
fn extracted_ctes_match_their_pins() {
    let standard = EXTRACTED
        .iter()
        .map(|(e, body)| (*e, format!("WITH c AS ({body}) SELECT * FROM c")));
    let custom = EXTRACTED_CUSTOM
        .iter()
        .map(|(e, sql)| (*e, sql.to_string()));
    let mut wrong = Vec::new();
    for (expect, sql) in standard.chain(custom) {
        let before = parse(&sql).unwrap_or_else(|e| panic!("{sql}\n{e}"));
        let text = extract_cte(&before, "c").expect("CTE c exists");
        let outcome = match parse(&text) {
            Err(_) => "broken",
            Ok(after) if format!("{:?}", after.ctes) == format!("{:?}", before.ctes) => "keeps",
            Ok(_) => "changed",
        };
        if outcome != expect.outcome() {
            wrong.push(format!(
                "expected {expect:?}, got {outcome}: {sql}\n{text}\n"
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Where a comment may sit with `--preserve-comments`, which the nvim plugin
/// always passes. `false` is F1: the query is refused.
#[rustfmt::skip]
const COMMENTS: &[(bool, &str)] = &[
    (true, "-- c\nSELECT a FROM t"),
    (true, "/* c */ SELECT a FROM t"),
    (true, "-- c\nWITH x AS (SELECT a FROM t) SELECT * FROM x"),
    (true, "WITH x AS (\n-- c\nSELECT a FROM t) SELECT * FROM x"),
    (true, "SELECT a FROM t -- c"),
    (true, "SELECT a FROM t\n-- c"),
    (true, "SELECT a FROM t UNION\n-- c\nSELECT a FROM u"),
    (true, "SELECT a FROM t UNION SELECT a FROM u ORDER BY a -- c"),
    (false, "SELECT a FROM t\n-- c\nUNION SELECT a FROM u"),
    (false, "WITH x AS (SELECT a FROM t),\n-- c\ny AS (SELECT a FROM x) SELECT * FROM y"),
    (false, "WITH x AS (SELECT a FROM t)\n-- c\nSELECT * FROM x"),
    (false, "SELECT a, -- c\n b FROM t"),
    (false, "SELECT a, b -- c\n FROM t"),
    (false, "SELECT a,\n-- c\n b FROM t"),
    (false, "SELECT a FROM t -- c\nWHERE a = 1"),
    (false, "SELECT a FROM t WHERE a = 1 -- c\n AND b = 2"),
    (false, "SELECT a FROM t WHERE a = 1\n-- c\nORDER BY a"),
    (false, "SELECT a FROM t\n-- c\nGROUP BY a"),
    (false, "SELECT x.a FROM t x\n-- c\nJOIN u y ON x.id = y.id"),
    (false, "SELECT CASE WHEN a = 1 THEN 'x' -- c\n ELSE 'y' END AS k FROM t"),
];

#[test]
fn comment_positions_match_their_pins() {
    let mut wrong = Vec::new();
    for (kept, sql) in COMMENTS {
        let text = Parser::with_mode(sql, ParserMode::PreserveComments)
            .parse()
            .map(|stmt| format(&stmt, &FormatConfig::default()));
        let survives = text
            .as_ref()
            .is_ok_and(|t| comment_texts(t) == comment_texts(sql));
        // Losing a comment silently is worse than refusing, so never pin it.
        if survives != *kept || (text.is_ok() && !survives) {
            wrong.push(format!("expected kept={kept}: {sql}\n{text:?}\n"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

fn files(dir: &str, extension: &str) -> Vec<PathBuf> {
    let mut paths: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|x| x == extension))
        .collect();
    paths.sort();
    paths
}

const BASELINE: &str = "tests/comparison/formatter_known_failures.txt";

/// Every parity-corpus query, against a list of the ones known to fail.
/// Run with `UPDATE_FORMATTER_BASELINE=1` to rewrite the list, and read the diff.
#[test]
fn parity_corpus_matches_its_baseline() {
    let mut actual = BTreeMap::new();
    for path in files("tests/comparison/corpus", "toml") {
        let doc: toml::Value = std::fs::read_to_string(&path).unwrap().parse().unwrap();
        for case in doc["case"].as_array().unwrap() {
            // Some cases exist because we cannot parse them.
            match check(case["sql"].as_str().unwrap(), &FormatConfig::default()) {
                Err(_) | Ok(("keeps", _)) => {}
                Ok((outcome, _)) => {
                    actual.insert(
                        case["id"].as_str().unwrap().to_string(),
                        outcome.to_string(),
                    );
                }
            }
        }
    }
    if std::env::var_os("UPDATE_FORMATTER_BASELINE").is_some() {
        let lines: Vec<_> = actual.iter().map(|(id, o)| format!("{id} {o}\n")).collect();
        std::fs::write(BASELINE, lines.concat()).unwrap();
        return;
    }
    let text = std::fs::read_to_string(BASELINE).unwrap();
    let expected: BTreeMap<_, _> = text
        .lines()
        .filter_map(|line| line.split_once(' '))
        .map(|(id, outcome)| (id.to_string(), outcome.to_string()))
        .collect();
    let new: Vec<_> = actual
        .iter()
        .filter(|(id, o)| expected.get(*id) != Some(*o))
        .collect();
    let fixed: Vec<_> = expected
        .keys()
        .filter(|id| !actual.contains_key(*id))
        .collect();
    assert!(
        new.is_empty() && fixed.is_empty(),
        "newly failing: {new:?}\nno longer failing: {fixed:?}\n\
         If expected, rerun with UPDATE_FORMATTER_BASELINE=1"
    );
}

/// Real queries, counted and not asserted, so that adding an example cannot
/// fail this. `cargo test --test integration examples_report -- --nocapture`
#[test]
fn examples_report() {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for path in files("examples", "sql") {
        let script = std::fs::read_to_string(&path).unwrap();
        for sql in ScriptParser::new(&script).parse_statements() {
            let plain = check(&sql, &FormatConfig::default());
            *counts
                .entry(plain.map_or("does not parse", |(o, _)| o))
                .or_default() += 1;
            let refused = Parser::with_mode(&sql, ParserMode::PreserveComments)
                .parse()
                .is_err();
            if refused && parse(&sql).is_ok() {
                *counts
                    .entry("refused only with --preserve-comments")
                    .or_default() += 1;
            }
        }
    }
    println!("examples: {counts:#?}");
}
