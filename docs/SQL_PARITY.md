# SQL Parity — Book of Work

The durable decision log for SQL-engine parity. We differentially test sql-cli
against a reference engine (**DuckDB** today) and systematically find, document,
and either **fix** divergences or record **why we won't**.

- **Harness / raw output:** `tests/comparison/` — run
  `uv run python tests/comparison/runner.py`; it regenerates
  `tests/comparison/reports/compare_<ref>.md` (the machine's current GAP/DIFFER list).
- **This file:** the curated, human decisions behind those buckets. The report
  says *what* diverges right now; this file says *what we're doing about it and why*.
- **CI gate:** `runner.py --check` runs in `.github/workflows/test-complete.yml`
  (job *SQL Parity*) and fails the build on any drift from the contract below.
- **Companion log:** [`ENGINE_REFACTORING.md`](ENGINE_REFACTORING.md) (R-numbers)
  tracks *structural* debt rather than wrong answers. Where a parity gap turns
  out to have a shape problem underneath it, the P-entry links to the R-entry.

### Regression contract

Each corpus case carries an expectation; `--check` fails if reality disagrees:

- a case with `expect = "GAP" | "DIFFER" | ...` must still be in that bucket;
- a case with **no** `expect` must be `AGREE`.

This means: fixing a gap is a deliberate edit (drop the `expect`, flip the entry
below to 🟢), and any *regression* of a passing case is caught automatically. So
as we work through the backlog, the formal comparison — not just the older test
suites — is what locks the gains in.

Parity is **broad-brush**, not byte-for-byte. We follow SQL-standard / DuckDB
semantics where reasonable, and consciously diverge where our design
([heterogeneous one-shop querying, coercion-first](FEATURE_ROADMAP_2026_Q2.md))
makes a different choice better.

### Where the standard leaves a choice open, follow the reference engine

Established 2026-08-02 while deciding P17 and P20, both of which are cases the
SQL standard leaves implementation-defined and where the major engines genuinely
disagree. Rather than judge each one on its merits, the default answer is
**match DuckDB** — that is what having a reference engine is *for*, and it keeps
"broad-brush parity" a single rule instead of a growing pile of one-off
rationales. Diverging remains available, but it has to be argued for on design
grounds and recorded in *Deferred / won't fix* below.

**DuckDB is a reference point, not a specification.** The goal is to be brought
*in line* — to stop being accidentally different — not to reproduce DuckDB
exactly. Where a difference is a genuine DuckDB idiosyncrasy rather than
standard or widely-shared behaviour, we are under no obligation to follow it;
mark it ⚪ WON'T FIX with the reasoning and move on. The rule above is a default
that saves us re-litigating the ambiguous cases, not a commitment to chase
quirks.

One consequence worth naming: this makes the reference engine's *version* part
of our contract, not just its behaviour. Implementation-defined cases pin
whatever DuckDB currently chooses, so the DuckDB version is pinned in
`pyproject.toml` (`[dependency-groups].test`) and used by CI — bump it
deliberately and review the drift, rather than letting it float.

## Where this effort is up to

**Phase: fixing.** 2026-08-01/02 was a deliberate discovery push — the corpus
went from 83 to 150 cases and the open findings from one (P3) to fifteen. That
is enough surfaced work to be going on with, and several of these will take a
session apiece to fix properly, so **discovery is paused and the effort moves to
picking them off**. Widen the corpus again when the open list is short, or
opportunistically when a fix needs a case that doesn't exist yet.

Corpus coverage today: tiers 01–10 and 12, **418 cases** (362 AGREE / 4 DIFFER /
27 GAP / 1 OURS_ONLY / 24 BOTH_ERR as of 2027-01-01, after [P26](#p26), [P88](#p88), [P83](#p83), [P82](#p82), [P74](#p74), [P80](#p80), [P79](#p79), [P81](#p81) and the R15 cases, [P78](#p78), [P70](#p70), [P76](#p76), [P77](#p77), [P3](#p3) step 3, [P71](#p71) and [P72](#p72); before that `EXISTS` ([P3](#p3) step 2) and [P69](#p69); before that [P60](#p60),
[P66](#p66), [P14](#p14), [P22](#p22), [P23](#p23), [P32](#p32), [P47](#p47) and [P65](#p65); before that,
2026-10-10, [P63](#p63) and
[P64](#p64) fixed the single-equality hash join's RIGHT layout and its operand
routing; before that R13 slice 6 moved HAVING and `IIF` onto the one truth
rule, finishing [P62](#p62), and closed [P52](#p52) on every join path; [P51](#p51)
open, [P53](#p53) open at low priority). The largest single movement so far remains the 2026-09-05
NULL-ordering slice, which closed [P13](#p13) stage 2 and [P17](#p17) together —
eleven cases in one change. **Tier 10 (aggregate & NULL edges) is still
deliberately partial** — it holds the P14, P18–P20 and P41 cases and their
baselines, but was never built out the way tiers 08 and 09 were. Finish it during
a lull; the aggregate-function surface (`STDDEV`, `DISTINCT` aggregates,
`FILTER`, empty-vs-all-NULL distinctions) is largely unexamined, and P41 showed
that surface is thinner than it looks.

Suggested fix order, by silent blast radius:

| | Finding | Why first |
|---|---|---|
| ~~1~~ | ~~[P21](#p21) windows evaluated before `WHERE`~~ | ✅ **Fixed 2026-08-02** |
| ~~2~~ | ~~[P13](#p13) trailing tokens discarded~~ | ✅ **Stage 1 done 2026-08-02**; stage 2 (`NULLS FIRST`/`LAST`) is in row 9b below |
| ~~3~~ | ~~[P30](#p30) `cond AND col IN (list)` returns 0 rows~~ | ✅ **Fixed 2026-08-08** |
| ~~5~~ | ~~[P29](#p29) boolean operator after `IN (...)`~~ | ✅ **Fixed 2026-08-08** — same bug as P30, one change closed both |
| ~~4~~ | ~~[P28](#p28) `INTO #tmp` stages unfiltered rows~~ | ✅ **Fixed 2026-08-16** — turned out to stage the *whole source table*, and the sweep it prescribed found [P31](#p31) |
| ~~7~~ | ~~[P18](#p18)/[P19](#p19) three-valued logic~~ | ✅ **Fixed 2026-08-22** — 125 → 129 AGREE. Delivered as three slices ([R10](ENGINE_REFACTORING.md#r10)); the two no-op ones landed first, so the semantics change reviewed on its own |
| ~~8~~ | ~~[P24](#p24) `RANGE` treated as `ROWS`~~ | ✅ **Fixed 2026-08-30** — 129 → 133 AGREE (+2 fixed, +2 new coverage). One defect, not two: the parser already emitted the right default frame, so fixing peer groups closed both cases. Spun off [P33](#p33) |
| ~~9a~~ | ~~[P16](#p16) `ORDER BY <ordinal>` ignored~~ | ✅ **Fixed 2026-08-31** — 134 → 139 AGREE. The literal was being promoted into a hidden *constant* column, so the sort ran on a column where every row tied |
| ~~9c~~ | ~~[P17](#p17) + [P13](#p13) stage 2 — NULL ordering~~ | ✅ **Fixed 2026-09-05** — 141 → **152 AGREE**, eleven cases in one change. Both halves were the same comparator's NULL rule, so they were taken as one slice. The two sorts that disagreed with each other now *share* one function (`compare_for_order_by`), which is the part that stops the divergence recurring; the window site turned out to be sorting NULL as the **maximum** via a derived `PartialOrd`, not merely following a different rule |
| ~~9d~~ | ~~[P37](#p37) window in `WHERE` returns 0 rows~~ | ✅ **Fixed 2026-09-05** — corpus count unchanged, and that is the finding: the case is `OURS_ONLY` before *and* after, so the harness cannot see this fix or a future regression of it (first entry of that kind — the regression test is a Rust module). The filed root cause was wrong: `ExpressionLifter` *does* lift from `WHERE`. The real defect was one arm in the WHERE evaluator answering FALSE for any bare value used as a predicate — `WHERE true` returned zero rows too. It did **not** close [P15](#p15), which needs the opposite change |
| ~~9e~~ | ~~[P41](#p41) `MODE` tie-break is random per run~~ | ✅ **Fixed 2026-09-06** — 152 → **156 AGREE** (four new cases). Small, as predicted, but not where it was filed: the named `ModeState` was a *shadowed* implementation and fixing it moved nothing. Reference does specify a rule and it is **first-occurrence**, not the "smallest value wins" this row proposed. Unblocked both example files, now FORMAL. Spun off [P42](#p42), [P43](#p43), [R12](ENGINE_REFACTORING.md#r12) |
| ~~9g~~ | ~~[P46](#p46) column-vs-column `WHERE` returns 0 rows~~ | ✅ **Fixed 2026-09-13** — 157 → **168 AGREE**. Wider than filed: *every* non-literal right-hand operand read as NULL (comparisons, `IN` items, `BETWEEN` bounds), and a literal on the left errored (`WHERE 1=0`). One resolver for all operands closed it. Did **not** need [P48](#p48) alongside, as this row predicted — the fix kept the comparison in the WHERE evaluator. Spun off [P49](#p49) (correlated outer refs bind to the inner table), accepted knowingly |
| ~~done~~ | ~~[R13](ENGINE_REFACTORING.md#r13) one expression evaluator~~ | ✅ **Done 2026-12-26** — 168 → 197 AGREE across its slices, closing P48, P50, P52, P54–P57, P61 and P62; the last slice (6d) retired the WHERE evaluator with parity unmoved. An operator fix is now made once, in `ArithmeticEvaluator` |
| ~~beside R13~~ | ~~[P63](#p63) single-condition `RIGHT JOIN` swaps `a.*` and `b.*`~~ | ✅ **Fixed 2026-10-10** — 197 → **202 AGREE**. A `hash_join_right` sharing P8's column layout; the fix's own test found [P64](#p64) (the hash path routed operands by position, not alias — INNER and LEFT too), closed in the same PR |
| then | [P58](#p58) JOIN ON half | A resolver fix — take it as the first slice of [R14](ENGINE_REFACTORING.md#r14) rather than a patch. [P59](#p59) (quoted alias) rides along if convenient |
| ~~beside R13~~ | ~~[P47](#p47) `MIN`/`MAX` ranked by type~~, ~~[P14](#p14)~~, ~~[P23](#p23)~~, ~~[P22](#p22)~~, ~~[P32](#p32)~~ | ✅ **Fixed 2026-12-25** — 202 → **222 AGREE** (12 fixed, 8 new AGREE cases). None touches expression evaluation, so they went as one PR. Probing P22 found [P65](#p65), the wider defect behind it, fixed in the same change |
| ~~beside R13~~ | ~~[P66](#p66) grouped output is not the SELECT list~~, ~~[P60](#p60) unknown `GROUP BY` column~~ | ✅ **Fixed 2026-12-25** — 222 → **229 AGREE**. One cause: the grouped table was built as keys plus aggregates and never matched to the SELECT list. Spun off [P67](#p67) |
| then | [P20](#p20) `\|\|` with NULL | Decision already taken, but it is an operator in the value evaluator, so it is one fix now that R13 is done |
| 9f | [P42](#p42) `MODE` is numeric-only | Companion to [R12](ENGINE_REFACTORING.md#r12), and cheap if taken with it: the shadowed implementation already handles non-numerics and preserves type, so the fix is largely to stop the live path throwing away what it knows. Also buys the corpus its clearest tie-break case |
| 10 | [P25](#p25), [P67](#p67) | Hard errors — visible, so less urgent than any of the above |
| ~~10~~ | ~~[P68](#p68) `__expr_1` in `SELECT *`~~ | ✅ **Fixed 2027-01-01**, with P81 |
| ~~next~~ | ~~[P71](#p71) a method call ignores its table prefix~~ | ✅ **Fixed 2026-12-27**. Found [P72](#p72) |
| ~~next~~ | ~~[P72](#p72) a SELECT alias beats a real column in WHERE and GROUP BY~~ | ✅ **Fixed 2026-12-27** |
| ~~first~~ | ~~[P80](#p80) the TUI runs none of the rewriters~~ | ✅ **Fixed 2027-01-01**. Order for the rest of this group: [R15](ENGINE_REFACTORING.md#r15) |
| ~~next~~ | ~~[P81](#p81) a computed `IN` reads the wrong table in a join~~ | ✅ **Fixed 2027-01-01**, by deleting a rewriter |
| ~~next~~ | ~~[P82](#p82) HAVING confuses `COUNT(x)` with `COUNT(DISTINCT x)`~~ | ✅ **Fixed 2027-01-01**, with [P74](#p74) |
| ~~next~~ | ~~[P83](#p83) QUALIFY is ignored in nested queries~~, ~~[P15](#p15)~~ | ✅ **Fixed 2027-01-01** |
| ~~next~~ | ~~[P26](#p26), [P87](#p87) window functions in a grouped query~~, ~~[P88](#p88) NULL ranks~~ | ✅ **Fixed 2027-01-01** |
| with P73 | [P84](#p84) a reused CTE name means the outer one | Silent, but rare |
| then | [P85](#p85) DISTINCT with an unselected ORDER BY | Silent |
| ~~next~~ | ~~[P79](#p79) OFFSET without LIMIT is ignored~~ | ✅ **Fixed 2027-01-01** |
| ~~next~~ | ~~[P74](#p74) an aggregate in HAVING is wrong inside a subquery~~ | ✅ **Fixed 2027-01-01** |
| next | [P73](#p73) no subquery works inside a derived table or UNION arm | An error, but a wide gap, and [P3](#p3) step 4 wants it closed first |
| ~~decide~~ | ~~[P70](#p70) unknown table reads the loaded file~~ | ✅ **Fixed 2026-12-27**, with [P76](#p76) and [P77](#p77) |
| ~~next~~ | ~~[P78](#p78) ORDER BY / LIMIT after a UNION go to the last arm~~ | ✅ **Fixed 2026-12-27**. Found [P79](#p79) |
| 10b | [P39](#p39) `x/0` errors, voiding the whole statement | Hard error like row 10, but the only one whose blast radius is the *query* rather than the cell. Settle the four inconsistent call sites as one decision; it currently has no live probe (see the entry) |
| 11 | [P35](#p35), [P36](#p36), [P43](#p43) | Not parity obligations — a DuckDB extension, a naming difference, and a `RANGE` endpoint convention. Decide *whether*, not just when. P43 is the one with a migration cost attached, so it wants deciding before it accumulates more callers |
| 12 | [P40](#p40) a generator's args can't reference columns | Hard error and loudly signposted, so last by blast radius. **Piece 1 (the message) shipped 2026-09-06** after it misdirected a second investigation; pieces 2 (resolve args against the real table) and 3 (row-wise explode) remain, and the explode feature still waits on the `UNNEST` decision |
| — | [P27](#p27) `OR` in `JOIN ... ON` | **Reclassified 2026-08-08, re-scoped 2026-09-04 — possibly smaller than it was filed as.** The AST is still the blocker (`JoinCondition` is a `Vec` of AND-ed conditions with nowhere to put an `OR`), but the executor already evaluates expressions per row pair and already has a merged-row `cross_join`, so `INNER JOIN ON <expr>` may lower to cross-join + the R10 WHERE evaluator. Do the timeboxed scoping pass in the entry before sequencing this |

P27–P30 jump the queue because all four were found *by* fixing something else,
and all four are the dangerous shape: wrong data that looks plausible. Two of
them hide themselves especially well — P28's "too many rows" invites adding
another filter downstream until the output looks right, and P30's zero rows
reads as "no matching data" rather than as a defect.

That four serious silent bugs fell out of fixing one parser check is the
strongest argument yet for the corpus approach: none of them had a failing unit
test, and two had *passing* ones asserting the broken behaviour.

**A third lesson, from closing P28 (2026-08-16): a finding is written up from
one probe, and inherits that probe's blind spot.** P28 was filed as "the WHERE is
ignored" because it was diagnosed with `SELECT COUNT(*)`, which can only report a
row count. The staged table was in fact the *entire source table* — every column,
plus the ordering lost. Re-probe a finding from a different angle before scoping
the fix; the entry describes the symptom that was looked for, not necessarily the
defect. The same session's sweep for other consumers of the same route turned up
[P31](#p31), a live zero-rows bug in the `--limit` flag that nobody had reported.

**A fourth, from P46–P48 (2026-09-12): writing examples is discovery.** Those
three came out of one afternoon writing `examples/countries.sql` — not from the
corpus, not from a fix, but from asking a real dataset ordinary questions
("which borders cross a continent", "largest country per region"). Two were
silent wrong answers in shapes the corpus did not cover, and the corpus grew by
seven cases as a result. The examples directory is cheap discovery surface and
worth mining deliberately when the open list runs short: unlike the corpus, it
is written to be *interesting* rather than to be exhaustive, which is exactly how
it wanders outside the tested envelope.

**A fifth, from fixing P46 (2026-09-13): a case moving the right way still has to
be explained.** The `--check` contract flags *any* drift, and the easy reading of
a GAP → AGREE is "bonus fix". Four cases moved that P46 did not target. One
(`qualify_row_number`) was a wrong answer that happened to agree on a query with
no WHERE; one (`in_subquery_correlated`) agreed by coincidence of the data; two
went from a loud error to a silent wrong answer. Each unexpected move got its
own probe against DuckDB before its `expect` was touched, and two of them
changed the fix. Treat unexplained movement in either direction as a finding.

**A fourth lesson, from closing P41 (2026-09-06): the entry named a fix site, and
the fix site was dead code.** `ModeState` in `src/sql/aggregates/mod.rs` is
exactly what you find by grepping for MODE, and it is shadowed — a second, newer
aggregate registry is consulted first, so the live implementation is a different
tally in a different file ([R12](ENGINE_REFACTORING.md#r12)). The fix was applied,
the tests passed, and the repro still flipped between runs. Generalised: **an
entry's "Where" line is a lead, not a location. Confirm a fix site by changing it
and watching the symptom move.** Where two implementations of the same operator
exist, expect the *older-looking* one to be the dead one, since migrations here
add to the new registry without removing from the old.

**A fifth, cheaper one from the same session: check the fixture, not just the
query.** P41's repro leaned on `RANGE(1,50)` being a 25/25 even/odd split. It is
— for us. DuckDB's `range` stop bound is exclusive, so the same query is 25/24
there and the tie the repro depends on does not exist. That is now [P43](#p43),
and it was found only because a corpus case forces both engines to run the same
text. Any repro written against one engine carries assumptions about that
engine's builtins.

**Two lessons from closing P29/P30 (2026-08-08), both worth generalising:**

1. **Two findings filed as different classes were one bug.** P29 was "a parse
   gap", P30 "an evaluation bug", and they were the same misplaced precedence
   seen from two operand orders. Before fixing findings that sit in the same
   area, check `--query-plan` on each — a mis-parse can yield a well-formed AST
   that simply means something else, which is indistinguishable from an
   evaluation fault by result alone.
2. **Closing a parse error can expose a second, unrelated divergence beneath
   it.** `in_subquery_then_and` went GAP → DIFFER, not GAP → AGREE, because the
   parse error had been masking P18. That is progress and the case stays pinned,
   now against P18. Expect this whenever a fix makes previously-unrunnable
   queries run: budget for the finding underneath rather than assuming the
   bucket goes straight to AGREE.

[P3](#p3) (correlated subqueries) is the active item from 2026-12-26: four PRs, planned
in its entry, which take R6 and R7 in
[`ENGINE_REFACTORING.md`](ENGINE_REFACTORING.md) along with it.

### After parity: rewrite the README

Agreed 2027-01-01, to start when this work is close to done. Not before.

- **Why:** the README has good things in it, but it reads like a fun tool. It
  should show what sql-cli can seriously do.
- **Shape:** recipes. Many small examples of things it can do, under sections such
  as conversions, so a reader sees at once what the tool is for.
- **Keep:** the good parts of today's README, moved into the recipes.

## Status legend

| Status | Meaning |
|---|---|
| 🔴 OPEN | confirmed divergence, not yet addressed |
| 🟡 IN PROGRESS | being worked |
| 🟢 FIXED | resolved; corpus case now AGREEs |
| ⚪ WON'T FIX | intentional divergence — rationale recorded |

Each entry maps to a corpus case (so `expect=` in the TOML and this log stay in
sync). When an issue is FIXED, its case should flip to `AGREE` and the `expect`
annotation be removed.

---

## Open issues

### P1 — `SUBSTRING` is 0-indexed; SQL standard is 1-indexed
- **Status:** 🟢 FIXED (2026-06-27)
- **Corpus:** `03_functions.toml :: fn_substring` (now AGREE; `expect` dropped)
- **Observed:** `SUBSTRING('AAPL', 1, 2)` → sql-cli `'AP'`, DuckDB/standard `'AA'`.
- **Decision:** **Fixed by splitting the two call syntaxes**, not by flipping one
  global index. The same `SubstringMethod` struct backs both forms:
  - **SQL function** `SUBSTRING(s, start, len)` → now **1-based** (SQL standard /
    DuckDB / SQL Server). A `start < 1` still anchors at the head and consumes
    part of `len`, matching DuckDB (`SUBSTRING('hello',0,2)` → `'h'`).
  - **C# method** `s.Substring(start, len)` → stays **0-based** (.NET semantics),
    preserving the deliberate C#-style affordance.
  Mechanically: `SqlFunction::evaluate` is 1-based; `MethodFunction::evaluate_method`
  is overridden to be 0-based; both delegate to a shared `SubstringMethod::extract`.
  Method-call dispatch (`arithmetic_evaluator.rs::evaluate_method_on_value`) now
  routes through the method registry first (`get_method().evaluate_method()`), so
  the two forms can diverge — behavior-preserving for every other method, whose
  default `evaluate_method` just prepends the receiver and calls `evaluate`.
- **Notes:** This generalizes the position-function audit: `INDEXOF` (method,
  0-based) vs `INSTR` (SQL, 1-based) already followed the same function-vs-method
  split, and now `SUBSTRING` is consistent with it. `LEFT`/`RIGHT` take counts,
  not positions, so are unaffected. Examples using the SQL form with 0-based
  args were corrected (`join_left_expression_demo.sql`); the
  `showcase_deterministic` expectation was re-captured (`'ello '` → `'Hello'`).

### P2 — `CAST(expr AS type)` not supported
- **Status:** 🟢 FIXED (2026-07-04)
- **Corpus:** `03_functions.toml :: fn_cast_int` (now AGREE; `expect` dropped),
  plus `fn_cast_int_to_double`, `fn_cast_num_to_varchar`,
  `fn_cast_precision_ignored`, `fn_try_cast_null_on_failure`.
- **Observed (before):** Parse error `Expected RightParen, found As`. There was no
  `CAST` in the parser; the engine relied on evaluation-time **coercion**, and
  `CONVERT` is unit conversion (3 args), not type casting.
- **Decision:** **Fixed as explicit sugar over the coercion layer.** `CAST` /
  `TRY_CAST` are **lowered in the parser** into a two-arg function call
  `CAST(expr, 'TYPE')` (the `AS type` clause is intercepted in
  `src/sql/parser/expressions/primary.rs`), so they flow through the existing
  evaluator, WHERE path, and every AST walker without a new `SqlExpression`
  variant. The cast itself is a registry function
  (`src/sql/functions/cast.rs`) — matching the "everything goes through the
  registry" principle.
- **Type confines (deliberate):** we collapse SQL's char/numeric "zoo" onto the
  five types `DataValue` stores — INTEGER, DOUBLE (FLOAT/REAL/DECIMAL/NUMERIC),
  VARCHAR (CHAR/TEXT/STRING/…), BOOLEAN, DATE/TIMESTAMP. A precision/scale spec
  such as `DECIMAL(10,2)` or `VARCHAR(50)` **parses and is ignored** — no
  fixed-width CHAR, no decimal scale. Target types we cannot represent (e.g.
  `BLOB`) are a **query error**, even under `TRY_CAST`.
- **Semantics matched to DuckDB:** NULL casts to NULL; float→int **rounds**
  (DuckDB rounds, does not truncate) using **round-half-to-even** so `.5` ties
  agree (`CAST(2.5 AS INT)=2`); `CAST` errors on an invalid value while
  `TRY_CAST` yields NULL.
- **Notes:** Coercion-first is our design; CAST is explicit sugar over the same
  rules so results stay consistent with implicit coercion. The DuckDB-idiomatic
  `expr::type` postfix operator is a deliberate follow-up (needs a lexer token);
  the portable `CAST(... AS ...)` form works in both engines for the corpus.

### P3 — Correlated subqueries do not apply the outer-row correlation
- **Status:** 🔴 OPEN — **theme / root cause**, covers several corpus cases
- **Corpus:** `05_subqueries.toml :: *correlated*` (except `*_uncorrelated`), all
  GAP: refused with a clear error since step 3 (2026-12-27). `12_correlated.toml`
  adds worked examples on two small tables, each also asked without correlation;
  those AGREE today. `examples/correlated_subqueries.sql` has them as a script.
  Step 4 must turn the correlated ones into AGREE, and drop the example's `[SKIP]`s.
- **Observed:** A subquery referencing an outer column (`WHERE x.region = s.region`)
  does not see the outer row — it evaluates as if the outer reference is empty,
  so correlated scalar subqueries error ("0 rows"), correlated `IN` returns an
  empty set, and `EXISTS` / `NOT EXISTS` don't parse at all.
- **Decision:** **Fix** — central to the column-scoping work. Two parts:
  1. **Parser:** accept `[NOT] EXISTS (<subquery>)` as a predicate.
  2. **Executor:** evaluate correlated subqueries per outer row, resolving outer
     column references through an enclosing scope. This is the same scoping spine
     that nested-SQL column resolution needs generally.
- **Notes:** Uncorrelated scalar / `IN` / derived-table subqueries already AGREE;
  the gap is specifically the outer-row binding. Highest-leverage fix here — one
  root cause unlocks five cases and the broader nested-scoping goal.
- **Structural root cause:** [R7](ENGINE_REFACTORING.md) — subqueries are
  *substituted* by an up-front AST rewrite pass, never *evaluated* per row, so
  there is no outer row to correlate against. Groundwork tracked as
  [R2](ENGINE_REFACTORING.md) (traversal helpers, needed before the `EXISTS`
  variant can be added safely) and [R6](ENGINE_REFACTORING.md) (the existing
  correlation analyzer is unwired and untested).
- **Plan (agreed 2026-12-26), one PR each:**
  1. ✅ (2026-12-26) A scalar subquery with no rows is NULL — [P69](#p69). Correlation makes
     "no matching rows" ordinary, so this comes first.
  2. ✅ (2026-12-26) Parse `[NOT] EXISTS`; it works uncorrelated, and a
     correlated one is a clear error. Nine corpus cases (`exists_*`,
     `not_exists_uncorrelated`), all AGREE: 233 → **242**. One AST variant,
     `Exists`; `NOT EXISTS` is a `Not` around it. Correlation is told by
     `outer_prefixes` (`correlated_subquery_analyzer.rs`): a table prefix the
     subquery uses but no FROM or JOIN of its own introduces. Step 3 applies the
     same test to scalar and `IN` subqueries.
  3. ✅ (2026-12-27) Every correlated subquery is a clear error instead of a
     silent wrong answer. The whole statement is checked before anything runs
     (`reject_correlated`), so clauses the executor never visits are covered:
     ORDER BY and JOIN ON used to ignore the subquery, and joined derived tables
     were wrong too. An alias now hides its table's name, so in
     `FROM emp WHERE sal > (SELECT AVG(e.sal) FROM emp e WHERE e.dept = emp.dept)`
     `emp` is the outer one. `in_subquery_correlated` stopped agreeing by
     coincidence. Closed [R6](ENGINE_REFACTORING.md#r6); found [P73](#p73),
     [P74](#p74) and [P75](#p75).
  4. Run correlated subqueries per outer row in WHERE and SELECT: put the outer
     row's values into the subquery as literals, run it, and remember the result
     per distinct set of values. Uncorrelated ones keep the up-front pass.
     HAVING and JOIN ON stay an error for now.
- **Decided with the plan:**
  - *Outer columns must be qualified at first* (`t.symbol`). A bare name found
    only in the outer table stays "column not found"; supporting it needs the
    inner table's columns before the subquery runs, so it is a later PR.
  - *P3 goes before [R14](ENGINE_REFACTORING.md#r14).* Outer values are filled in
    before the inner query resolves any column, so P3 needs no shared resolver.
    Rejecting unknown prefixes ([P49](#p49)) waits for R14.

### P4 — Self-join of the base table fails to resolve
- **Status:** 🟢 FIXED (2026-07-11)
- **Corpus:** `04_joins.toml :: self_join_base`, `self_join_aggregate`,
  `self_left_join_base` (all AGREE)
- **Observed (was):** `FROM trades a JOIN trades b ...` → "Cannot resolve table
  'trades' for JOIN". Joins to derived tables / CTEs built from the same source
  already worked; only re-referencing the base table by name failed.
- **Fix:** In `query_engine.rs`, when a JOIN target names the main FROM table it
  now re-references the already-loaded source (`base_table_name` check) and applies
  the join alias to its qualified columns, mirroring the CTE-in-join path. The
  right side's columns collide by name with the left, so `HashJoinExecutor` renames
  them to `<alias>.<col>`, which lets `b.col` resolve in projection.

### P5 — `CROSS JOIN` to a FROM-less subquery has wrong cardinality
- **Status:** 🟢 FIXED (2026-07-11)
- **Corpus:** `04_joins.toml :: cross_join_constant` (now AGREEs)
- **Observed (was):** `trades t CROSS JOIN (SELECT 1 AS k) c` returned 92×92 = 8464
  rows instead of 92. A FROM-less subquery (`SELECT 1 AS k`) yielded one row per
  outer row instead of a single constant row.
- **Fix:** A FROM-less SELECT now sources from `DataTable::dual()` (a single-row
  DUAL table) instead of reusing the caller's outer table, in
  `query_engine.rs`. It produces exactly one row.

### P6 — `INTERSECT` / `EXCEPT` not implemented
- **Status:** 🟢 FIXED (2026-07-25)
- **Corpus:** `06_ctes_setops.toml :: intersect`, `except` (both now AGREE;
  `expect` dropped)
- **Observed (was):** "INTERSECT is not yet implemented" / "EXCEPT is not yet
  implemented". `UNION` and `UNION ALL` already AGREE.
- **Fix:** Filled in the two `return Err(...)` stubs in the set-op loop of
  `query_engine.rs`. Both operate on the already-materialized `combined_table`
  (left) and `next_table` (right):
  - **INTERSECT [DISTINCT]** keeps left rows whose key is present in the right,
    deduplicated.
  - **EXCEPT [DISTINCT]** keeps left rows whose key is *absent* from the right,
    deduplicated.
  Both are DISTINCT by default (SQL standard), so each filters and dedups inline
  in one pass rather than setting `needs_deduplication` (that flag stays
  UNION-only). The row key is `format!("{:?}", row.values)` — the **same
  equality basis** `apply_distinct` uses for UNION, so set membership is
  consistent across all four set ops. Left-to-right evaluation of chained set
  ops is unchanged (INTERSECT-binds-tighter precedence remains a separate,
  pre-existing limitation, not exercised by the corpus).
- **Corpus note:** the `except` case threshold was moved from `amount > 2000` to
  `> 3000`. Every region has a sale > 2000, so the original form was trivially
  empty and would have AGREEd for the wrong reason (cf. the tier-7 `having_in_list`
  lesson); `> 3000` leaves `{Oceania}`, a genuine left-minus-right difference.

### P7 — Multi-condition join evaluates extra-condition operands by position
- **Status:** 🟢 FIXED (2026-07-12)
- **Corpus:** `04_joins.toml :: join_condition_operand_order` (now AGREEs)
- **Observed (was):** `... JOIN trades b ON a.symbol = b.symbol AND b.price < a.price`
  returned rows where `bp > ap`, violating the predicate. The multi-condition
  nested-loop paths (`nested_loop_join_{inner,left}_multi` in `hash_join.rs`)
  evaluated each extra condition's `left_expr` against the **left** table and
  `right_expr` against the **right** table by *syntactic position*, ignoring the
  actual alias/table each operand belongs to. So `b.price < a.price` (right-table
  column written first) was silently evaluated as `a.price < b.price`. Writing the
  same predicate left-table-first (`a.price > b.price`) AGREEd. Affected INNER and
  LEFT joins.
- **Fix:** Each ON operand is now routed to its owning table by *alias qualifier*
  rather than syntactic position, in `hash_join.rs`. `operand_uses_right` decides
  the side: an operand whose prefix equals the join alias belongs to the joined
  table, any other prefix belongs to the opposite table, and unqualified operands
  fall back to the old positional default. A `join_alias_is_right` flag threaded
  into `nested_loop_join_{inner,left}_multi` keeps this correct for the swapped
  RIGHT-join path (where the join-alias columns live in the `left_table` arg).
  This is orientation-independent and needs no separate left-alias plumbing: the
  left/current table accumulates every non-join alias, so "prefix != join alias →
  left table" holds for chained joins too. The operator is then applied between the
  two operands exactly as written.
- **Regression test:** `tests/join_operand_order_tests.rs` pins the self-consistency
  property (operand order can't change the result) for INNER and LEFT in plain
  `cargo test`, independent of the DuckDB corpus.

### P8 — Multi-condition RIGHT JOIN mislabels columns and NULLs the wrong side
- **Status:** 🟢 FIXED (found 2026-07-12 while verifying P7; fixed 2026-07-17)
- **Corpus:** `04_joins.toml :: right_join_multi_condition` (now AGREE)
- **Observed:** `... a RIGHT JOIN trades b ON a.symbol = b.symbol AND a.price < b.price`
  returned the right *number* of rows but wrong content: the outer (`a`) columns'
  values surfaced under `b`'s alias and vice-versa, and NULLs were emitted for the
  wrong side (the `b` columns instead of the unmatched `a` columns). The RIGHT path
  reused `nested_loop_join_left_multi` with the tables swapped but passed the join
  alias unchanged, so both the `[joined, FROM]` result-column order and the
  outer-side NULL emission were applied to the swapped-in table. This was
  **separate from P7** — the P7 operand routing was orientation-correct here; the
  defect was purely in RIGHT-join result-column assembly.
- **Scope note:** Single-condition RIGHT joins (the hash path) always AGREEd, so
  this was confined to the multi-condition nested-loop RIGHT path.
  **Wrong, found 2026-10-03:** there was no single-condition RIGHT JOIN case
  to AGREE — the hash path has the same fault, filed as [P63](#p63) (fixed
  2026-10-10).
- **Fix:** Added a dedicated `nested_loop_join_right_multi` in `hash_join.rs`
  instead of reusing the swapped LEFT builder. It emits result columns in
  `[FROM, joined]` order (matching INNER/LEFT), keeps the FROM table's qualified
  names, applies the join alias only to the joined table on a name collision, and
  iterates the joined table as the outer loop so every joined row is kept and the
  FROM columns NULL-fill on no match. Operand routing (P7) is preserved. Data and
  matching were already correct — this was a labelling/ordering change only.
- **Regression test:** `tests/join_operand_order_tests.rs ::
  right_join_multi_condition_labels_correct_side` pins that the `a.*`/`b.*` values
  land under the correct aliases and NULLs fall on the FROM side, in plain
  `cargo test` (independent of the DuckDB corpus).

### P9 — `HAVING` silently mishandles an aggregate nested in a non-comparison operator
- **Status:** 🟢 CLOSED 2026-07-19 — all three corpus cases now AGREE
- **Corpus:** `07_grouping.toml :: having_between`, `having_in_list`,
  `having_case` — `expect` dropped, they are plain AGREE cases now.
  `having_comparison` / `having_sum_comparison` were already AGREE.
- **Observed:** `HavingAliasTransformer` rewrites an aggregate in `HAVING` to
  reference its computed alias, but its traversal handles only `FunctionCall`,
  `BinaryOp` and `Not`. An aggregate reached through any other operator is never
  rewritten, and the result is **silently wrong in both directions**:

  | Query | Correct | sql-cli |
  |---|---|---|
  | `HAVING COUNT(*) BETWEEN 1 AND 2` | 1 row | **4 rows** (under-filters) |
  | `HAVING COUNT(*) IN (4, 5)` | 2 rows | **0 rows** (over-filters) |
  | `HAVING CASE WHEN COUNT(*) > 2 THEN 1 ELSE 0 END = 1` | 2 rows | **0 rows** |

  No error is raised in any of these — the predicate simply doesn't do what it
  says. `HAVING COUNT(*) > 2` works, which is why this went unnoticed.
- **Found:** 2026-07-18, while surveying transformers for the
  [R2](ENGINE_REFACTORING.md) walker migration. **Not found by testing** — the
  corpus had no `HAVING` coverage at all before this entry.
- **Root cause:** [R3](ENGINE_REFACTORING.md) — hand-rolled traversals ending in
  a `_ => {}` catch-all. `collect_aggregates_in_having` and
  `rewrite_having_expression` each miss 14 of the 24 expression variants. The
  code comment at `having_alias_transformer.rs:213` acknowledges the untransformed
  aggregate "will fail later"; in practice it does not fail, it returns wrong rows.
- **Decision:** **Fix** via the R2 migration — moving both functions onto
  `walk::visit_children` / `map_children` retires the catch-all and covers every
  variant. Constraint: the aggregate arm must *not* delegate to the walker, or it
  would start recursing into aggregate arguments and break the deliberate
  "no nested aggregates" invariant.
- **Fixed:** 2026-07-19. Both functions now read "handle the aggregate, delegate
  the rest" — `collect_aggregates_in_having` returns early on an aggregate then
  calls `visit_children`; `rewrite_having_expression` does the same with
  `map_children`. 74 lines of hand-rolled match became 24. The constraint above
  held: the early return *is* what keeps aggregate arguments untraversed.
  Two things worth recording, neither obvious before the migration:
  - **The subquery boundary works in our favour.** `map_children` does not
    descend into a nested `SelectStatement`, so an aggregate belonging to a
    subquery's own scope is correctly left alone — the outer HAVING must not
    claim it. The opaque default is load-bearing here, not incidental.
  - **`having_not` stayed a GAP**, exactly as P10 predicted. Good evidence the
    two entries were correctly split rather than being one finding.

### P10 — `HAVING NOT (...)` errors in the evaluator
- **Status:** 🟢 FIXED (2026-07-25)
- **Corpus:** `07_grouping.toml :: having_not` (now AGREE; `expect` dropped)
- **Observed (was):** `HAVING NOT (COUNT(*) > 2)` →
  `Unsupported expression type for arithmetic evaluation: Not { ... }`.
- **Distinct from P9:** here the aggregate *is* rewritten correctly (the
  transformer does handle `Not`), and the failure was downstream — the arithmetic
  evaluator had no `Not` arm for a post-aggregation predicate. Fixing P9 did not
  fix this, exactly as predicted.
- **Fix:** Added a `Not { expr }` arm to `ArithmeticEvaluator::evaluate`
  (`src/data/arithmetic_evaluator.rs`), immediately after the `Between` arm. It
  evaluates the inner expression and negates it through the existing `to_bool`
  helper (the same truthiness the `AND`/`OR` arms use), with SQL three-valued
  logic on the NULL edge: `NOT NULL` → NULL rather than a coerced `true`. The
  corpus case returns just `Oceania,1` (the one group with `COUNT(*) <= 2`),
  matching DuckDB.

### P11 — A `SELECT` alias is not expanded on the LHS of an `IN` subquery
- **Status:** 🟢 FIXED (2026-07-25)
- **Corpus:** `02_where.toml :: select_alias_in_in_subquery` (now AGREE; `expect`
  dropped)
- **Observed (was):** `SELECT symbol, price * 2 AS dbl FROM trades WHERE dbl IN
  (SELECT ...)` → `Column 'dbl' not found`. The same alias resolves fine as the
  LHS of a plain comparison or an `IN`-list, so this looked specific to the
  subquery form.
- **Root cause (documented):** [R3](ENGINE_REFACTORING.md). `WhereAliasExpander`
  never matched `InSubquery` / `NotInSubquery` / the tuple forms, so the
  **same-scope** LHS operand was skipped along with the subquery.
- **Second, undocumented layer (found while fixing):** the alias fix alone was
  *necessary but not sufficient*. Once `dbl` expands to `price * 2`, the LHS is a
  compound expression — and `price * 2 IN (SELECT ...)` **fails even with no
  alias at all**. The `InOperatorLifter` transformer normally lifts an
  expression-LHS `IN`-list into a computed CTE column, but it only matches
  `InList` / `NotInList`; an `IN`-**subquery**'s `InList` is synthesized *later*
  by `SubqueryExecutor`, after the lifter has run, so `evaluate_in_list` received
  a raw expression LHS and its `extract_column_name` errored. This was a
  pre-existing bug the alias case merely exposed.
- **Fix (two parts):**
  1. **R2 migration of `WhereAliasExpander`.** Rewrote `expand_expression` to
     intercept only the two nodes that carry a real rule (a bare column naming an
     alias; a method-call *string* receiver the walker can't reach) and delegate
     all structural recursion to `walk::map_children`. That retired ~230 lines of
     hand-rolled arms **and** the `_ => (clone, false)` catch-all, and picked up
     the four subquery-LHS variants for free — the walker visits their same-scope
     operands while treating the nested `SelectStatement` as an opaque scope
     boundary (so a `dbl` inside the subquery body is correctly left alone).
     Regression: `where_alias_expander.rs ::
     test_expands_alias_on_in_subquery_lhs_not_body`.
  2. **Expression LHS in `evaluate_in_list` / `evaluate_between`.** Added
     `RecursiveWhereEvaluator::evaluate_operand_value`, which looks up a plain
     column but evaluates any other expression through the `ArithmeticEvaluator`
     — the same delegation `evaluate_binary_op` already does for its LHS. Both
     `IN` and `BETWEEN` now accept a compound LHS.
- **Note:** the ideal long-term home for part 2 is the [R7](ENGINE_REFACTORING.md)
  per-row subquery evaluation; this is the correct localized fix until then, and
  it stands on its own (it fixes alias-free `expr IN (subquery)` too).

### P12 — `WITH` is rejected in expression position
- **Status:** 🟢 FIXED (2026-07-25)
- **Corpus:** `06_ctes_setops.toml :: cte_in_expression_position` (now AGREE;
  `expect` dropped)
- **Observed (was):** `WHERE price > (WITH avg_cte AS (...) SELECT a FROM avg_cte)`
  → `Parse error: Unexpected token in primary expression: With`. Rejected in every
  expression position tried — scalar subquery, `BETWEEN` operand, `IN`-list
  element, and tuple `IN` (which reported "Tuple IN requires a subquery on the
  right"). DuckDB accepts a CTE inside a scalar subquery.
- **Found:** 2026-07-18, while trying to write a regression test for the
  `cte_hoister` walker migration — the test could not be expressed.
- **Fix:** Pure parser change. `parse_subquery()` *already* dispatched a leading
  `WITH` to the CTE parser (`parse_with_clause_inner`); the only blockers were the
  subquery-detection guards that gated on `Token::Select` alone. Widened them to
  `Token::Select | Token::With` in both spots a subquery is recognised:
  - `expressions/primary.rs` — the scalar-subquery branch after `(`, plus the two
    tuple-`IN` guards (`(a, b) IN (…)` / `NOT IN`).
  - `expressions/comparison.rs` — the `x IN (…)` and `x NOT IN (…)` subquery
    branches.
  So a CTE is now accepted wherever a subquery already was, matching DuckDB.
- **Side effect resolved:** the `ScalarSubquery` / `InSubquery` arms of
  `CTEHoister::hoist_from_expression` were previously **unreachable dead code**
  (expression-position CTE hoisting never had an input); they now receive real
  input.

### P13 — Unparsed trailing tokens are silently discarded, taking later clauses with them
- **Status:** 🟢 FIXED — stage 1 (reject trailing input) 2026-08-02, stage 2
  (`NULLS FIRST` / `NULLS LAST`) 2026-09-05 in one slice with [P17](#p17).
- **Corpus:** `08_ordering.toml :: trailing_garbage_token` (BOTH_ERR — the root
  cause, pinned directly), `order_by_nulls_last_limit` and
  `order_by_nulls_first_limit_nullfree` (the instance users actually hit; both
  AGREE since stage 2). Controls: `order_by_limit`,
  `order_by_nulls_last_no_limit`. The stage-2 acceptance criteria are the five
  `null_edges.csv` cases listed below, not these.
- **Observed:** `ORDER BY amount DESC NULLS LAST LIMIT 3` returns **all 20 rows**
  instead of 3. No error. The `LIMIT` is simply gone.
- **Root cause — broader than it first looks.** `NULLS` is not the issue; there
  is **no `NULLS` handling anywhere in `src/sql/`**. The parser stops at the
  first token it cannot place and **silently ignores the entire remainder of the
  statement**, including every clause after it. Verified with a nonsense token:

  | Query | Result |
  |---|---|
  | `... ORDER BY amount DESC FROBNICATE LIMIT 3` | 20 rows, no error (LIMIT dropped) |
  | `... GROUP BY country FROBNICATE LIMIT 2` | 13 rows, no error (LIMIT dropped) |
  | `SELECT country FROM international_sales FROBNICATE` | 20 rows, no error |

  So *any* typo, or any clause we don't support, degrades into a **different
  query that runs successfully**. This is the same silent-wrong-answer class as
  P9, but at the parser level and therefore unbounded in scope — it is not
  confined to one clause or one transformer.
- **Decision:** **Fix**, in two stages, and keep them separate:
  1. **Reject trailing input.** After parsing a statement, require EOF (or a
     statement separator) and error otherwise. This converts an unbounded class
     of silent wrong answers into loud parse errors.
  2. **Implement `NULLS FIRST` / `NULLS LAST`** as a real `OrderByItem` option.
     DuckDB defaults to NULLS LAST for ASC and NULLS FIRST for DESC; our current
     NULL ordering is untested (see note below).
- **Expected corpus churn — plan for it.** Stage 1 alone moves the two NULLS
  cases **DIFFER → GAP**, not to AGREE, and moves `trailing_garbage_token` to
  BOTH_ERR. That is the correct intermediate state: a hard error is strictly
  better than a silently different answer. Only stage 2 flips the NULLS cases to
  AGREE.
- **Acceptance test for stage 2:** `examples/jsonl_logs.sql` carries the
  `ORDER BY latency_ms DESC NULLS LAST LIMIT 5` statement that motivated this,
  which was marked `-- [SKIP]` (2026-09-02) so the examples smoke run stayed
  green, next to the NULLS-free version that did run. **The `[SKIP]` was dropped
  2026-09-05** and both statements now return the identical top 5 — the
  filtered set contains a row with a NULL `latency_ms`, so `NULLS LAST` is doing
  real work there and the default agreeing with it is the P17 change visible
  end-to-end. Note the JSONL fixture *does* contain NULLs inside the filtered set
  (16 rows pass `status IS NOT NULL`, one of which has a NULL `latency_ms`),
  so unlike the corpus it can pin real NULL-ordering semantics, not just the
  lost `LIMIT`.
- **Note on fixtures — superseded 2026-09-04, and the correction matters.** This
  entry used to say every corpus data file was NULL-free. That was true when it
  was written; `null_edges.csv` (12 rows, NULLs in five columns, both engines
  verified to see the same ones) was purpose-built for tier 08 shortly after, and
  the P17 cases already use it. But **the three `order_by_nulls_*` cases above
  were never moved onto it** — they still run on `international_sales.csv`, which
  is 100% NULL-free (re-verified 2026-09-04: 0 empty fields in 20 rows).
  Consequence: those three pin *"the clause parses and the `LIMIT` survives"* and
  nothing more. An implementation that accepts `NULLS LAST` into the AST and then
  ignores it in the comparator flips all three to AGREE and passes `--check`.
  **They are not the acceptance criteria for stage 2.**
- **Acceptance criteria for stage 2 (added 2026-09-04):** five cases on
  `null_edges.csv` — `order_by_nulls_first_asc_numeric`,
  `order_by_nulls_last_asc_numeric`, `order_by_nulls_first_desc_numeric`,
  `order_by_nulls_first_string`, `order_by_nulls_first_limit` (all `GAP`; the
  parse error is the current state). The load-bearing ones are the **`NULLS
  FIRST`** cases: once [P17](#p17) makes NULLS LAST the default in both
  directions, an explicit `NULLS LAST` agrees with the default whether or not the
  clause is honoured, so only `NULLS FIRST` can fail on a parsed-and-dropped
  clause. `order_by_nulls_first_limit` carries both halves of P13 at once and is
  the sharpest single check: the answer is exactly ids 3, 10, 11 (all NULL-scored),
  so a dropped clause returns a different *set*, not a subtly different order.
  All five closed 2026-09-05, `order_by_nulls_first_limit` included.
- **Stage 1, as built (2026-08-02).** `Parser::parse` now ends with
  `expect_end_of_statement()`, which accepts an optional trailing `;` and
  trailing comments and otherwise errors with the offending token and its
  position. Three supporting fixes were needed, each a real bug in its own right:
  1. **`;` became a real token.** It had been falling through the lexer's
     catch-all as `Identifier(";")`. Adding `Token::Semicolon` required exactly
     **one** exhaustive match arm across the whole tree — a neat measurement of
     [R3](ENGINE_REFACTORING.md): everywhere else would have silently ignored it.
  2. **`''` escapes in string literals were never implemented.** `read_string`
     stopped at the first inner quote, so `'O''Brien'` lexed as two literals and
     the parser discarded the second — the query meant `WHERE name = 'O'`. There
     was a passing test asserting that query "should parse"; it did, into the
     wrong thing. Now matches DuckDB on `'O''Brien'`, `'a''b''c'` and `''`.
  3. **`;`-separated statements were being dropped.** Script batches split on
     `GO` only, so `a; b;` inside one batch parsed `a` and silently discarded
     `b`. `prime_numbers.sql` had a whole `SELECT` that had never run. Batches
     are now sub-split on top-level `;` (quote- and comment-aware, so a `;`
     inside a literal does not split), and `-q`/`-f` input holding more than one
     statement routes to the script executor instead of the single-query path.
     `GO` semantics are untouched, and statement *scope* is unaffected — the
     executor builds one `ExecutionContext` per script, so `INTO #tmp` stays
     visible across both separators (verified explicitly).
- **Stage 2, as built (2026-09-05).** `OrderByItem` gained a `nulls:
  NullsOrder` field (`Unspecified` / `First` / `Last`), and
  `OrderByItem::nulls_first()` is the single place the default lives — see
  [P17](#p17) for the comparator work it feeds.
  - **`NULLS`, `FIRST` and `LAST` were deliberately *not* made keywords.** They
    are matched contextually, as identifiers, in the one position they can
    appear. All three are plausible column names — `first` and `last`
    especially — and reserving them would have broken queries that have nothing
    to do with NULL ordering, in a codebase that reads user CSVs with arbitrary
    headers. `SELECT nulls FROM t ORDER BY nulls` still parses, and there is a
    test that says so.
  - **A malformed clause errors rather than being ignored**, which is stage 1's
    rule applied to the feature stage 1 was blocking: `NULLS SIDEWAYS` names the
    offending token.
  - **The formatters round-trip what was typed, not what was resolved.** That is
    why `Unspecified` is a distinct variant from `Last` even though the two mean
    the same thing to the comparator — printing `NULLS LAST` onto a query the
    user never wrote it in would be a silent edit.
- **What stage 1 exposed.** Beyond the above: `OR` in a `JOIN ... ON` clause is
  not parsed ([P27](#p27)), and a stray `end` token had been sitting unnoticed in
  `examples/case_when.sql`. Two examples (`prime_numbers`,
  `physics_astronomy_showcase`) gained a result-set each once their dropped
  statements started running; both were checked before re-capturing.

### P27 — `OR` in a `JOIN ... ON` clause is not parsed
- **Status:** 🔴 OPEN — **high priority: was a silent wrong answer until P13**
- **Corpus:** `04_joins.toml :: join_on_or_condition` (GAP).
- **Observed:** `... INNER JOIN b ON a.x = b.x OR a.y = b.y` parses only the
  first condition. Until P13 stage 1 the `OR ...` remainder was **silently
  discarded**, so the join ran on a *truncated predicate* and returned wrong
  rows with no error. Since stage 1 it is a parse error, which is why this is
  filed as a GAP rather than a DIFFER.
- **Found:** 2026-08-02, by P13 stage 1 rejecting what it had previously
  swallowed — in `examples/chemistry.sql`, which had been shipping wrong results
  from `ON Year = latest_year OR Year = earliest_year`.
- **Decision:** **Fix.** Join conditions should accept the same boolean
  expressions `WHERE` does; `AND` already works (multi-condition joins are
  well covered — see P7/P8), so this is `OR` specifically.
- **Acceptance test:** the `examples/chemistry.sql` statement that found this
  is still in the file, marked `-- [SKIP]` (2026-09-02) so the examples smoke
  run stays green. Drop the directive when P27 is fixed — it is the
  end-to-end check, alongside the corpus case.
- **Re-scoped 2026-09-04 — the 2026-08-08 "larger than P3" assessment looks
  pessimistic, and it predates a look at the executor.** Two things narrow it:
  1. **Per-row-pair expression evaluation already exists.**
     `nested_loop_join_inner_multi` / `_left_multi` / `_right_multi`
     (`data/hash_join.rs`) evaluate `SqlExpression` operands for each row pair,
     routing each operand to its owning table by alias rather than syntactic
     position (that is the P7 fix). Arbitrary join predicates are not new ground
     in the executor; only the *shape of the condition* is.
  2. **There is already a merged-row substrate.** `hash_join.rs:789 cross_join`
     materializes a table carrying both sides' columns — which is exactly what
     the Trilean WHERE evaluator from [R10](ENGINE_REFACTORING.md#r10) needs.
     `INNER JOIN ON <expr>` lowers to cross join + WHERE filter, correct by
     construction, and NULL-in-`ON` then falls out of R10 instead of needing its
     own rule.

  So the blocking work is the AST (`JoinCondition` stops being a `Vec` of
  AND-ed conditions) and the parser's AND-only loop at
  `recursive_parser.rs:1987-1992`, plus a decision on which executor path an
  `OR` predicate takes.
- **Caveats, deliberately not discharged — this is a scoping note, not a plan:**
  - **Outer joins cannot use the lowering.** They need "did any right row match"
    tracking, so cross-join-then-filter is INNER-only.
    `nested_loop_join_left_multi` already tracks that, so the shape exists, but
    the shortcut does not extend to it.
  - **`cross_join` is not drop-in.** It caps at 1M result rows for safety, and
    it clones both sides' columns *without* the `_right` collision renaming the
    nested-loop paths do — so overlapping column names would resolve differently
    than they do today.
  - **It is O(n×m).** So is the nested-loop path it would replace, so no
    regression for the shapes already routed there — but the pure
    equality-AND case must keep taking the hash path, or this becomes a
    performance regression dressed as a feature.
- **Next action: a timeboxed scoping pass, not a fix.** Prove the lowering
  end-to-end against `join_on_or_condition` first. That is the cheap experiment,
  and it is what decides whether P27 is a session or a project — which is the
  question the 2026-08-08 note left open.

### P28 — `SELECT ... INTO #tmp` stages the *unfiltered* rows
- **Status:** 🟢 FIXED (2026-08-16)
- **Corpus:** none possible — `INTO #tmp` is our own extension and the reference
  engine has no equivalent, so the oracle here is **our own behaviour
  disagreeing with itself**. Pinned instead by
  `tests/python_tests/test_temp_table_staging.py` (end-to-end, script path) and
  `tests/view_materialization_tests.rs` (env-free, engine level).
- **Observed:** the `WHERE` clause is ignored when the result is staged:

  ```sql
  SELECT COUNT(*) FROM null_edges WHERE score IS NOT NULL;      -- 8  correct
  SELECT id, score INTO #a FROM null_edges WHERE score IS NOT NULL;
  SELECT COUNT(*) FROM #a;                                      -- 12 WRONG
  ```

  Both `INTO` placements (before `FROM`, and after all clauses) do it.
- **Confirmed pre-existing**, not introduced by the P13 work: reproduced from a
  clean build of `main` with all local changes stashed.
- **Wider than filed.** The staged table was the **whole source table**, not a
  filtered copy of the result: `SELECT id, score INTO #a` staged all six columns
  of `null_edges`, and `ORDER BY` was lost too. The finding was written up from a
  `COUNT(*)`, which could only ever show the row count.
- **Why it matters more than the row count suggests.** This is the
  stage-then-combine workflow — pull several sources, stage each into a temp
  table, join them at the end. Every staged table silently contains rows the
  user filtered out, and the error only shows up as "too many rows" much later,
  by which point the natural response is to add *more* filters downstream until
  the output looks right — which masks it permanently.
- **Same family as [P21](#p21):** a filter that is applied on the direct path but
  not on a secondary one.
- **Root cause — one line, and a helper that was almost right.** A `DataView`
  carries three things the source table does not: the `WHERE` filter, the
  `SELECT` projection, and the `LIMIT`/`OFFSET` window. The script path
  (`non_interactive.rs`) stored `final_view.source_arc()` — the *backing table*,
  reached past the view entirely. `QueryEngine::materialize_view` is the shared
  helper that does this correctly and **two other call sites already used it**;
  the script path, which is the one that actually runs `INTO`, did not.
- **A second defect underneath, in the shared helper.** `materialize_view`
  iterated `visible_row_indices()`, documented as *"before limit/offset"*, so
  `SELECT id INTO #a FROM t LIMIT 3` staged all 12 rows — through the two call
  sites that were otherwise correct. Fixed by adding
  `DataView::windowed_row_indices()` (the post-limit set, matching what
  `row_count()` counts) and materializing from that. The pre-limit accessor is
  still there for callers that mean it; its doc comment now names the trap.
- **The sweep this entry asked for found a third site:** [P31](#p31), the
  `--limit` flag. Recorded separately because the symptom is different.

### P14 — An ungrouped aggregate over an empty set returns no row
- **Status:** ✅ FIXED 2026-12-25 — three cases DIFFER → AGREE.
- **Corpus:** `10_aggregate_nulls.toml :: count_star_empty`, `sum_empty`,
  `min_max_empty` (all DIFFER). Controls: `count_nonempty`,
  `grouped_aggregate_empty` (both AGREE).
- **Observed:** When the WHERE clause matches nothing, an aggregate with no
  `GROUP BY` returns **zero rows**; standard SQL (and DuckDB) returns **exactly
  one row**:

  | Query | DuckDB | sql-cli |
  |---|---|---|
  | `SELECT COUNT(*) FROM t WHERE <no match>` | 1 row: `0` | **0 rows** |
  | `SELECT SUM(amount) FROM t WHERE <no match>` | 1 row: `NULL` | **0 rows** |
  | `SELECT MIN(a), MAX(a) FROM t WHERE <no match>` | 1 row: `NULL, NULL` | **0 rows** |

- **Scope — deliberately narrow.** The *grouped* form is already correct:
  `... WHERE <no match> GROUP BY region` returns zero rows in both engines,
  which is right — no rows means no groups. The defect is confined to the
  ungrouped case, where the aggregate is over the whole (empty) input and must
  still produce its one row.
- **Decision:** **Fix.** An ungrouped aggregate query has exactly one output row
  by definition, independent of input cardinality. The fix must fill *every*
  output column (hence the multi-aggregate corpus case): `COUNT` → `0`, every
  other aggregate → `NULL`.
- **Why it matters:** this is the shape a dashboard or summary query takes.
  Returning no row where the caller expects one number is a wrong answer that
  reads as "no data" rather than "zero".
- **Fix:** `apply_select_items` sent an all-aggregate SELECT to the one-row
  path only when the view had rows. Dropping that condition was enough: the
  aggregates already finalize to 0 or NULL over an empty row set.

### P15 — `QUALIFY` rejects an inline window function
- **Status:** ✅ FIXED 2027-01-01, with [P83](#p83): the engine evaluates QUALIFY itself,
  so nothing has to be lifted. The analysis below is the history.
- **Corpus:** `09_window.toml :: qualify_row_number` (AGREE). Controls:
  `window_row_number`, `qualify_select_list_alias` (both AGREE).
- **Observed:** `QUALIFY ROW_NUMBER() OVER (PARTITION BY region ORDER BY amount
  DESC) = 1` → `Expected column name, got: WindowFunction { ... }`
  (`recursive_where_evaluator.rs:987`).
- **Precisely located by the controls.** QUALIFY is **not** broken in general:
  `QUALIFY rn = 1`, referencing an alias defined in the SELECT list, AGREEs. And
  the same window expression evaluates correctly in the SELECT list. It is only
  the **inline** form that fails.
- **Root cause:** the design is lifter-first — `ExpressionLifter` hoists window
  functions into a CTE column, then `QualifyToWhereTransformer` rewrites QUALIFY
  into a WHERE against that column. But the lifter only walks the **SELECT
  list**, so a window function written inline in QUALIFY is never hoisted and
  reaches the WHERE evaluator as a raw `WindowFunction`. The fix site is
  `expression_lifter`, not `qualify_to_where_transformer`.
- **Decision:** **Fix** via the [R2](ENGINE_REFACTORING.md) migration of
  `expression_lifter` (35 patterns, currently hand-rolled with a catch-all) —
  extending it to lift from the QUALIFY clause as well as the SELECT list. This
  is the R3 pattern again: the clause the transformer doesn't visit fails
  silently or loudly depending only on luck.
- **Not closed by the [P37](#p37) fix, and no longer its sibling.** The two were
  filed as one piece of work on the belief that the lifter skipped `WHERE` and
  `QUALIFY` alike. It does not skip `WHERE` — see P37 — so that fix went into
  the WHERE evaluator and left this untouched; inline `QUALIFY` still errors
  exactly as recorded above. What P15 actually needs is the *opposite* of what
  P37 needed: `QualifyToWhereTransformer` currently runs **after**
  `ExpressionLifter` (`src/query_plan/mod.rs`), on the reasoning that windows
  should already be lifted by the time QUALIFY is rewritten. For the alias form
  (`QUALIFY rn <= 3`) that holds. For the inline form it is backwards — rewrite
  QUALIFY to WHERE *first* and the WHERE lifting path, which works, picks it up
  for free. **Check the alias form against the swap before taking it**: the
  ordering was chosen for that case, and `WhereAliasExpander` runs after both.
- **Do not fix this in the WHERE evaluator (learned 2026-09-13).** During the
  [P46](#p46) fix, operands briefly resolved through the `ArithmeticEvaluator`,
  which *can* compute a window — and `qualify_row_number` went AGREE. That is a
  trap: the window is then computed over the rows the WHERE is still filtering,
  so a QUALIFY combined with a WHERE ranks the unfiltered table (1 row where
  DuckDB returns 3). The evaluator now refuses a raw window operand, and
  `09_window.toml :: qualify_inline_with_where` (GAP) will turn DIFFER if anyone
  takes that route again. The error message moved with it; the fix site did not.

### P16 — `ORDER BY <ordinal>` is silently ignored
- **Status:** 🟢 FIXED 2026-08-31 — 134 → 139 AGREE (+2 fixed, +3 new coverage,
  +1 new BOTH_ERR)
- **Corpus:** `08_ordering.toml :: order_by_ordinal`, `order_by_ordinal_desc`
  (were DIFFER, now AGREE). Added with the fix: `order_by_ordinal_star`,
  `order_by_ordinal_group_by`,
  `order_by_ordinal_expression_is_not_positional` (AGREE) and
  `order_by_ordinal_out_of_range` (BOTH_ERR).
- **Observed:** `ORDER BY 2` and `ORDER BY 2 DESC` return rows in **natural
  insertion order** — no sorting is applied at all, and no error is raised. The
  integer is evaluated as a constant expression, so every row compares equal.
- **Distinct from P13.** Nothing is dropped here; `ORDER BY 2` parses fine. The
  defect is that a positional reference is treated as a literal instead of being
  resolved to the 2nd select-list item.
- **Not implementation-defined.** Unlike P17 below, ordinals are standard SQL and
  every major engine resolves them. This is unambiguously a bug.
- **Decision:** **Fix.** Resolve an integer literal in `ORDER BY` to the
  corresponding select-list item (1-based), and error on out-of-range. Both
  corpus cases are needed: a fix that resolves the ordinal but drops `ASC`/`DESC`
  would still pass the first one.
- **Note:** this also silently corrupted an earlier probe of mine —
  `ORDER BY 2 DESC LIMIT 3` returned three rows, so it *looked* fine, but they
  were the first three in file order rather than the top three. Row count is not
  evidence of correct ordering.

#### As built (2026-08-31)

The root cause was not in the sort at all, and not where the entry above guessed
("the integer is evaluated as a constant expression"). It is close, but the
mechanism matters for where the fix goes:
`OrderByAliasTransformer::promote_hidden_order_by_columns` exists to keep an
ORDER BY key alive through projection, and it promotes **anything that is not a
visible column** into a hidden SELECT item. `NumberLiteral("2")` is not a
column, so it was promoted as a hidden column *whose value is the constant 2* —
after which the engine sorted, correctly, on a column where every row compares
equal. Nothing was ignored; the wrong thing was sorted on.

**The ordinal is resolved during execution, not in the transformer.** The
transformer knows the select list but not the *output* columns, and the two
differ in exactly the cases that matter: `SELECT *` is still unexpanded there,
and GROUP BY has not run. `apply_multi_order_by_with_context` in
`query_engine.rs` sees the projected view and resolves all three shapes with one
rule, so the transformer's only job is to stop promoting numeric literals.

Rules pinned against DuckDB before implementing, rather than assumed:

| Query | Behaviour |
|---|---|
| `ORDER BY 2` | 2nd output column — under an explicit select list, `SELECT *`, or after GROUP BY |
| `ORDER BY 1+1` | **not** an ordinal: an ordinary constant expression, sorts nothing |
| `ORDER BY 0`, `ORDER BY -1`, `ORDER BY 3` (of 2) | error, `should be between 1 and N` |
| `ORDER BY 1.5` | error — DuckDB: *"ORDER BY non-integer literal has no effect"* |

The last row is why the transformer skips **every** numeric literal and not just
integer-valued ones: leaving `1.5` to be promoted would have kept it a silent
no-op, and only the engine knows the valid range to report. That is the P13
principle — a refusal beats a different query that succeeds.

**Hidden columns are excluded from the ordinal range.** Columns promoted for
ORDER BY visibility (and HAVING's `__hidden_agg_` columns) are appended *after*
the real output, so `SELECT a, b FROM t ORDER BY c, 3` must error rather than
resolve to `__hidden_orderby_1`. Pinned by
`test_order_by_ordinal_ignores_promoted_hidden_columns`.

**A note on picking the corpus cases.** Two cases would have been enough to turn
the entry green, and would have left the two most valuable shapes untested: the
defect is about *output* columns, so every construct that changes what the
output columns are is a separate risk. `SELECT *` and GROUP BY were added for
that reason, and `order_by_ordinal_group_by` is the one that matters most in
practice — "top N by total" is where silently returning group order is most
likely to be believed.

### P17 — Default NULL placement differs on `ASC`
- **Status:** 🟢 FIXED 2026-09-05, in one slice with [P13](#p13) stage 2 — same
  comparators, and the decision on both was taken in the same sitting
  (2026-08-02). Parity 141 → **152 AGREE**; eleven cases closed at once.
- **Corpus:** `08_ordering.toml :: order_by_null_default_asc_numeric`,
  `order_by_null_default_asc_string` (were DIFFER, now AGREE);
  `order_by_null_default_desc` (AGREE throughout). Second site:
  `09_window.toml :: win_first_value_unfiltered` (was DIFFER, now AGREE).
- **What proved the default actually moved:** the two ASC `DIFFER` cases flipped
  to AGREE. Note `order_by_null_default_desc` could not help — it AGREEd before
  for the wrong reason and still AGREEs, now for the right one. The
  explicit-clause case `order_by_nulls_last_asc_numeric` (added 2026-09-04, see
  P13) pins the new default and the explicit form converging on one answer.
- **Two sites, and they disagree with each other.** Added 2026-08-02 while
  fixing P21. Besides the main `ORDER BY` path, a window's *internal* `ORDER BY`
  sorts in `window_context.rs::sort_rows` — and it places NULLs **first on
  DESC**, the opposite of the outer `ORDER BY`, which places them last
  (`order_by_null_default_desc` AGREEs). So `FIRST_VALUE(score) OVER (ORDER BY
  score DESC)` over a partition of `(50, 50, NULL)` returns NULL where DuckDB
  returns 50. The fix has to reach both comparators, and the internal
  inconsistency is worth closing regardless of which rule wins.
- **Observed:** the two engines follow different rules, which happen to coincide
  on `DESC` and diverge on `ASC`:

  | | sql-cli | DuckDB |
  |---|---|---|
  | rule | NULL sorts as the **minimum value** | **NULLS LAST**, always |
  | `ORDER BY score` (ASC) | NULLs **first** | NULLs **last** |
  | `ORDER BY score DESC` | NULLs last | NULLs last |

- **Standard SQL leaves this implementation-defined**, and the major engines
  genuinely disagree: SQLite and MySQL treat NULL as smallest (our behaviour),
  PostgreSQL treats it as largest, DuckDB pins NULLS LAST in both directions.
  So this is a **choice to record**, not a defect to correct.
- **Options:**
  1. **Match DuckDB** (NULLS LAST always) — consistent with our reference engine
     and the least surprising to explain, but changes existing behaviour.
  2. **Keep NULL-as-minimum** and record as ⚪ WON'T FIX with this rationale.
  3. Either of the above **plus** implementing `NULLS FIRST` / `NULLS LAST`
     (see P13 stage 2), after which the default matters much less because users
     can be explicit.
- **Decision (2026-08-02): option 3, with option 1 as the default.** Where the
  standard leaves a choice open, we follow the reference engine — that is the
  whole point of having one, and it keeps "broad-brush parity" a single rule
  rather than a series of case-by-case judgements. Concretely:
  1. Change the default comparator so NULLs sort **last in both directions**.
  2. Implement explicit `NULLS FIRST` / `NULLS LAST` (P13 stage 2), after which
     the default matters much less because users can override it.
  This is a user-visible behaviour change on `ORDER BY <col>` over NULL-bearing
  data; called out in `CHANGELOG.md` under `[Unreleased]`. Note that file had
  gone stale (newest entry 1.69.1 against a 1.83.5 `Cargo.toml`) and no earlier
  parity fix was logged in it — an `[Unreleased]` section was opened rather than
  inventing a version number.
- **Note:** `order_by_null_default_desc` AGREEs *for the wrong reason* — the two
  different rules coincide there. It is kept as a case precisely to document
  that.
- **Fix, as built (2026-09-05).** One comparator now serves every `ORDER BY` in
  the engine: `datavalue_compare::compare_for_order_by(a, b, ascending,
  nulls_first)`. Both call sites — `DataView::apply_multi_sort` and
  `window_context::compare_by_sort_cols` — delegate to it, which is what
  actually stops the two from drifting apart again; the corpus cases only prove
  it for one shape each. Three things worth recording:
  1. **NULL placement is applied *before* direction and is never reversed by
     it.** `NULLS LAST` means last in the output whichever way the values sort.
     A comparator that reversed the NULL arm along with the values would pass
     every ASC case and fail the DESC ones, so both directions are asserted.
  2. **The window site was worse than "a different rule".** It compared
     `DataValue`s through their *derived* `PartialOrd`, which orders by variant
     index — and `Null` is the last variant, so NULL sorted as the **maximum**,
     then got reversed by DESC into first place. The same derived ordering also
     compared cross-type values by variant rather than by value, so
     `Integer(100)` sorted below `Float(1.0)` in a window's internal sort.
     Routing this site through the shared comparator fixed that too; it has its
     own regression test.
  3. **`compare_datavalues` was deliberately left alone.** It still sorts NULL
     as the minimum, because it is shared with aggregates, `MIN`/`MAX` and TUI
     column sorting, where that is not the same question. The `ORDER BY` rule
     lives in one wrapper rather than in the general-purpose comparator.
- **A third comparator exists and was *not* changed:**
  `csv_datasource.rs::sort_results` sorts `serde_json::Value`s and places NULLs
  first. It is unreachable — it hangs off `CsvApiClient`, which `buffer.rs`
  keeps only "for API compatibility" and never calls, and the `DataSourceAdapter`
  that would reach it has no callers either. Left as-is rather than fixed
  blind; noted here so that whoever revives that path knows it needs the same
  rule. Reviving it without this is a silent divergence, not a compile error.

### P18 — `= NULL` matches NULL rows instead of yielding UNKNOWN
- **Status:** 🟢 FIXED 2026-08-22, with P19 — branch
  `fix/p18-p19-three-valued-logic`. Parity 125 → **129 AGREE**; four cases
  closed at once (`where_equals_null`, `where_not_in_excludes_null`,
  `in_list_with_null_literal`, `in_subquery_then_and`).
- **Delivered in three slices** ([R10](ENGINE_REFACTORING.md#r10)), only the
  last of which changed any result: the `Trilean` type and its truth tables
  (1a), the evaluator converted to `Result<Trilean>` with one collapse point
  (1b), then UNKNOWN produced at the leaves (1c). The first two were provable
  no-ops and shipped separately, so the review of the semantics change was a
  ~40-line diff rather than one buried in 200 lines of signature churn.
- **Corpus:** `10_aggregate_nulls.toml :: where_equals_null` (DIFFER).
  Baseline: `where_is_null` (AGREE).
  Also `02_where.toml :: in_list_with_null_literal`, `in_subquery_then_and` (DIFFER).
- **Observed:** `WHERE score = NULL` returns the four NULL-score rows. It is
  being treated as `IS NULL`. Under SQL three-valued logic `x = NULL` evaluates
  to UNKNOWN for **every** row — including rows where `x` is itself NULL — so
  the correct result is **zero rows**.
- **Decision:** **Fix.** `IS NULL` already works and is the only correct way to
  match a NULL, so no capability is lost by making `= NULL` never match.
- **Why it matters:** this is the direction that produces *extra* rows. A
  `WHERE col = <parameter>` that receives a NULL parameter silently returns the
  NULL rows instead of nothing — a wrong answer in the more dangerous direction.
- **It also reaches `IN`, found 2026-08-08 while fixing P29/P30.** `IN` is built
  on the same equality, so a NULL *in the list* matches every NULL row:
  `score IN (50, NULL)` returns ids 1,2,3,10,11,12 where DuckDB returns 1,2.
  This bites hardest in the subquery form, where the NULL is not visible in the
  query text at all — `in_subquery_then_and`'s subquery yields a NULL among its
  scores and the case DIFFERs by exactly that one row. The parse error fixed in
  P29 had been hiding it.
  The discriminating pair is `where_in_with_null_col` (AGREE): a NULL *column*
  value against a list with no NULL in it is excluded correctly. The variable
  that matters is a NULL in the list, not a NULL in the column.
- **Scope note for the fix:** P19 already says to audit `IN`/`NOT IN`/`BETWEEN`/
  `LIKE` together rather than patching one operator. This confirms it — the same
  root equality is reached through at least three surfaces.

### P19 — `NOT IN` does not exclude NULLs
- **Status:** 🟢 FIXED 2026-08-22, with P18 — one change closed both, as
  predicted: they are the same missing propagation reached through different
  operators.
- **Corpus:** `10_aggregate_nulls.toml :: where_not_in_excludes_null` (DIFFER).
  Baselines: `where_not_equal_excludes_null`, `where_in_with_null_col` (AGREE).
- **Observed:** `WHERE score NOT IN (50, 70)` returns 8 rows including the
  NULL-score rows; DuckDB returns 4. `NULL NOT IN (50, 70)` is UNKNOWN, not
  TRUE, so those rows must not pass.
- **Internally inconsistent, which is what makes it a bug.** The equivalent
  `WHERE score <> 50` already excludes NULLs correctly (pinned as a baseline).
  So we are not applying a considered "NULLs are comparable" rule — one operator
  propagates NULL and another does not.
- **Decision:** **Fix**, alongside P18 — both are the same missing
  three-valued-logic propagation, reached through different operators. Worth
  auditing `IN`, `NOT IN`, `BETWEEN`, `NOT BETWEEN` and `LIKE` together rather
  than patching the one operator the corpus happened to catch.

### P20 — `||` treats NULL as an empty string
- **Status:** 🔴 OPEN — **decision made 2026-08-02: propagate NULL through `||`,
  matching the reference engine.** Implementation pending.
- **Corpus:** `10_aggregate_nulls.toml :: null_concat` (DIFFER).
  Baseline: `null_arithmetic` (AGREE).
- **Observed:** `team || '-' || label` on a row where `label` is NULL gives
  `'alpha-'`; DuckDB gives `NULL`. Standard SQL propagates NULL through
  concatenation.
- **Arguably deliberate.** Oracle takes our view (NULL concatenates as empty),
  and "coercion-first" is an explicit design stance
  ([FEATURE_ROADMAP_2026_Q2.md](FEATURE_ROADMAP_2026_Q2.md)), so treating a
  missing string as empty is defensible for a data-exploration tool.
- **But note the inconsistency:** `score + 1` correctly yields NULL
  (`null_arithmetic` AGREEs). So arithmetic propagates NULL and concatenation
  does not. Whichever way this is decided, the two should agree on a principle.
- **Decision (2026-08-02): propagate NULL through `||`.** Follows the rule above
  — the standard is clear here and the reference engine agrees with it — and it
  removes the internal inconsistency, which was the harder thing to defend: a
  user cannot reasonably be told that `+` propagates NULL but `||` does not.
- **Watch for the coercion-first tension.** Empty-string coercion is presumably
  *convenient* when eyeballing concatenated columns over messy data, which is
  our core use case. If that turns out to matter in practice, the right answer
  is a `CONCAT()` function with the coercing behaviour — an explicit opt-in —
  rather than overloading `||`. Not needed until someone asks.
- **User-visible change:** any query concatenating a nullable column starts
  returning NULL rather than a partial string. Changelog it when it lands.

### P21 — Window functions are evaluated *before* the `WHERE` clause
- **Status:** 🟢 FIXED (2026-08-02)
- **Corpus:** `09_window.toml :: win_count_over_filtered`,
  `win_row_number_filtered`, `win_in_derived_table_filtered` (all now AGREE;
  `expect` dropped). Control: `win_partition_null_key` (AGREE throughout).
- **Observed:** with a `WHERE` clause present, window functions see the
  **unfiltered** row set. `COUNT(*) OVER (PARTITION BY team)` under
  `WHERE score IS NOT NULL` reports partition sizes alpha=3, gamma=2; the
  filtered sizes are alpha=2, gamma=1. `ROW_NUMBER` shows the same thing as
  rank slots consumed by rows that were filtered out.
- **Proved by the control:** the *identical* query without the `WHERE` AGREEs
  exactly with DuckDB, including the NULL partition. So partitioning, ordering
  and the functions themselves are correct — the defect is purely the position
  of window evaluation in the pipeline.
- **Correct semantics:** SQL evaluates window functions **after** `FROM`/`WHERE`/
  `GROUP BY`/`HAVING` and before `SELECT`-list projection, `ORDER BY` and
  `LIMIT`. Filtering must therefore happen first.
- **Scope:** affects *every* window query that also filters — which is most real
  ones. Silent in all cases.
- **A near miss worth recording:** `win_sum_partition_ordered` AGREEs under the
  same `WHERE`, purely because the filtered-out rows carry NULL scores that `SUM`
  ignores anyway. `COUNT(*)` is what makes this visible. A tier built only from
  `SUM` windows would have concluded windows were fine.
- **Root cause — the filter was plumbed but discarded.** Two halves, both needed:
  1. `arithmetic_evaluator.rs::get_or_create_window_context` matched on
     `self.visible_rows` and then **threw the result away** — both arms of the
     `if let` built the same unfiltered `DataView`, with a comment conceding
     "in production we'd need proper filtering". The binding was even named
     `_visible_rows`, so nothing warned.
  2. `query_engine.rs::apply_select_items` — the path where windows are actually
     evaluated — never called `.with_visible_rows(...)` at all, so
     `self.visible_rows` was `None` and even the dead branch was unreachable.

  The neighbouring aggregate paths in the same file *do* honour `visible_rows`
  (four call sites), which is why filtered aggregates were correct all along and
  only windows were wrong.
- **Fix:** pass the view's visible rows into the evaluator on the select-items
  path, and build the window `DataView` with `DataView::with_rows(...)`. The
  indices are source-table indices at every step — what `with_rows` expects and
  what `WindowContext::get_visible_rows()` reads back — so the whole path stays
  in one index space and no translation was needed.
- **One fix covered both code paths.** The batch and non-batch window evaluators
  share `get_or_create_window_context`, which is also why the batch-vs-fallback
  check had found them consistent: they were equally wrong.
- **Regression test:** `tests/window_after_where_tests.rs` — env-free, runs in
  plain `cargo test` (the corpus needs DuckDB and only runs in the Parity job).
  Verified to fail without the fix: the three bug-catching tests fail, while the
  two controls — the unfiltered case and the `SUM` near-miss — pass either way.
- **The bug was live in four shipped examples, and their expectations had
  captured it.** Fixing P21 broke `boe_rate_history`, `generators`,
  `window_functions` and `window_functions_formal` — every difference in a
  window column under a `WHERE`. Each was checked against DuckDB before
  re-capturing rather than re-captured on faith. The clearest proof:
  `window_functions` had `ROW_NUMBER` values of **3 and 4 in a two-row
  partition** (`WHERE month = '2024-03'` leaves exactly two rows per region), an
  arithmetically impossible result that had been sitting in an expectation file.
  `boe_rate_history` had `LAG(rate)` returning the rate from *before* the
  filtered era on that era's first row, where the correct answer is NULL.
- **Worth remembering about the examples suite:** FORMAL expectations are
  captured from our own output, so they lock in whatever the engine did that
  day — bugs included. They detect *change*, they do not establish
  *correctness*; the parity corpus is what does that. When capturing an
  expectation for anything involving window functions, NULLs or ordering, spot-
  check it against the reference engine first.

### P22 — Unimplemented window functions return NULL instead of erroring
- **Status:** ✅ FIXED 2026-12-25 — four cases DIFFER → AGREE, and an unknown
  window function is now an error. The silence itself was [P65](#p65).
- **Corpus:** `09_window.toml :: win_nth_value`, `win_ntile`, `win_percent_rank`,
  `win_cume_dist` (all DIFFER).
- **Observed:** `NTH_VALUE`, `NTILE`, `PERCENT_RANK` and `CUME_DIST` return
  **NULL for every row**, including over partitions containing no NULLs at all.
  No error, no warning.
- **Correction — `FIRST_VALUE` was never part of this.** It was originally filed
  here on the evidence that it returned NULL for every row. That was a
  misdiagnosis: FIRST_VALUE is fully implemented, and the NULLs were **P21**.
  The unfiltered partition still contained the NULL-score row, and the window's
  internal ORDER BY sorted that NULL to the front, so FIRST_VALUE faithfully
  returned it. Fixing P21 fixed the case with no work on FIRST_VALUE at all, and
  it now returns `90` over a NULL-free ordering. `win_first_value` is retained
  as an AGREE baseline. The residue is a genuinely separate defect, now filed
  under P17 as a second site — see `win_first_value_unfiltered`.
- **Lesson:** "returns NULL for everything" is not by itself evidence that a
  function is unimplemented. The distinguishing probe is whether it also returns
  NULL over data containing no NULLs, which is what separated the four real ones
  from the false positive.
- **Not a whole missing family:** `FIRST_VALUE`, `LAST_VALUE`, `LAG`, `LEAD`,
  `ROW_NUMBER`, `RANK`, `DENSE_RANK` and the aggregate-OVER forms all work and
  are pinned as baselines.
- **Decision:** **Fix in two steps, and do the second first if the first is
  slow.** (1) Implement the five functions. (2) Independently, make an
  unrecognised window function a **hard error** rather than a NULL column — the
  silence is worse than the absence, because a NULL column reads as "no data"
  rather than "unsupported".
- **Related:** same class as P13 — unsupported input degrading into a plausible
  wrong answer instead of a refusal.
- **Fix:** all four are in the window function registry
  (`src/sql/window_functions/navigation.rs`), the ranks read from the
  partition's existing peer groups.

### P23 — `LAG`/`LEAD` ignore the third (default) argument
- **Status:** ✅ FIXED 2026-12-25 — DIFFER → AGREE.
- **Corpus:** `09_window.toml :: win_lag_offset_default` (DIFFER).
  Baselines: `win_lag`, `win_lead` (AGREE).
- **Observed:** `LAG(score, 2, -1)` honours the offset — the 1-arg form is
  already correct — but drops the default, so rows past the partition edge come
  back NULL instead of `-1`.
- **Decision:** **Fix.** Small and self-contained: thread the third argument
  through as the out-of-range fallback.
- **Fix:** three implementations (row-wise, batch LAG, batch LEAD) became one
  registry function that both paths call. The default applies only when the
  target row is outside the partition, and is evaluated per row, so
  `LAG(v, 1, v)` works. The first argument may now be an expression.
- **Example re-captured:** `window_functions_formal` asked for
  `LAG(sales, 2, -999)` and its expectation recorded `null`.

### P24 — A `RANGE` frame is treated as `ROWS`
- **Status:** 🟢 FIXED 2026-08-30 — 129 → 133 AGREE (+2 fixed, +2 new coverage)
- **Corpus:** `09_window.toml :: win_range_frame_with_ties`,
  `win_default_frame_ordered` (both now AGREE; `expect` dropped). New cases:
  `win_range_frame_peer_start`, `win_range_frame_partitioned_ties` (AGREE),
  `win_range_numeric_offset` (GAP — see [P33](#p33)). Baselines: the three
  explicit `ROWS` frame cases, all still AGREE.
- **Observed:** with ties in the ORDER BY key, `RANGE BETWEEN UNBOUNDED
  PRECEDING AND CURRENT ROW` must include **all peer rows** at the current
  value. At `score = 50` (two peers) DuckDB returns 160; we returned 110 — one
  peer only, i.e. ROWS behaviour.
- **The damaging half is the default frame.** With an `ORDER BY` in the window
  and no explicit frame, the SQL default is `RANGE UNBOUNDED PRECEDING AND
  CURRENT ROW`. `SUM(x) OVER (ORDER BY y)` is a far more common way to write a
  running total than any explicit frame, and it was silently wrong wherever `y`
  had duplicates. Explicit `ROWS` frames were unaffected and already correct.
- **Only detectable because the fixture has ties** — on distinct keys ROWS and
  RANGE coincide, which is why this survived until `null_edges.csv` existed.
- **Decision:** **Fix.** Implement peer-group semantics for `RANGE`, and make
  the no-frame-with-ORDER-BY default resolve to `RANGE` rather than `ROWS`.

**How it was fixed.** Both halves turned out to be one defect. The parser
*already* synthesised the correct default frame — `recursive_parser.rs` has
emitted `RANGE UNBOUNDED PRECEDING .. CURRENT ROW` for an ORDER BY without an
explicit frame since before this entry was filed. The whole divergence lived in
`window_context.rs::get_frame_rows`, whose `FrameUnit::Range` arm carried the
comment *"not yet fully implemented — for now, treat like ROWS"* and duplicated
the ROWS arm verbatim. So the second half of the decision above needed no work,
and fixing the first half closed both corpus cases at once.

`OrderedPartition` now carries `peer_bounds`, computed in one linear pass over
the already-sorted rows, so a partition of all-equal keys costs no more than one
of all-distinct keys. `CURRENT ROW` resolves to the **first** row of the peer
group as a start bound and the **last** as an end bound — the asymmetry is the
entire mechanism, and `win_range_frame_peer_start` exists because the two
original cases only exercised the end bound.

Sorting and peer detection must agree exactly or frames land mid-group, so both
now route through one `compare_by_sort_cols`; peers are precisely the rows it
calls `Equal`. A pleasant consequence: with no `ORDER BY` every row is a peer of
every other, so a bare `RANGE` frame spans the partition, which is what the
standard specifies, without a special case.

**A captured expectation had frozen the bug — the third instance of this
pattern.** `examples/expectations/window_functions.json` stored `LAST_VALUE(x)
OVER (PARTITION BY region ORDER BY month)` returning each row's *own* amount,
which is the ROWS answer; the fix broke that "passing" test. DuckDB agrees with
the new output on all 24 rows, so the capture was wrong, not the fix, and it was
re-captured. The suite's other 22 failures are pre-existing smoke-test noise —
missing fixtures and unreachable URLs — and only FORMAL mismatches fail the job.

This is the same shape as the P29/P30 note above ("two had *passing* [unit tests]
asserting the broken behaviour"), and worth stating as a rule: **when a fix
breaks a golden/captured test, establish which side is right against the
reference engine before touching either.** Re-capturing is the correct move only
once the reference has confirmed the new output; done reflexively it would have
silently re-frozen the defect. Both `examples/window_functions.sql`'s comment and
a new corpus case (`win_last_value_default_frame`) now record the real semantics,
so the next person meets the rule rather than the artefact.

**A lesson worth generalising: the entry's own prescription was half stale.**
"Make the default resolve to RANGE" described a defect that had already been
fixed elsewhere, and following it literally would have meant editing a parser
that was already right. Re-read the *code* each entry points at before scoping
the work — a finding records what was true when it was filed, and the codebase
moves underneath it. This is the P28 lesson ("a finding inherits its probe's
blind spot") in a different key: there the write-up was too narrow, here it was
out of date.

### P33 — A `RANGE` frame with a numeric offset is rejected
- **Status:** 🔴 OPEN — hard error, deliberate, low urgency
- **Corpus:** `09_window.toml :: win_range_numeric_offset` (GAP).
- **Observed:** `RANGE BETWEEN 1 PRECEDING AND CURRENT ROW` → "RANGE frames with
  a numeric offset are not supported." DuckDB evaluates it.
- **Created by the [P24](#p24) fix, deliberately.** A numeric offset under RANGE
  is defined on ORDER BY *values* — "every row whose key is within 1 of mine" —
  not on positions, and needs single-key, numeric/temporal arithmetic that peer
  groups do not provide. Before P24 this form silently returned the ROWS answer.
  Rejecting it converts a silent wrong answer into a visible error, which is a
  strict improvement and the same trade the P13 stage-1 work made.
- **Decision:** **Fix eventually.** Self-contained and well-specified; wants the
  ORDER BY key restricted to one numeric or temporal column, then a value-window
  scan. Ranks below any silent finding, being a hard error.

### P25 — A window's `ORDER BY` accepts only a plain column
- **Status:** 🔴 OPEN
- **Corpus:** `09_window.toml :: win_order_by_expression` (GAP).
- **Observed:** `RANK() OVER (ORDER BY score * -1)` → "Window function ORDER BY
  ...". An expression inside the window's `ORDER BY` is rejected, though the
  *outer* `ORDER BY` handles expressions fine (`08_ordering.toml ::
  order_by_expression` AGREEs).
- **Decision:** **Fix** — a hard error, so no silent-wrong-answer urgency, but
  it is an arbitrary restriction that the outer clause does not share.
- **Note:** [R2](ENGINE_REFACTORING.md) records that `WindowSpec::order_by` is
  now descended into by the walk helpers, so the AST side is already reachable;
  this looks like an evaluator restriction rather than a traversal gap.

### P26 — A window function over an aggregate is rejected under `GROUP BY`
- **Status:** ✅ FIXED 2027-01-01
- **Corpus:** `09_window.toml :: win_over_aggregate_with_group_by`, `grouped_window_*`,
  `grouped_qualify_*`.
- **Observed:** `SELECT team, SUM(score) AS s, RANK() OVER (ORDER BY SUM(score)
  DESC) FROM ... GROUP BY team` → "Expression 'v' must appear in GROUP BY
  clause". The window alias is being subjected to the GROUP BY validity check,
  although window functions are evaluated *after* grouping and are not
  themselves grouped expressions.
- **Why it matters:** ranking groups by an aggregate is the standard "top N per
  group" shape. `CLAUDE.md` already documents a CTE workaround ("Window
  functions can't handle expressions directly. Use CTEs to pre-calculate"), so
  this restriction is known in practice but was never written down as a gap.
- **Fix:** such a query runs in two steps (`src/data/grouped_windows.rs`). The
  grouped step computes the keys and aggregates, and the rest of the query,
  QUALIFY included, then runs over the groups like any ungrouped query. Also
  closes [P87](#p87).
- **Left:** PARTITION BY takes only column names, grouped or not, so
  `PARTITION BY COUNT(*)` is a parse error. Name it in the SELECT list instead.
- **Decision (2026-08):** **Fix.** Exclude window-function outputs from the GROUP BY
  validity check; they belong to the post-aggregation stage. Note this is the
  same pipeline-position confusion as P21, approached from the other end — both
  come down to *when* windows are evaluated relative to the rest of the query.

### P29 — A boolean operator after `IN (...)` is not parsed
- **Status:** 🟢 FIXED 2026-08-08 — with [P30](#p30); they were one bug
- **Corpus:** `02_where.toml :: in_list_then_and` (AGREE), `in_subquery_then_and`
  (now DIFFER on [P18](#p18), see there).
- **Observed:** `WHERE score IN (50, 70) AND team = 'alpha'` does not parse the
  `AND ...`. Until P13 stage 1 the remainder was **silently discarded**, so the
  query returned 4 rows (the `IN` alone) instead of 2, with no error. Same for
  `OR`, and for the `IN (subquery)` form.
- **Specific to `IN`.** `AND` is fine everywhere else — plain comparisons,
  three-way chains, after `LIKE`, after `BETWEEN` — all verified. `NOT IN`
  followed by `AND` also parses. It is the `IN` predicate that fails to hand
  control back to the boolean-expression parser.
- **Found:** 2026-08-02, by P13 stage 1 rejecting what it had been swallowing.
  Surfaced through `tests/python_tests/test_subqueries.py`, whose two affected
  tests had been passing while the filter they were testing was ignored — one
  asserted only `count >= 0`, which is true whether or not the `AND` applies.
- **Decision:** **Fix**, with [P30](#p30) — the two are the same area and a fix
  should address both operand orders together.
- **Fixed 2026-08-08**, branch `fix/p29-p30-in-precedence`. See P30 below for the
  root cause; the "specific to `IN`" observation above was the clue that led to
  it, since `NOT IN` was already handled at the correct precedence level.

### P30 — `<cond> AND <col> IN (list)` returns zero rows
- **Status:** 🟢 FIXED 2026-08-08 — same root cause as [P29](#p29)
- **Corpus:** `02_where.toml :: and_then_in_list` (AGREE). Added with the fix:
  `in_list_then_or`, `or_then_in_list`, `in_list_between_two_conditions` (AGREE).
- **Regression test:** `tests/in_predicate_precedence_tests.rs` — six cases,
  four of which fail against the unfixed parser (verified by stashing the fix);
  the other two are controls that must pass either way.
- **Observed:** with the operands the other way round from P29 the query
  *parses* — and returns nothing:

  ```sql
  SELECT id, team, score FROM null_edges WHERE team = 'alpha' AND score IN (50, 70)
  --  ours: 0 rows        DuckDB: (1, alpha, 50), (2, alpha, 50)
  ```

- ~~**Distinct from P29.** That one is a parse gap; this is an *evaluation* bug.~~
  **Wrong — they are the same bug.** Recorded because the misdiagnosis is
  instructive: "it parses and returns wrong rows" was read as an evaluation
  fault, but a mis-parse can produce a perfectly well-formed AST that *means*
  something else. `--query-plan` settled it in one look and should have been the
  first move.
- **Root cause.** `IN` was applied at the top of `parse_expression`, *after* the
  whole OR/AND hierarchy had been parsed:

  ```rust
  let mut left = self.parse_logical_or()?;
  left = parse_in_operator(self, left)?;   // outside the hierarchy
  ```

  So `WHERE team = 'alpha' AND score IN (50, 70)` parsed as
  `InList { expr: (team = 'alpha' AND score), values: [50, 70] }` — "is this
  boolean one of 50 or 70?" — false for every row, hence zero rows. Reverse the
  operands and the same misplacement instead leaves `AND team = 'alpha'`
  unconsumed, which is P29. The operand order only decided whether the mis-parse
  surfaced as a wrong answer or as leftover tokens.
- **Fix.** Move the `IN` branch into `parse_comparison`, next to the `NOT IN`
  branch that was already there and already correct, and drop the top-level call.
  That `NOT IN` composed properly while `IN` did not was the diagnostic tell, and
  it meant the correct implementation was sitting forty lines above the defect.
- **Confirmed pre-existing**, reproduced from a clean build of `main`.
- **Decision:** **Fix**, with P29. Done.

### P31 — `--limit` returns zero rows for any query with a `SELECT` list
- **Status:** 🟢 FIXED (2026-08-16) — found by the [P28](#p28) sweep
- **Corpus:** none possible — `--limit` is a CLI flag, not SQL. Pinned by
  `tests/python_tests/test_temp_table_staging.py`.
- **Observed:**

  ```
  sql-cli data/null_edges.csv -q "SELECT id, score FROM null_edges" --limit 3 -o csv
  id,team,score,label,bonus,partner_id        <-- the source's columns
                                              <-- and no rows at all
  ```

  `SELECT *` was fine, which is exactly why this survived: the flag works on the
  shape people reach for when trying it out, and fails on every query that names
  its columns.
- **Root cause.** `non_interactive::limit_results` built the limited table from
  `dataview.source().columns` — **all** source columns — but filled it with
  `dataview.get_row(i)`, which returns only the **projected** values. Every row
  then failed the column-count check inside `add_row`, whose `Result` was
  discarded with `let _ =`. Hence zero rows under the wrong headers, reported as
  a successful query.
- **Fix.** Delete the hand-rolled copy loop and go through
  `materialize_view` like the other three consumers, over the view narrowed by a
  new `DataView::with_max_rows` — which takes the *tighter* of the SQL `LIMIT`
  and the CLI flag and leaves any `OFFSET` alone, preserving the old
  `row_count().min(limit)` intent.
- **Same root cause as P28, different symptom.** Both are "a `DataView` was
  turned back into a `DataTable` by reaching past the view". P28 kept the
  source's rows; this kept the source's columns. That is the argument for one
  materialization helper rather than a copy loop per call site — and it is what
  the P28 entry's "check whether any other consumer takes the same route" note
  was for. **The note worked; make that sweep routine.**

### P32 — `NOT LIKE` does not parse
- **Status:** ✅ FIXED 2026-12-25 — GAP → AGREE. `NOT BETWEEN` had the same gap and
  went with it.
- **Corpus:** `02_where.toml :: not_like_pattern` (GAP)
- **Observed:** `WHERE label NOT LIKE 'a%'` fails to parse with
  `Expected IN after NOT` — `NOT` accepts only `IN` after it. `NOT (x LIKE ..)`
  is the working spelling.
- **Found 2026-08-22 while verifying the P18/P19 fix against DuckDB**, and
  **pre-existing** — confirmed against `main`, unrelated to the three-valued
  logic work. Pinned rather than fixed in that change, per the standing rule
  that a divergence found while fixing something else gets its own entry.
- **Visible, so it ranks below any silent finding.** It is a parse error, not a
  wrong answer: nobody gets bad data from it.
- **The evaluator half is already done.** DuckDB returns ids 1,3,4,7,8,9 for the
  corpus query — note it *excludes* the NULL-label rows, which is the same
  UNKNOWN-under-`NOT` rule as P19. Our `LIKE` already returns UNKNOWN for a NULL
  operand as of the P18/P19 fix, so closing this is a parser change alone, and
  the corpus case doubles as proof that `NOT LIKE` inherits the NULL semantics
  rather than growing its own.
- **Fix:** parsed as `NOT (x LIKE y)`, so the NULL rule is inherited as
  predicted. `NOT LIKE` also works in a SELECT item.

### P34 — `ORDER BY "col.with.dot"` fails to resolve the column
- **Status:** 🟢 FIXED 2026-08-30
- **Observed:** with a CSV whose header carries dotted names (`data/countries.csv`
  has `name.common`, `name.official`, `translations.ara.common`, ...),

  ```
  SELECT "name.common", region FROM countries ORDER BY region, "name.common"
  ```

  failed with `Column 'name.common' not found. Did you mean 'name.common'?` —
  the error naming the column it had just refused to find. The same query
  without the quoted column in the ORDER BY worked, and the SELECT list
  resolved `"name.common"` correctly, which is what made it look like an
  ORDER BY *parsing* problem.
- **Not parsing.** The AST is right: the parser produces
  `ColumnRef { name: "name.common", quote_style: DoubleQuotes, table_prefix: None }`,
  and a genuinely qualified `countries.region` parses to
  `name: "region", table_prefix: Some("countries")`. The bug was in resolution.
  `apply_multi_order_by_with_context` treated *any* dot in the name as a
  qualifier and looked up only the part after the last dot (`common`), which
  does not exist. The "did you mean" suggestion was computed from the *full*
  name, hence the self-contradicting message.
- **Fix:** try the literal column name first, and fall back to
  qualifier-stripping only for an **unquoted** reference. A double-quoted
  identifier is one name, dots included — that is what the quotes are *for*.
  The fallback is kept for unquoted dotted names, which older parse paths can
  still produce.
- **Regression tests:** `tests/test_multi_column_order_by.rs` —
  `test_order_by_quoted_column_containing_dot` (the bug) and
  `test_order_by_table_qualified_column_still_resolves` (the fallback the fix
  must not break).
- **Note the shape.** `resolve_column_index` (`query_engine.rs:106`) is
  documented as *the* canonical resolver "used by all SQL clauses ... to ensure
  consistent alias resolution", and it already gets this case right — literal
  name first, dotted name as a qualified lookup second. ORDER BY never called
  it and hand-rolled a worse copy. The narrow fix above is deliberate:
  converging the ORDER BY path onto the shared resolver changes behaviour for
  unquoted dotted names (qualified-name match vs. suffix strip), so it belongs
  in [`ENGINE_REFACTORING.md`](ENGINE_REFACTORING.md), not in a bug fix.

### P35 — `#n` positional column references are not supported
- **Status:** 🔴 OPEN — **decision deliberately left open: this is a DuckDB
  extension, not standard SQL.** Argue it on usefulness or mark ⚪ WON'T FIX;
  the "follow the reference engine" default does *not* apply.
- **Corpus:** none yet — file the cases with the decision.
- **Observed:** `SELECT #1, #2, #5 FROM wrapped` returns `id, team, bonus` in
  DuckDB. We error with `Column '#1' not found. Did you mean 'id'?`
- **Raised 2026-08-31**, immediately after [P16](#p16), from the question "does
  DuckDB support `WITH wrapped AS (SELECT ...) SELECT 1, 2, 5 FROM wrapped`".
  The question has two readings and only one is a gap:

  | Written | DuckDB | sql-cli |
  |---|---|---|
  | `SELECT 1, 2, 5` | three **constants**, columns named `1`, `2`, `5` | three constants, columns named `expr_1..3` — see [P36](#p36) |
  | `SELECT #1, #2, #5` | 1st, 2nd, 5th **columns** | error |

  Worth stating plainly because it is a live trap: **`SELECT 1, 2, 5` is not
  positional in either engine**, and we already agree with DuckDB on its values.
- **`#n` is not uniform across clauses — verified, do not assume it is.** In
  `ORDER BY` it resolves against the **output** list, not the source:
  `SELECT #1, #3 FROM t ORDER BY #3` errors with *"ORDER term out of range —
  should be between 1 and 2"*. That is the same rule P16 just implemented for
  bare ordinals, which is the natural place to hang the implementation.
  Range errors: `#0` is a parser error ("needs to be >= 1"); `#7` of 6 is a
  binder error ("Positional reference 7 out of range (total 6 columns)").
- **Cheaper than it looks, and the `#tmp` collision is narrow.** `#1` already
  lexes as `Identifier("#1")` through the lexer's catch-all — the same route
  `;` took before P13 stage 1 — so **no lexer change is needed**; it arrives at
  column resolution as a name that happens to start with `#`. Temp tables are
  `#` + letters and positional refs are `#` + digits, so the two are separable,
  but `Token::Identifier(id) if id.starts_with('#')`
  (`recursive_parser.rs:1575`) and the six other `starts_with('#')` sites are
  the list to check before committing.
- **Why it might be worth doing anyway:** wrapping an awkward query in a CTE and
  taking columns by position is the workflow that hurts most on wide files with
  unwieldy headers — the same pain that produced [P34](#p34) on
  `data/countries.csv`. It is a *feature* argument, not a parity one, and should
  be recorded as such either way.

### P36 — Unaliased expression columns are named `expr_N`, not by their text
- **Status:** 🔴 OPEN — cosmetic but user-visible; **size the blast radius
  before starting**
- **Corpus:** none yet — needs a deliberately *unaliased* case; see below.
- **Observed:**

  | Query | DuckDB | sql-cli |
  |---|---|---|
  | `SELECT score*2, UPPER(team) FROM t` | `(score * 2)`, `upper(team)` | `expr_1`, `expr_2` |
  | `SELECT 1, 2, 5 FROM t` | `1`, `2`, `5` | `expr_1`, `expr_2`, `expr_3` |

- **Currently invisible to the corpus, by construction.** Tier convention is to
  alias computed columns so the comparison aligns — the harness even says so in
  its own diff output (`column mismatch ... (alias computed columns to align)`).
  So this cannot be pinned by adding a case to an existing tier; it needs a case
  written specifically *not* to alias, and a note saying why it breaks the
  convention.
- **The reason to check before fixing:** column names feed the TUI, the export
  paths and the **FORMAL example expectations**, which are captured from our own
  output. This changes no values anywhere and could still churn a lot of
  captured JSON — exactly the P21 pattern, but with none of the payoff of
  finding a bug. Measure the churn first, then decide whether the naming is
  worth it.

### P37 — A window function inline in `WHERE` silently returns zero rows
- **Status:** 🟢 FIXED 2026-09-05 — branch `fix/p37-bare-value-predicate`
- **Corpus:** `09_window.toml :: window_in_where_inline` (OURS_ONLY, before and
  after — see *Why the corpus cannot gate this* below).
- **Regression test:** `bare_value_predicate_tests` in
  `src/data/recursive_where_evaluator.rs` — six cases, on the general shape
  rather than the window that exposed it.
- **Observed:** `SELECT region, amount FROM international_sales WHERE
  ROW_NUMBER() OVER (PARTITION BY region ORDER BY amount DESC) <= 2` returned
  **0 rows** — header printed, success exit code, no error. The table has 20
  rows. DuckDB refuses the query outright: *"Binder Error: WHERE clause cannot
  contain window functions"*.
- **Why it is `OURS_ONLY` and not `GAP`:** we "succeed" where the reference
  errors, so the harness scores it as an extension. It is not one — it is an
  empty result standing in for an unimplemented feature, which is strictly worse
  than the reference's hard error. The bucket is right; the behaviour is not.
- **Found:** 2026-09-02, while triaging examples smoke-test failures.
  `examples/expander_rewriters.sql` advertises "expression lifter (window
  function in WHERE)" as a working transformation. Half of that query fails
  loudly ([P26](#p26)); this half failed silently, which is why it had never
  been noticed.

- **The root cause first recorded here was wrong, and the correction is the
  useful part of this entry.** The original diagnosis — carried over from
  [P15](#p15) — was that `ExpressionLifter` only walks the SELECT list, so an
  inline window in `WHERE` is never hoisted. It does walk `WHERE`, and it does
  hoist; `RUST_LOG=info` says so on the failing query itself:

  ```
  INFO sql_cli::query_plan::transformer_adapters: ExpressionLifter generated 1 CTE(s)
  ```

  The lifter rewrites `WHERE <window> <op> <val>` into a CTE that computes the
  whole comparison as a boolean column, leaving the outer query as
  `WHERE lifted_value`. Both halves of that were already correct. The rows
  vanished one step later, in `evaluate_expression`
  (`src/data/recursive_where_evaluator.rs`), whose catch-all arm read:

  ```rust
  _ => Ok(Trilean::False)  // Default to false for unsupported expressions
  ```

  A **bare value used as a predicate** — which is exactly what
  `WHERE lifted_value` is — fell into that arm and was FALSE for every row.

- **The defect was never window-specific.** Two probes taken before touching
  anything, both against the unmodified binary:

  | Query | Rows returned |
  |---|---|
  | `SELECT region FROM international_sales WHERE true` | **0** |
  | `WITH t AS (SELECT *, amount > 100 AS f FROM …) SELECT … FROM t WHERE f` | **0** |
  | `… WHERE f = true` (control) | correct |

  `WHERE true` returning nothing, on any table, is the whole bug in one line.
  The window function was a way of reaching it, not the thing that was broken —
  which is why the fix is in the WHERE evaluator and not in `expression_lifter`
  at all.

- **Fix:** the catch-all now evaluates the expression for its **value** and
  coerces that to a predicate, via a helper the file already had
  (`evaluate_expression_as_bool`, used for CASE branch results) and which was
  simply never wired to the top level. The two copies of the coercion table are
  now one function, `evaluate_value_as_predicate`. A raw `WindowFunction`
  reaching it **errors** rather than coercing — an unlifted window is a defect,
  not a value, and the P37 rule is that a loud failure beats a silent empty
  result. That satisfies both acceptable end states in the original decision:
  the lifted path gives end state 1, the unlifted path gives end state 2.
- **One deliberate behaviour change came with the unification:** a NULL-valued
  predicate now yields UNKNOWN rather than FALSE. The CASE path had answered
  FALSE. Under `WHERE` the two are indistinguishable — both drop the row — and
  they diverge only under `NOT`, which is precisely the [P18](#p18)/[P19](#p19)
  trap, so the two paths now agree on the answer P18/P19 settled.

- **Why the corpus cannot gate this, and what does instead.** The corpus case
  is `OURS_ONLY` *before and after*: DuckDB rejects a window function in `WHERE`
  either way, so `runner.py --check` stays green whether we return the right
  rows or none at all — and would stay green through a regression too. This is
  the first entry whose fix is structurally invisible to the harness. The
  regression protection is therefore a Rust module
  (`bare_value_predicate_tests`), asserting the general shape: `WHERE true`,
  `WHERE <bool column>`, NULL → UNKNOWN under `NOT`, composition with `AND`/`OR`,
  and a control that an unlifted window errors rather than filtering silently.
  Worth remembering when picking the next silent bug: *the corpus finds these,
  but it cannot always hold them down.*

- **Verification** (both binaries built and run side by side, since the fix
  touches an arm every `WHERE` in the engine passes through):

  | Check | Result |
  |---|---|
  | `cargo test --release` | 755 + 469 passed, 0 failed |
  | All 177 corpus cases, old vs new binary | byte-identical except `window_in_where_inline` itself (0 rows → the correct 7, matching the CTE-with-`rn` ground truth) |
  | All 153 `examples/*.sql`, old vs new | one meaningful change: `expander_rewriters.sql` goes `[]` → correct top-3-per-region, which is what that file has always claimed to demonstrate |
  | 33 formal expectation JSONs | zero churn |

  The examples sweep also turned up [P41](#p41) — unrelated to this fix, but it
  is what the remaining old-vs-new differences turned out to be.

- **[P15](#p15) is *not* closed by this.** Inline `QUALIFY` still errors
  identically; see that entry for why it needs the opposite change (transformer
  ordering) rather than the same one.
- **Related:** [P26](#p26) is the other half of the same example statement, and
  [P21](#p21) is the same "when are windows evaluated" confusion from a third
  angle.

### P38 — A scalar subquery in a CTE's `SELECT` list is never evaluated
- **Status:** ✅ FIXED 2027-01-01, by [P80](#p80): the engine now runs a CTE's
  subqueries on every path, not only the TUI's
- **Corpus:** `06_ctes_setops.toml :: scalar_subquery_in_cte_select_list` (AGREE).
  Controls: `scalar_subquery_in_select_arithmetic`,
  `plain_arithmetic_in_cte_select_list` (both AGREE).
- **Observed:** `WITH z AS (SELECT region, amount - (SELECT AVG(amount) FROM
  international_sales) AS d FROM international_sales) SELECT * FROM z` →
  *"Unsupported expression type for arithmetic evaluation: ScalarSubquery { … }"*.
- **Precisely located by the controls — narrower than it first looks.** The
  first diagnosis was "scalar subqueries don't work in arithmetic". That is
  wrong. Three probes:

  | Query shape | Result |
  |---|---|
  | Top-level `SELECT amount - (SELECT AVG(…)) AS d` | ✅ works |
  | Top-level `(a - (SELECT …)) / (SELECT …)` | ✅ works |
  | Same expression inside a **CTE body** | 🚫 error |
  | `SELECT (SELECT AVG(…)) AS a` inside a CTE body (no arithmetic at all) | 🚫 error |
  | `SELECT amount * 2` inside a CTE body | ✅ works |

  So neither scalar subqueries nor CTE arithmetic is broken in general. The CTE
  SELECT-list path routes items through an evaluator whose expression match has
  **no `ScalarSubquery` arm**, while the top-level path has one. The error text
  says "arithmetic evaluation" only because that is the evaluator it lands in;
  arithmetic is not the trigger.
- **Found:** 2026-09-02, in `examples/statistical_analysis.sql` — a z-score
  block computing `(x - (SELECT AVG(x))) / (SELECT STDDEV(x))` inside a CTE.
  It runs there again, as the end-to-end check.
- **Decision:** **Fix.** Two SELECT-list evaluation paths that disagree on which
  expression types they support is a shape problem, not just a missing arm —
  when picking this up, check against [`ENGINE_REFACTORING.md`](ENGINE_REFACTORING.md)
  whether the honest fix is to converge the two paths rather than add the arm
  twice. Adding the arm is the tactical fix if convergence is too large.

---

### P39 — Division by zero is a hard error, failing the whole statement
- **Status:** 🔴 OPEN — hard error, but with an amplifier: one degenerate row
  kills an otherwise valid result set
- **Corpus:** none yet — see *Pinning it* below.
- **Observed:** `divide_values` (`src/data/arithmetic_evaluator.rs:481-490`)
  tests the divisor for exact zero and returns `Err("Division by zero")`. The
  error propagates out of the row loop, so the **query returns no rows at all**
  rather than one bad cell.

  Found 2026-08-31 from a real example, not from the corpus:
  `examples/stock_analysis.sql` statement #7 (Example 6, rolling min/max) is

  ```sql
  (close - MIN(close) OVER (ORDER BY date ROWS 19 PRECEDING)) /
  (MAX(close) OVER (...) - MIN(close) OVER (...)) * 100
  ```

  On the first row of the filtered set the 20-row frame holds exactly one row,
  so `MAX == MIN` and the denominator is 0. The other 19 rows are fine; the
  statement fails anyway. That is the shape that makes this worth an entry —
  the *blast radius* is a whole query, and it scales with the row count, so a
  100k-row query is hostage to its single worst row.

- **DuckDB 1.5.5 (the pinned reference) does NOT return NULL for `/`.** Checked
  directly, because the assumption that it did is what prompted this entry:

  | Expression | DuckDB 1.5.5 | sql-cli |
  |---|---|---|
  | `1/0` | `inf` (typed `DOUBLE`) | error |
  | `-1/0` | `-inf` | error |
  | `0/0` | `nan` | error |
  | `1//0` (integer division) | `NULL` | n/a |
  | `10 % 0` | `NULL` | error (`Division by zero in MOD`) |

  So DuckDB splits the answer: **IEEE semantics for `/`** (it is float division,
  returning `DOUBLE`), **NULL for the integer operators `//` and `%`**. Note
  `1/0 IS NULL` is *false* there. Following the reference engine means
  reproducing that split, not a blanket NULL.

- **We already answer this question three different ways internally**, which is
  the real finding and should be settled as one decision rather than patched at
  the call site that hurts:

  | Site | Behaviour on divide-by-zero |
  |---|---|
  | `data/arithmetic_evaluator.rs:489` (`/`) | `Err("Division by zero")` |
  | `sql/functions/math.rs:223,277` (`MOD`, `QUOTIENT`) | `Err(...)` |
  | `sql/window_functions/mod.rs:734` | returns `DataValue::Null` |
  | `sql/functions/analytics.rs:237` (`PERCENT_CHANGE`) | pushes the string `"inf"` |

- **Open question for whoever picks this up: can we represent the result?**
  This is not just a matter of deleting the `is_zero` guard. `DataValue::Float`
  is an `f64` and holds `inf`/`nan` fine, but nothing downstream has been
  checked — comparison and sort ordering (`nan` is unordered), `RENDER_NUMBER`,
  the CSV/JSON writers, and the TUI. The harness's own `normalize.py` collapses
  numerics to rounded floats and treats `""` as NULL; `inf` through that path is
  unexamined. The neighbouring hard errors suggest the engine's standing habit
  is "IEEE special values are errors" — `SELECT SQRT(-1)` fails the same way —
  so this is a small semantic decision with a wide surface, and the surface is
  what to measure first.

- **Three defensible outcomes**, listed so the next session starts from the
  decision and not from scratch:
  1. **Follow DuckDB** — `/` yields `inf`/`-inf`/`nan`, `MOD`/`QUOTIENT` yield
     NULL. Maximum parity, largest surface (needs the representability audit).
  2. **NULL everywhere** — one rule, easy to explain, matches our coercion-first
     leaning and the window-function site that already does it. A deliberate
     divergence from the reference on `/`, so it belongs in *Deferred / won't
     fix* with a rationale if chosen.
  3. **Keep erroring, but per-row** — the value stays an error, yet one bad row
     no longer voids the statement. Addresses the amplifier without taking a
     position on semantics; likely the biggest engine change of the three.

  Whichever is chosen, apply it to all four sites above — the inconsistency is
  worse than any of the three answers.

- **Pinning it.** No corpus case yet: this was filed from an example, and the
  cases want writing against tier 03 (scalar `MOD`/`QUOTIENT`/`/` by a literal
  zero) *and* tier 09 (the degenerate-window shape above, which is the one that
  actually bit). They are deliberately not added blind — the expected bucket
  differs per case (`GAP` for the scalar `/`, since DuckDB returns a value and
  we error) and it should be recorded from a real harness run. The corpus
  environment did not build in the msys64 clone during this session (`pandas`
  has no wheel for this Python and fails to compile), so the run belongs in the
  session that takes the fix.

- **The example is parked, not fixed.** `examples/stock_analysis.sql` Example 6
  was marked `-- [SKIP]` in `2061168` so the smoke suite stays green. That is
  the right call and matches the convention `dc84409` set for P27/P13/P38 —
  keep the query in the tree as evidence rather than deleting it — but it means
  the divergence now has *no* live probe. **Un-skip it when this is closed.**
  Note the example also has a genuine bug of its own, independent of the engine
  decision: the 20-row frame is legitimately zero-width on the first row, so it
  wants a `NULLIF` on the denominator or a wider `WHERE`. Fixing the engine
  must not be mistaken for fixing the query.

---

### P40 — A table generator's arguments cannot reference columns, so there is no way to explode one row into many
- **Status:** 🔴 OPEN — hard error. **Piece 1 of 3 (the misleading message) is
  done, 2026-09-06**; pieces 2 and 3 remain
- **Corpus:** none yet — see *Pinning it*.
- **Observed:** `SPLIT` is a **table generator** (`sql/generators/string_generators.rs:12`),
  in the same family as `READ_JSON` / `RANGE`, so it can only appear in `FROM`.
  Every attempt to feed it a column fails:

  | Query | Result |
  |---|---|
  | `SELECT * FROM split('a/b/c','/')` | ✅ 3 rows, columns `value,index` |
  | `sql-cli p.csv -q "SELECT * FROM split(path,'/')"` | 🚫 *Column 'path' not found* — and `path` is a real column of `p` |
  | `WITH a AS (…) SELECT * FROM split(path,'/')` | 🚫 *Column 'path' not found* |
  | `WITH a AS (…) SELECT * FROM split(a.path,'/')` | 🚫 *Column 'a.path' not found. Table 'a' may not support qualified column names* |
  | `SELECT * FROM split((SELECT p FROM …),'/')` | 🚫 *Unsupported expression type for arithmetic evaluation: ScalarSubquery* |

- **The error message was actively misleading, and it misdirected the report
  that opened this entry — 🟢 FIXED 2026-09-06.** "Table 'a' may not support
  qualified column names" was the generic fallback, written out at *three* call
  sites. Read literally it points at CTE scoping and qualified-name resolution —
  and that is exactly the conclusion it produced ("maybe table doesn't support
  qualified columns"). Neither is involved.

  **It then cost a second afternoon, 2026-09-06**, on a query that had nothing to
  do with generators: `WITH a AS (…) SELECT SPLIT_PART(a.path,'_',1)` with no
  `FROM a`. That is simply an out-of-scope reference — DuckDB says *Referenced
  table "a" not found!* — but the message sent the reader looking at qualified-name
  support again. Two people-hours to one sentence of wrong explanation is the
  argument for taking messages seriously as a class.

  The worst of the three sites was the SELECT-list one: it branched on whether
  *any* column carried a `qualified_name` and, if none did, blamed qualification.
  For a single table or a CTE no column is qualified, so the heuristic fired on
  the common case and was wrong every time.

  Now one implementation, `data::column_resolution_error`, which separates the
  two failures that were sharing a message:

  | Situation | Message |
  |---|---|
  | prefix names nothing in scope | *Unknown table or alias 'a' in 'a.path'. The query selects from 'DUAL'. A CTE has to be named in a FROM clause before its columns can be referenced.* |
  | prefix in scope, no such column | *Column 'nope' not found in 'a'. Available columns: path, id* |

  The in-scope test is deliberately generous (table name, resolved alias, or any
  column's qualified-name prefix): a false "in scope" costs only a less pointed
  message, whereas a false "unknown table" would reintroduce the confident wrong
  explanation this replaced. Five unit tests, one of which asserts the old
  wording cannot return.

- **Root cause — two defects stacked, and only the second is a feature request:**
  1. **The args are evaluated against DUAL.** `statement_executor.rs:124-148`
     picks the source table from `from_source` / `from_table` only. There is no
     `from_function` case, so a generator query falls through to
     `Arc::new(DataTable::dual())`. `query_engine.rs:1300-1314` then builds an
     `ArithmeticEvaluator` on *that* table. DUAL has no columns, so **no** column
     reference can ever resolve there — the CTE is not consulted, and neither is
     the loaded CSV. That is a plain wiring bug, not a design limit.
  2. **Even with args resolved, `generate()` is called once**, at
     `dummy_row = 0`. Exploding a column into rows needs one invocation *per
     input row* with the results concatenated — a lateral/correlated table
     function. The engine has no such concept, and no `UNNEST`.

- **DuckDB 1.5.5 (the pinned reference), verified directly** — including the
  shape that was actually reported, which turns out to be invalid there too:

  | Query | DuckDB 1.5.5 |
  |---|---|
  | `SELECT path, unnest(str_split(path,'/')) FROM a` | ✅ 5 rows from 2 — the idiomatic form |
  | `SELECT * FROM a, unnest(str_split(a.path,'/')) u(part)` | ✅ lateral join |
  | `WITH a AS (…) SELECT * FROM unnest(str_split(a.path,'/'))` | 🚫 *Binder Error: Referenced table "a" not found!* |
  | `SELECT * FROM a, generate_series(1, a.n)` | ✅ correlated table function |
  | `SELECT * FROM split('a/b','/')` | 🚫 *Catalog Error: Table Function with name split does not exist* |

  Two things follow. **The reported query is not the one to make work** — `a` is
  not in its `FROM`, and DuckDB rejects it for that reason; the target shapes are
  rows 1 and 2. And **our `SPLIT` generator is an extension**, not a parity
  obligation: DuckDB's `str_split` is scalar and returns a list. Ours already
  emits `value,index`, i.e. `WITH ORDINALITY` for free, which is worth keeping.

- **What works today:** `SPLIT_PART(path,'/',n)` — scalar, resolves columns
  normally, fine for fixed positions.

- **A *bounded* explode also works today, and this entry undersold it
  (added 2026-09-12).** `CROSS JOIN` a table of slot numbers onto the rows and
  take one part per slot:

  ```sql
  WITH slots AS (SELECT value AS n FROM RANGE(1, 20)),
       c     AS (SELECT * FROM #countries)
  SELECT cca3, SPLIT_PART(borders, ',', n) AS neighbour
  FROM c
  CROSS JOIN slots
  WHERE borders <> '' AND SPLIT_PART(borders, ',', n) <> '';
  ```

  That turns 250 country rows into 649 border pairs. Nothing here needs a
  per-row generator call — the generator runs **once**, for the slot numbers,
  and the *scalar* `SPLIT_PART` does the per-row work, so it sidesteps both
  defects above rather than working around them. `examples/countries.sql` uses
  it twice (`borders`, then `languages`) and it is the form to reach for until
  piece 3 lands.

  Two costs, which are why this is a workaround and not the feature: the bound
  is hand-picked (20 slots for a real maximum of 16 — too few silently truncates,
  too many just costs a scan), and the source is scanned once per slot. But
  "there is no way to handle arbitrary-depth paths" overstated the gap: any
  depth you are willing to bound is reachable today.

- **Found:** 2026-09-04, from real use rather than the corpus — a TeamCity API
  response piped into `READ_JSON('-', …)`, wrapped in a CTE to extract an
  artifact path, then wanting that path split into its segments. The CTE and the
  qualified `a.path` reference both work in `SELECT`; only the generator
  argument fails.

- **Decision: fix, in three independently shippable pieces**, smallest first:
  1. ~~**The message.**~~ ✅ **Done 2026-09-06.** No semantics, no risk, and it
     was the part that wasted other people's time — twice, as it turned out.
     Note what it does *not* do: a generator argument that is not a constant
     still reports "unknown table or alias", which is accurate for the reported
     shape but will read oddly once piece 2 lands. Revisit the wording then.
  2. **Resolve generator arguments against the real source table and CTE
     context** instead of DUAL. Makes single-row and constant-expression
     arguments honest, and makes the remaining failure an accurate "this needs a
     lateral join" rather than a bogus "column not found".
  3. **Row-wise explode.** Prefer `UNNEST` in the `SELECT` list (reference row
     1) over lateral table functions in `FROM` (row 2): it is the idiomatic
     form, it is what people will reach for, and it avoids touching
     `TableSource` — which the `FROM` form cannot, see below.

- **Related — [R1](ENGINE_REFACTORING.md#r1) is the structural reason this is
  the way it is.** R1 already records that `TableSource` has *no table-function
  variant*, so `from_source` is set to `None` whenever `from_function` is
  populated and generators are stranded on the legacy path — which is precisely
  the path that has no source-table resolution. Piece 3-via-`FROM` needs the
  `TableSource` change R1 assessed as its own project (it drags in joins);
  piece 3-via-`UNNEST` does not. Piece 1 and piece 2 are independent of R1.
  The `ScalarSubquery` row in the first table is
  [R7](ENGINE_REFACTORING.md#r7) showing through, not a separate finding.

- **Pinning it.** No corpus case yet, deliberately — the useful cases are for
  the *target* shapes (`UNNEST` in a `SELECT` list; a lateral table function),
  both of which we do not parse, and the bucket should be recorded from a real
  harness run rather than guessed. They want a home in tier 03 (`03_functions.toml`)
  plus one in tier 06 (`06_ctes_setops.toml`) for the shape that was actually hit. Expect `GAP`.

### P41 — `MODE` picks a tie-break winner at random, run to run
- **Status:** 🟢 FIXED 2026-09-06 — branch `fix/p41-mode-tiebreak`. 177 → **181
  cases, 152 → 156 AGREE** (all four new, no bucket changes elsewhere)
- **Corpus:** `10_aggregate_nulls.toml :: mode_two_way_tie`,
  `mode_tie_first_seen_not_smallest`, `mode_all_null`, `mode_grouped` — all AGREE.
- **Regression tests:** `mode_tie_break_tests` in
  `src/sql/aggregate_functions/mod.rs` (the live path, driven through the
  registry) and in `src/sql/aggregates/mod.rs` (the shadowed one) — six cases each.
- **Observed:** `MODE` tallied into a `HashMap` and took the highest count with
  **no tie-break rule**. When two or more values tied, the winner was whichever
  the hash iteration surfaced last. Six runs of the *same binary*, same data:

  ```
  $ for i in 1 2 3 4 5 6; do sql-cli -q "WITH r AS (SELECT value % 2 AS pn
      FROM RANGE(1,50)) SELECT MODE(pn) FROM r" -o csv; done
  0  1  1  0  0  1
  ```

- **Found:** 2026-09-05, while verifying the [P37](#p37) fix. It surfaced as
  three `examples/*.sql` files differing between the pre-fix and post-fix
  binaries; the queries involved have no `WHERE` clause at all, which is what
  prompted checking the same binary twice instead of blaming the change.

- **The reference does specify a rule, and it is not the obvious one.** This
  entry originally proposed *smallest value wins* — total, cheap, and wrong.
  DuckDB breaks ties by **first occurrence in the input**
  (`extension/core_functions/aggregate/holistic/mode.cpp`, which tracks a
  `first_row` per distinct value and compares
  `count > best.count || (count == best.count && first_row < best.first_row)`).
  Probed directly to confirm: `(0,0,1,1)` → `0` but `(1,1,0,0)` → `1`;
  `('b','b','a','a')` → `'b'`; `(5,3,9,1)` → `5`, not `1`. Stable across runs
  including 1M-row parallel aggregation. NULLs ignored; all-NULL or empty → NULL,
  which we already matched.

  So the rule is **earliest-seen wins**, per
  [*follow the reference engine*](#where-the-standard-leaves-a-choice-open-follow-the-reference-engine).
  Worth stating the trade-off plainly: earliest-seen is deterministic *given a
  row order*, not a total order over values. That is weaker than "smallest wins"
  would have been, and it is what the reference does.

- **The filed location was the wrong one — a shadowed implementation.** This
  entry named `ModeState` in `src/sql/aggregates/mod.rs`. Fixing it there changed
  nothing: the repro was still `1 1 0 0 0 1 0 0` afterwards. There are **two**
  aggregate registries, and `ArithmeticEvaluator` checks the newer one *first*
  (`arithmetic_evaluator.rs:637`, `:769`), so the live `MODE` is
  `CollectorState`/`CollectorFunction::Mode` in
  `src/sql/aggregate_functions/mod.rs` — a completely separate tally, over
  `f64::to_bits` keys, with the same missing tie-break. Both are fixed here; the
  duplication itself is filed as [R12](ENGINE_REFACTORING.md#r12).

  This is the [P28](#p28) lesson recurring in a new form. There the write-up
  inherited its probe's blind spot; here it inherited a *grep's* — the struct
  named `ModeState` is not the code that runs `MODE`. **Confirm a fix site by
  changing it and watching the symptom move**, not by name.

- **Payoff, as predicted by the entry:** both blocked example files are now
  deterministic and have been promoted to FORMAL —
  `examples/expectations/stats_examples.json` and
  `statistical_analysis.json`, each verified stable over five consecutive runs.

- **Spun off:** [P42](#p42) (`MODE` is numeric-only, which is why the corpus
  cases here are all numeric — the string form is where the divergence is easiest
  to see and is exactly what we cannot yet express) and [P43](#p43) (`RANGE`
  endpoint semantics, found because the repro query above is a 25/25 tie for us
  and would not be for DuckDB).

---

### P42 — `MODE` rejects non-numeric values, and returns a float for integers
- **Status:** 🔴 OPEN — hard error, loudly signposted
- **Corpus:** none yet. Deliberately: adding one means pinning a `GAP`, and the
  decision below should be taken first.
- **Observed:** `SELECT MODE(region) FROM international_sales` →
  *"MODE currently only supports numeric values"*
  (`aggregate_functions/mod.rs`, `CollectorState::accumulate`). DuckDB returns
  `'Europe'`. The live implementation collects into a `Vec<f64>`, so any
  non-numeric input is an error by construction, and the result is always
  `DataValue::Float` — `MODE` over an integer column returns `50.0`, not `50`.
- **Worse in the grouped form.** `SELECT region, MODE(product) FROM
  international_sales GROUP BY region` does not error — it returns one row per
  region with an **empty** `MODE` column. So the same defect is loud in one shape
  and silent in the other, which is the [R3](ENGINE_REFACTORING.md#r3) pattern.
- **Decision:** **Fix**, and note that the shadowed `ModeState` in
  `src/sql/aggregates/mod.rs` already does the right thing — it keys on a string
  rendering and returns the *original* `DataValue`, so it handles strings, dates
  and booleans and preserves type. The fix is most likely to make the live path
  do what the dead one already does, which makes this a natural companion to
  [R12](ENGINE_REFACTORING.md#r12) rather than an independent piece of work.
- **Why it matters beyond the error message:** MODE of a *category* is the common
  use ("most frequent product"), far more so than MODE of a measure. And it
  costs the corpus its best test: the discriminating tie-break case is much
  clearer on strings (`'delta'` vs `'alpha'`) than on the integer column
  `mode_tie_first_seen_not_smallest` had to fall back to.

---

### P43 — `RANGE(a, b)` is inclusive of `b`; DuckDB's is half-open
- **Status:** 🔴 OPEN — silent, and it changes row counts
- **Corpus:** none yet — `RANGE` appears nowhere in the corpus, which is how
  this went unnoticed.
- **Observed:** `SELECT COUNT(*), MIN(value), MAX(value) FROM RANGE(1,50)` gives
  us `50, 1, 50`. DuckDB's `range(1,50)` yields **49** rows, `1`–`49`: the stop
  bound is exclusive, matching Python's `range` and DuckDB's own documentation.
  `generate_series` is the inclusive spelling there.
- **Found:** 2026-09-06, while building the [P41](#p41) corpus cases. The P41
  repro relies on `RANGE(1,50)` being a perfect 25/25 even/odd split — true for
  us, false for the reference (25 odd, 24 even), so the query could not be
  lifted into the corpus as written.
- **Decision:** **Not yet taken.** Unlike most entries here this is not obviously
  a fix: changing it is a breaking change for every existing query and example
  that uses `RANGE`, and the off-by-one lands silently in each. Sequence it as a
  decision — match the reference and sweep the examples, or diverge deliberately
  and record it under *Deferred* — not as a quiet correction. Adding
  `GENERATE_SERIES` as the inclusive spelling is the move that makes matching
  the reference survivable.
- **Related:** the same class as [P36](#p36) and [P39](#p39) — a defensible local
  choice that only becomes a problem because it is undocumented and unpinned.

---

### P44 — `PARSE_DATETIME`'s explicit format parses `%z` but throws the offset away
- **Status:** 🔴 OPEN — silent, and wrong by whole hours
- **Corpus:** none yet — no corpus case parses an offset-bearing timestamp.
- **Observed:** with an explicit format string the UTC offset is consumed by the
  parser and then discarded, so every offset collapses to `+0000`. The one-arg
  auto-detect path on the same value gets it right, so the two spellings of the
  "same" parse disagree:

  | Query | Ours | DuckDB `strptime` |
  |---|---|---|
  | `PARSE_DATETIME_UTC('20260909T143000+0000','%Y%m%dT%H%M%S%z')` | 1788964200 | 1788964200 ✅ |
  | `PARSE_DATETIME_UTC('20260909T143000+0100','%Y%m%dT%H%M%S%z')` | **1788964200** 🚫 | 1788960600 |
  | `PARSE_DATETIME_UTC('20260909T143000-0500','%Y%m%dT%H%M%S%z')` | **1788964200** 🚫 | 1788982200 |
  | `PARSE_DATETIME_UTC('2026-09-09T14:30:00+01:00')` (auto-detect) | 1788960600 ✅ | — |

  All three explicit-format spellings return the same instant. `+0100` should be
  an hour *earlier* in UTC, `-0500` five hours later.
- **Found:** 2026-09-09, sketching a TeamCity/Metricbeat correlation. TeamCity's
  REST API stamps builds as `yyyyMMdd'T'HHmmssZ` **with a real offset**
  (`+0100` through BST), while Metricbeat ships UTC. Joining the two on time is
  the entire point of that analysis, and this bug shifts one side by an hour for
  half the year — silently, with every row still present and plausible. It is a
  good example of the class of divergence that does not announce itself: nothing
  errors, nothing looks empty, the correlation is just quietly wrong.
- **Why it bites harder than most:** the failure is seasonal. A query built and
  checked in winter (`+0000`) is correct; the same query in summer is an hour
  out. That is close to the worst possible shape for a data bug.
- **Decision:** fix — apply the parsed offset, and make the one-arg and two-arg
  paths agree. Worth pinning corpus cases for `%z` with positive, negative and
  zero offsets at the same time, since none exist today.
- **Workaround until then:** prefer the one-arg auto-detect on ISO-8601 input,
  or normalise the source to UTC before parsing.
- **Related:** same silent-wrong-answer family as [P39](#p39) and [P43](#p43).

---

### P45 — A table function cannot appear after `JOIN`
- **Status:** 🔴 OPEN — a parse error, so it is loud rather than silent
- **Corpus:** none yet.
- **Observed:** a table function is accepted in `FROM`, but not as the joined
  side. The parser wants a plain name there and reports the failure as a
  missing `ON`, which sends you looking in the wrong place:

  | Query | Ours | DuckDB |
  |---|---|---|
  | `SELECT * FROM range(1,3)` | 1,2,3 ✅ | ✅ |
  | `SELECT * FROM t JOIN range(1,3) ON t.id = value` | **Parse error: Expected ON keyword after JOIN table** 🚫 | joins |
  | `SELECT * FROM t CROSS JOIN range(1,3)` | **Parse error: Unexpected '(' after end of statement** 🚫 | joins |
  | `WITH a AS (SELECT * FROM range(1,3)), b AS (...) SELECT * FROM a JOIN b ON a.value = b.value` | ✅ | ✅ |

- **Found:** 2026-09-12, designing the system tables
  ([`SYSTEM_TABLES.md`](SYSTEM_TABLES.md)). The motivating query for that work
  is *which process holds that port*, which is `processes()` joined to
  `sockets()` — exactly the shape that does not parse.
- **Why it matters more than it used to:** generators were mostly standalone
  sources (`range`, `read_csv`) where the CTE workaround is a minor
  inconvenience. A family of system tables is specifically meant to be joined to
  one another, so this becomes the common case rather than an edge.
- **Workaround, and it is a decent one:** wrap each side in a CTE, which parses
  and executes correctly today. `SYSTEM_TABLES.md` documents that form, and
  `examples/countries.sql` leans on it — the bounded explode in
  [P40](#p40) is `CROSS JOIN RANGE(1, 20)` with the generator wrapped in a CTE
  for exactly this reason. Note the `CROSS JOIN` spelling fails with a *different*
  message (the parser stops at the `(` and reports trailing tokens), which is
  the same grammar hole seen from the other side.
- **Decision:** fix in the parser — the joined source should accept the same
  productions as the `FROM` source, which is the general shape of the bug: two
  places that should parse "a table source" and only one of them knows the full
  grammar. Worth checking subqueries after `JOIN` at the same time.
- **Related:** [P40](#p40), also about generator arguments in `FROM`.

---

### P46 — A column-to-column comparison in `WHERE` returns zero rows
- **Status:** 🟢 FIXED 2026-09-13 — 157 → **168 AGREE** over 197 cases (+8 fixed,
  +2 new coverage, +1 coincidental — see [P49](#p49)). Spun off [P49](#p49).
- **Corpus:** `02_where.toml :: where_col_lt_col`, `where_col_eq_col_string`,
  and six added by the re-probe — `where_col_eq_same_col`,
  `where_not_col_lt_col`, `where_not_expr_lt_col`, `where_col_lt_case`,
  `where_between_col_bound`, `where_in_list_expr_item` (all were DIFFER, now
  AGREE). Added with the fix: `where_literal_on_left`, `where_constant_true`
  (AGREE); and in tier 09 `qualify_inline_with_where` (GAP, a guard for
  [P15](#p15) — see below). The contrast anchor remains
  `01_select.toml :: select_col_vs_col_projected`.
- **Observed (was):** if both sides of a comparison are columns, the predicate never
  matches. Not one operator, not one type — the shape:

  | Query | Ours | DuckDB 1.5.5 |
  |---|---|---|
  | `WHERE id < partner_id` (`null_edges.csv`) | **0 rows** 🚫 | ids 1, 4, 7, 9 |
  | `WHERE currency = trading_currency` (`instruments.csv`) | **0 rows** 🚫 | 57 of 200 |
  | `WHERE bid_price > ask_price` (`instruments.csv`) | **0 rows** 🚫 | 108 of 200 |
  | `WHERE region = region` — *the same column on both sides* | **0 rows** 🚫 | every row |
  | `SELECT id < partner_id AS lt` — same comparison, projected | ✅ correct | ✅ |

  The `region = region` row is the tell: no data, no type, no NULL and no
  coercion is involved. Any `Column op Column` predicate is false.
- **Not the parser.** `--query-plan` shows the WHERE clause as
  `BinaryOp { left: Column(region), op: "=", right: Column(subregion) }` — the
  AST is exactly right, so this lives in the WHERE evaluator. And the same
  comparison evaluated in the `SELECT` list is correct, which localises it
  further: comparison works, *this site's* comparison does not.
- **Found:** 2026-09-12, writing `examples/countries.sql`. "Which land borders
  cross a continent boundary" is `WHERE region <> nb_region` after joining the
  border pairs back to the countries, and it returned nothing. The shape is
  ordinary in joined or staged data: bid against ask, claimed against settled,
  this row's region against its neighbour's.
- **Why it bites:** zero rows reads as *no such data*, the same disguise that
  made [P30](#p30) dangerous — and the natural next move is to loosen the query
  rather than to doubt the engine. It was only caught here because the answer was
  known in advance (Russia borders China, so the result cannot be empty).
- **Workaround, and it is the one `examples/countries.sql` uses:** do the
  comparison in the `SELECT` list, where it works, and filter on *that* column
  downstream — `CASE WHEN a = b THEN 'internal' ELSE 'cross' END AS frontier`
  into a CTE or `#temp`, then `WHERE frontier = 'cross'`. Arithmetic serves the
  same purpose when the columns are numeric: project
  `COUNT('*') - SUM(flag) AS remainder`, then `WHERE remainder = 0`.
- **Decision (was):** fix. While in there, check the other predicate sites for the
  same hole — `JOIN ... ON` and `HAVING` both compare operands of their own —
  and re-probe from a second angle first, per the [P28](#p28) lesson: this entry
  was written from `WHERE` alone.
- **The re-probe paid for itself: the filed shape was too narrow.** The defect
  was not "column vs column" but *any right-hand operand that is not a literal*.
  `RecursiveWhereEvaluator::extract_value` understood string, number, boolean
  and date literals and ended in `_ => Ok(ExprValue::Null)` — so a column, a
  `CASE` or an expression on the right read as NULL, the comparison was UNKNOWN
  on every row, and every row was dropped. It served four sites, all broken the
  same way:

  | Shape | Was | DuckDB |
  |---|---|---|
  | `id < partner_id`, `team = team` | 0 rows 🚫 | 1, 4, 7, 9 / all non-NULL |
  | `NOT (id < partner_id)` | 0 rows 🚫 | 2, 5, 8 |
  | `score < CASE WHEN … END` | 0 rows 🚫 | 1, 2, 5, 8, 9 |
  | `partner_id BETWEEN id AND 10` | 0 rows 🚫 | 1, 4, 7 |
  | `partner_id IN (id + 2, 5)` | **4 only** 🚫 — the literal still matched | 1, 4, 9 |
  | `NOT (id + 0 < partner_id)` | **8 rows** 🚫 — too many | 2, 5, 8 |
  | `3 < id`, `WHERE 1=0` | hard error "Expected column name" | ✅ |

  The last two rows are two more holes in the same function. An *arithmetic*
  operand dodged `extract_value` by handing the whole comparison to the
  `ArithmeticEvaluator`, whose comparison answers `false` for a NULL operand —
  [P48](#p48) leaking into `WHERE`, visible only under `NOT`. And the **left**
  operand had to be a column, so a literal there errored; `WHERE 1=0` being
  rejected while `LIMIT 0` worked was reported from the same countries demo.
  `JOIN ... ON` and `HAVING` were probed and are clean.
- **Not the evaluator standing apart — one site that never got the shared
  path.** The WHERE evaluator already delegated to the shared pieces: every
  comparison goes through `compare_trilean` → `value_comparisons::compare_with_op`,
  and `evaluate_operand_value` (added for [P11](#p11)) already resolved the
  *left* of `IN`/`BETWEEN` as column-or-`ArithmeticEvaluator`. The right-hand
  sides simply still used the older literal-only reader.
- **Fix:** every operand — both sides of a comparison, each `IN` item, both
  `BETWEEN` bounds — now resolves through `evaluate_operand_value`, and the
  comparison always happens in `compare_trilean`, so the R10 NULL → UNKNOWN rule
  holds whatever shape the operands take. `extract_value`, `ExprValue` and the
  whole-comparison delegation branch are gone. Columns and literals keep a
  direct path; everything else goes to the `ArithmeticEvaluator`. An operator
  that yields no truth value (`WHERE a + b`) is a value used as a predicate, per
  the [P37](#p37) rule.
- **Two traps the fix walked into, recorded so the next change does not:**
  1. **Performance.** `ArithmeticEvaluator::new` builds the function and both
     aggregate registries, and the old branch built one *per row*:
     `WHERE price + 0 > quantity` took 9.8 s over 100k rows. Worse, a window
     function evaluated that way rebuilt its window context per row — inline
     `QUALIFY` over just **2k** rows took 9.5 s. The evaluator now holds one
     `ArithmeticEvaluator` for the whole evaluation: 2.9 s and 60 ms. (The
     arithmetic operand still costs ~4× a bare column; not chased here.)
  2. **A loud error nearly became a silent wrong answer.** Once operands could
     be arbitrary expressions, a raw `WindowFunction` operand *evaluated* — which
     made `09_window :: qualify_row_number` AGREE and looked like a free
     [P15](#p15) fix. It is not: the window is computed over the rows the WHERE
     is still filtering, so `WHERE amount < 3000 QUALIFY ROW_NUMBER() … = 1`
     ranked the unfiltered table and returned 1 row where DuckDB returns 3. A raw
     window operand is now refused, the same rule `evaluate_value_as_predicate`
     already applied, and `qualify_inline_with_where` pins it as GAP.
- **One trade accepted rather than guarded — [P49](#p49).** Resolving right-hand
  columns exposed the resolver's unqualified fallback to correlated subqueries:
  an outer reference now binds to the inner table's same-named column. Filed
  separately; the reasoning is there.
- **Harness note:** an empty result cannot currently be compared — our empty
  JSON output carries no column list, so the diff reports
  `column mismatch: ref-only cols=[…]` rather than agreeing on zero rows. That is
  why `where_constant_true` pins the `1=1` form instead of `1=0`. Every P46
  "0 rows" case showed as a column mismatch for the same reason.
- **Tests:** `recursive_where_evaluator.rs :: operand_resolution_tests` — six
  per-row `Trilean` assertions, including the NOT-over-NULL shapes and the
  refused window operand, which no row count could distinguish.
- **Related:** [P30](#p30) (same zero-rows disguise), [P7](#p7) (a
  multi-condition join evaluating two-column operands by position — single-
  condition `ON` probed clean here, multi-condition not re-checked),
  [P48](#p48) (its WHERE leak closed by this fix; the projection half is still
  open), [P15](#p15), [P37](#p37), [P49](#p49).

---

### P47 — `MIN`/`MAX` compare by type variant before value, so one float outranks every integer
- **Status:** ✅ FIXED 2026-12-25 — three cases DIFFER → AGREE.
- **Corpus:** `10_aggregate_nulls.toml :: max_mixed_int_float`,
  `min_mixed_int_float`, `max_mixed_int_float_from_csv` (all `expect = "DIFFER"`).
- **Observed:** in a column holding both `Integer` and `Float` values, `MAX`
  returns the largest *float* and `MIN` the smallest *integer*, whatever the
  actual numbers are:

  | Query | Ours | DuckDB 1.5.5 |
  |---|---|---|
  | `MAX(v)` over `1, 2.5, 10` | **2.5** 🚫 | 10 |
  | `MIN(v)` over `5, 2.5, 10` | **5** 🚫 | 2.5 |
  | `MAX(area)` over `countries.csv` | **34.2** 🚫 | 17098242 |
  | `MAX(CAST(area AS FLOAT))` | 17098242 ✅ | ✅ |
  | `ORDER BY area DESC LIMIT 1` | Russia ✅ | ✅ |
  | `MAX(v) OVER (PARTITION BY g)` | 10 ✅ | 10 |
  | the same window with `SQL_CLI_BATCH_WINDOW=0` | **2.5** 🚫 | 10 |

  The third row is the one to feel: the largest country in the world, reported
  as a 34 km² scattering of Pacific islets, by a `GROUP BY` that looks entirely
  ordinary.
- **Root cause, and it is small.** `DataValue` derives `PartialOrd`
  (`src/data/datatable.rs:204`), so a comparison between two *different* variants
  is decided by the variant order in the enum declaration —
  `String < InternedString < Integer < Float < Boolean < DateTime < Vector < Null`
  — before any value is looked at. `MinMaxState` then compares with bare `<`/`>`:
  `src/sql/aggregate_functions/mod.rs:439` in the current registry,
  `src/sql/aggregates/mod.rs:180` in the older one. So every `Float` beats every
  `Integer` for `MAX`, and every `Integer` beats every `Float` for `MIN`.
- **The correct comparator is already in the tree.** `compare_datavalues`
  (`src/data/datavalue_compare.rs`) has explicit `Integer`↔`Float` arms that
  compare `*i as f64` against the float — which is why `ORDER BY` and the batched
  window path get this right while the aggregate does not. Same shape as
  [P17](#p17): two sites that should share one rule, and only one of them knows
  it.
- **A performance flag changes the answer.** The row-wise window path
  (`src/sql/window_functions/aggregates.rs:198,259`) carries the same bare
  comparison, so `SQL_CLI_BATCH_WINDOW=0` — documented in `CLAUDE.md` as an
  opt-out for a *speed* optimisation — silently switches window `MAX` from right
  to wrong. Whatever else the fix does, it should leave the two window paths
  agreeing.
- **How a plain CSV ends up with a mixed column** (this is why the bug is
  reachable without literals): type inference samples early rows. In
  `countries.csv` only three of 250 areas carry decimals — Monaco 2.02, US Minor
  Outlying Islands 34.2, Vatican City 0.44 — and they sit at rows 140, 233 and
  237, so the column was typed `Integer` and those three stayed `Float`.
- **Wider than numbers.** The same variant order puts every `Boolean` above
  every `Float` and every `String` below every number, so `MIN`/`MAX` over any
  mixed-type column ranks by type first. NULLs are not affected — the
  accumulator skips them explicitly before comparing.
- **Found:** 2026-09-12, writing `examples/countries.sql` — a per-region
  `MAX(area)` gave Europe 2.02 (Monaco) and the Americas 34.2, which is the kind
  of wrong that only stands out because the right answer happens to be famous.
- **Decision:** fix by routing both `MinMaxState` implementations through
  `compare_datavalues`, and sweep the other bare `DataValue` comparisons while
  there — `src/data/arithmetic_evaluator.rs:1272,1311` and the two window sites
  above are the same code shape. **Confirm which implementation is live before
  changing it** ([P41](#p41)'s lesson: the named one was a shadow, and fixing it
  moved nothing); there are two registries plus a third MIN/MAX path in the
  evaluator.
- **Workaround until then:** `CAST(col AS FLOAT)` inside the aggregate, which is
  what `examples/countries.sql` does, with the reason in a comment so it does not
  read as noise.
- **Related:** [P17](#p17) (a derived `PartialOrd` at the window ORDER BY site —
  same root class), [P41](#p41)/[R12](ENGINE_REFACTORING.md#r12) (shadowed
  aggregate implementations), [P42](#p42) (`MODE`'s type handling).
- **Fix:** one `fold_extreme` in `datavalue_compare.rs`, built on
  `compare_datavalues`, now used by both aggregate registries and the row-wise
  window path. The evaluator's own window MIN/MAX arms were unreachable (the
  registry answers first) and are deleted.

---

### P48 — The value evaluator is two-valued: a NULL operand projects `false` (or `true`) instead of NULL
- **Status:** 🟢 FIXED 2026-09-13 as [R13](ENGINE_REFACTORING.md#r13) slice 2 —
  168 → 174 AGREE with [P50](#p50). All six faults below closed in one change.
- **Corpus:** `01_select.toml :: select_col_vs_col_null_operand`,
  `select_eq_null_literal`, `select_in_list_with_null`, `select_and_with_null`,
  `simple_case_when_null` (all were DIFFER, now AGREE). Per operator:
  `tests/evaluator_matrix_tests.rs`, whose value-evaluator column went from 4/36
  to 36/36.
- **Widened 2026-09-13 by the R13 matrix — filed as one comparison, it is the
  whole evaluator.** 36 predicates, each run through both evaluators over a
  five-row table with NULL in every operand position, expected answers taken
  from DuckDB. The WHERE evaluator agrees on **36 of 36**; the value evaluator
  (SELECT, HAVING, join conditions) on **4** — `IS NULL`, `IS NOT NULL` and the
  two `CASE` rows. Six faults, one evaluator:

  | Fault | Example | Value evaluator | SQL |
  |---|---|---|---|
  | NULL vs a value is false | `a < b`, `a` NULL | `false` | NULL |
  | **NULL vs NULL compares equal** | `a = NULL`, `a = b` both NULL | **`true`** | NULL |
  | `NOT` negates that false to true | `NOT (a < b)`, `a` NULL | **`true`** | NULL |
  | `IN`/`NOT IN` two-valued, NULL matches NULL | `a IN (1, NULL)`, `a` NULL | **`true`** | NULL |
  | `BETWEEN`, `LIKE` two-valued | `a BETWEEN 1 AND b`, `b` NULL | `false` | NULL |
  | `AND`/`OR` collapse through `to_bool` | `a > 5 AND b > 5`, both NULL | `false` | NULL |

  The second row is [P18](#p18) exactly — `= NULL` behaving like `IS NULL` — the
  bug [R10](ENGINE_REFACTORING.md#r10) fixed in WHERE in 2026-08, still live
  wherever the value evaluator runs. The third is how it escapes projection and
  becomes a wrong *filter*: see [P50](#p50).
- **Observed:** a projected comparison coerces a NULL operand to a definite
  answer:

  | Query (`null_edges.csv`, row 3, where `partner_id` is NULL) | Ours | DuckDB 1.5.5 |
  |---|---|---|
  | `SELECT id < partner_id AS lt` | **false** 🚫 | NULL |
  | `SELECT id = partner_id AS eq` | **false** 🚫 | NULL |
  | `CASE WHEN id < partner_id THEN 'y' ELSE 'n' END` | 'n' ✅ | 'n' ✅ |
  | `WHERE id < partner_id` (for contrast) | row excluded ✅ | excluded ✅ |

  The `CASE` row is correct in both engines and for the same reason — UNKNOWN
  takes the `ELSE` branch — so the defect is specifically the *value* a
  comparison yields when it is projected rather than branched on.
- **This is the [P18](#p18)/[P19](#p19) rule at a site that fix did not reach.**
  That change (2026-08-22) gave the WHERE evaluator three-valued logic; a
  projected comparison goes through the arithmetic evaluator instead, which still
  returns a definite `false`. So the same predicate means two different things
  depending on where it is written — and a flag projected in one statement then
  filtered in the next (the [P46](#p46) workaround, a pattern the examples now
  use deliberately) quietly turns "unknown" into "no".
- **Found:** 2026-09-12, and worth a method note: this case was added as the
  *anchor* for [P46](#p46) — the control that was supposed to AGREE and so prove
  the comparison evaluator itself was fine. It came back DIFFER for an unrelated
  reason. A case added to localise one bug found a second; the anchor was then
  narrowed with `WHERE partner_id IS NOT NULL` so it can still do its original
  job, and the unguarded form kept as this entry's case.
- **Decision:** fix — the comparison arms of the arithmetic evaluator should
  yield NULL when either operand is NULL, matching the WHERE evaluator rather
  than diverging from it. Small (`arithmetic_evaluator.rs`, the
  `">" | "<" | …` arm of `evaluate_binary_op`).
- **Update 2026-09-13 — no longer tied to [P46](#p46).** This was expected to
  land alongside P46 because the obvious P46 fix routed WHERE comparisons
  through this evaluator. The fix taken instead resolves only the *operands*
  there and keeps the comparison in the WHERE evaluator's `compare_trilean`, so
  the two became independent — and that also closed the one place this bug
  leaked into `WHERE` (`NOT (id + 0 < partner_id)` returned 8 rows, DuckDB 3).
  What remains is projection only. Check `CASE`, `AND`/`OR` and `to_bool` still
  handle a NULL comparison result when taking it.
- **Update 2026-09-13 — taken as [R13](ENGINE_REFACTORING.md#r13) slice 2,
  not as a spot fix.** Making only the comparison arm yield NULL would leave
  `IN`, `BETWEEN`, `AND`/`OR` and HAVING's `is_truthy` two-valued — the drift R13
  exists to end. It lands with the rest of the value evaluator's three-valued
  conversion, after R13 slice 1 pins every operator.
- **Related:** [P18](#p18), [P19](#p19), [P20](#p20) (`||` treating NULL as an
  empty string — the same coercion instinct in the string operators),
  [P46](#p46).

- **Fix (2026-09-13).** `ArithmeticEvaluator` now evaluates predicates in
  three-valued logic with NULL standing for UNKNOWN. Comparisons go through a
  predicate-layer `compare_trilean` (NULL on either side → NULL) — the shared
  `compare_values` still reports `NULL = NULL` as equal, because ORDER BY needs
  it, exactly as R10 left it. `AND`/`OR`/`NOT` use `Trilean`'s truth tables;
  `to_bool` is gone. `IN`/`NOT IN` take OR's table, `BETWEEN` AND's, `LIKE`
  yields NULL. `Trilean::from_value`/`to_value` are the one crossing between the
  two representations. Found at the start of the slice and pinned first: simple
  `CASE x WHEN NULL` matched a NULL `x` through a separate `values_equal`, now
  also fixed.
- **What did not move, deliberately:** join matching ([P52](#p52), slice 6) and
  case-insensitive comparison in this evaluator (slice 3). FORMAL examples had
  no expectation churn — none captured a projected `false` for NULL.
---

### P49 — An unknown table prefix silently falls back to the unqualified column
- **Status:** 🔴 OPEN — silent; accepted knowingly as the cost of the
  [P46](#p46) fix
- **Corpus:** none now. The three [P3](#p3) cases that showed it are refused
  since P3 step 3 (2026-12-27), and so is an unknown prefix inside any subquery.
  Still open for a typo'd prefix outside a subquery.
- **Observed:** `ExecutionContext::resolve_column_index` (`src/data/query_engine.rs`)
  resolves `prefix.col` by trying the qualified name and then, if that fails,
  **the bare `col`** — whatever the prefix was. So `zz.symbol` against a table
  with no `zz` in scope reads `symbol`. That fallback is deliberate (it is what
  makes `trades.symbol` work against a table whose columns are unqualified) and
  it predates P46: `WHERE zz.symbol = 'AAPL'` already answered on main.
- **Why it surfaced now.** Correlated subqueries are not evaluated per outer row
  ([P3](#p3) / [R7](ENGINE_REFACTORING.md#r7)), so in
  `WHERE x.region = s.region` the outer `s.region` is resolved against the
  *inner* table. Before P46 it sat on the right-hand side, which read as NULL —
  the inner query saw no rows and the correlated scalar subqueries failed loudly
  ("returned 0 rows"). With right-hand columns resolved, `s.region` binds to
  `x`'s own `region`, `x.region = x.region` is true on every row, and the
  subquery runs **uncorrelated**:

  | Case | Before P46 fix | After | DuckDB |
  |---|---|---|---|
  | scalar `amount = (SELECT MAX(amount) … WHERE x.region = s.region)` | error | 1 row (global max) 🚫 | 4 rows |
  | `(SELECT SUM(amount) … x.region = s.region)` in SELECT | error | grand total on every row 🚫 | per-region totals |
  | `price IN (SELECT price … x.symbol = t.symbol AND x.price > 185)` | 0 rows 🚫 | ✅ matches | — only because no two symbols share such a price |

- **Why it was accepted, not guarded (decided 2026-09-13).** Three options were
  on the table: (1) ship and file this; (2) make the shared resolver reject a
  prefix that is neither an alias, the table, nor a qualifier on its columns;
  (3) apply that check only to WHERE right-hand operands. (3) would make the two
  sides of one comparison resolve by different rules again — the exact
  asymmetry P46 removed. (2) is the right shape but changes resolution for every
  clause and wants its own probing (CTEs, joins, `#temp`, the generous
  `column_resolution_error::prefix_is_in_scope`, which was built for *messages*
  and says so). And the queries affected were already wrong — an error instead
  of the answer. Option (1), keeping P46 a contained slice.
- **Decision:** fix properly as part of [P3](#p3) — per-row correlation gives
  outer references somewhere real to resolve, at which point an unmatched
  prefix can be an error. If P3 stays deferred long, (2) is worth doing on its
  own; a typo'd alias in a *non*-correlated query reads the wrong table's
  column just as quietly.
- **Related:** [P3](#p3), [P46](#p46), [R7](ENGINE_REFACTORING.md#r7),
  [R11](ENGINE_REFACTORING.md#r11) (ORDER BY's own copy of the resolver).

---

### P50 — `HAVING` admits a group whose predicate is UNKNOWN under `NOT`
- **Status:** 🟢 FIXED 2026-09-13 by [R13](ENGINE_REFACTORING.md#r13) slice 2, with
  [P48](#p48). The comparison now reaches `NOT` as NULL, so it stays NULL and
  `is_truthy` drops the group. `is_truthy` itself remains, to be replaced by the
  single collapse in slice 6.
- **Corpus:** `07_grouping.toml :: having_not_over_null` (was DIFFER, now AGREE).
- **Observed:** `GROUP BY team HAVING NOT (MIN(score) > 40)` on `null_edges.csv`
  returns **4** groups; DuckDB returns **3**. The `delta` group's scores are all
  NULL, so `MIN(score) > 40` is UNKNOWN and `NOT` of it stays UNKNOWN — the group
  must drop. We keep it.
- **Cause:** HAVING runs on the value evaluator ([P48](#p48)), which answers the
  comparison `false`; its `NOT` arm is three-valued but receives `false`, not
  NULL, and negates it to `true`. HAVING then collapses with its own
  `group_by_expressions::is_truthy` — a third "is this true?" rule, beside
  WHERE's `Trilean::is_true` and the evaluator's `to_bool`.
- **Why a separate entry from P48:** P48 is a wrong *value*; this is a wrong
  *row set*, and the same predicate is correct in WHERE. It is the
  [P19](#p19) shape — UNKNOWN turned TRUE under negation — at the clause R10 did
  not reach.
- **Found:** 2026-09-13, writing R13 — probed directly, then pinned. The first
  draft of the case used `bonus` (all NULL), which DuckDB types as VARCHAR and
  refuses to compare; `score` with one all-NULL group discriminates cleanly.
- **Decision:** fix as R13 slice 2 (the value evaluator becomes three-valued), with
  slice 6 replacing `is_truthy` with the single sanctioned collapse. No spot fix.
- **Related:** [P48](#p48), [P19](#p19), [P9](#p9)/[P10](#p10) (earlier HAVING
  findings from the same evaluator).

---

### P51 — `AND` / `OR` are not accepted in a `SELECT` item unless parenthesised
- **Status:** 🔴 OPEN — hard error
- **Corpus:** `01_select.toml :: select_and_unparenthesised` (`expect = "GAP"`);
  the parenthesised form is `select_and_with_null` (parses, DIFFER on P48).
- **Observed:** `SELECT id, score > 40 AND team = 'alpha' AS both FROM t` →
  *"Unexpected keyword 'AND' after end of statement"*. `SELECT id, (score > 40
  AND team = 'alpha') AS both` parses and evaluates. `NOT (…)` and
  `CASE WHEN a AND b …` are fine.
- **Cause, likely:** the select-item parser enters the expression grammar below
  the logical-operator level, so it stops at `AND` and hands the rest back to the
  statement parser. Not yet confirmed in `recursive_parser.rs`.
- **Found:** 2026-09-13, by the R13 matrix itself — its first run could not parse
  `SELECT a > 0 AND b > 1 AS v`. The matrix now parenthesises its SELECT form.
- **Decision:** fix; a parser change, independent of R13's evaluator work. Loud,
  so it queues behind the silent findings.
- **Related:** [P29](#p29)/[P30](#p30) (where `IN` sat relative to the AND/OR
  hierarchy — the same class of precedence placement).

---

### P52 — A join on NULL keys pairs the NULL rows with each other
- **Status:** ✅ FIXED 2026-10-03 by [R13](ENGINE_REFACTORING.md#r13) slice 6
  — on every path. Six of the seven cases below DIFFER → AGREE (191 → 197);
  the seventh, the hash RIGHT join, now returns DuckDB's 12 rows but still
  differs because of [P63](#p63), which it uncovered (AGREE since P63's fix,
  2026-10-10).
- **Fix:** the nested loop's `compare_values` asks the predicate-layer
  `compare_trilean` and keeps a pair only when it is TRUE; the hash path never
  indexes a NULL key, so a NULL probe finds nothing and LEFT emits its row
  unmatched — no probe-side change. 100k-row hash join level with main.
- **Corpus:** `10_aggregate_nulls.toml :: join_on_null_key_both_sides`
  (`expect = "DIFFER"`). Its neighbour `join_on_null_key` AGREEs and could not
  see this: it has NULL on only one side. **Every live join path pinned
  2026-10-03** (R13 slice 6), each `expect = "DIFFER"`:

  | Case | Path | DuckDB | Ours |
  |---|---|---|---|
  | `join_on_null_key_both_sides` | hash INNER | 7 | 32 |
  | `left_join_on_null_key_both_sides` | hash LEFT | 12 | 32 |
  | `right_join_on_null_key_both_sides` | hash LEFT, tables swapped | 12 | 32 |
  | `join_on_null_keys_two_conditions` | nested-loop INNER (multi) | 5 | 14 |
  | `left_join_on_null_keys_two_conditions` | nested-loop LEFT (multi) | 12 | 12, NULL-label rows matched |
  | `right_join_on_null_keys_two_conditions` | nested-loop RIGHT (multi) | 12 | 12, likewise |
  | `join_on_null_key_expression` | nested loop over expressions | 7 | 32 |

  **Only equality is wrong.** Three guards AGREE already —
  `join_on_null_score_less_than`, `join_on_null_team_not_equal`,
  `left_join_on_null_score_inequality` — because the comparator's ordering and
  `<>` answers with a NULL side are never true; they are there to hold when the
  nested loop's comparator changes. `nested_loop_join_inner` and
  `nested_loop_join_left` (the single-condition forms) had no callers —
  deleted 2026-10-03 ahead of the fix.
- **Observed:** `null_edges a JOIN null_edges b ON a.label = b.label` returns
  **32** rows; DuckDB **7**. Seven distinct non-NULL labels match themselves;
  the five NULL-label rows then pair with each other, 5 × 5 = 25.
- **Cause — both join paths:**
  - **Hash path** (single-column equi-join, which this is):
    `hash_join::canonical_join_key` passes `DataValue::Null` through as an
    ordinary `HashMap` key, so a NULL probe finds the NULL build rows.
  - **Nested-loop path:** `compare_values` defers to `compare_with_op`, and
    `value_comparisons::compare_values` reports `(Null, Null)` as `Equal` — by
    design, because `ORDER BY` needs NULLs to group (see R10 1c).
- **Why it matters beyond this table:** joining two extracts on an optional key
  (a missing counterparty id, an unset parent) silently multiplies every
  keyless row by every other — and a `SUM` over the join inherits the inflation.
- **Found:** 2026-09-13, writing R13.
- **Decision:** fix in R13 slice 6, where join matching moves onto the single
  predicate collapse; the hash path must skip NULL keys on build *and* probe (a
  `LEFT JOIN` still emits the left row, unmatched). Check both paths against the
  corpus case — only one of them is exercised by it today.
- **Related:** [P18](#p18) (the same `NULL = NULL` answer, fixed in WHERE by
  testing for NULL at the predicate layer rather than in the comparator),
  [P48](#p48).

### P53 — A number held as text compares to an integer as text
- **Status:** 🟡 OPEN, low priority — pinned in the evaluator matrix only.
- **Corpus:** none; see *Why no corpus case*.
- **Observed:** with `s` a VARCHAR holding `'5.0'`, `s = 5` is FALSE in both
  evaluators; DuckDB casts the string to the number and answers TRUE. `s = 5.0`
  is TRUE in the value evaluator (a `Float` literal compares numerically) — and
  was FALSE in WHERE, which read `5.0` as `Integer 5`; see [P54](#p54).
- **Pinned:** `tests/evaluator_matrix_tests.rs`, `EXPECTED_OPERANDS`, recorded
  against both evaluators in `KNOWN_OPERANDS`.
- **Why no corpus case:** the shape is hard to reach from a file. DuckDB's CSV
  sniffer types a column of `'5.0'`, `'5'` as a number, as does our loader, so
  the comparison is numeric on both sides. A column that stays text holds
  something non-numeric, and there DuckDB's cast raises an error on that row
  instead of answering. So what diverges in practice is "we answer FALSE where
  DuckDB errors" — not worth a fix ahead of anything in the fix-order table.
- **Found:** 2026-09-18, pinning the operand readers for R13 slice 4.

### P54 — An integer literal beyond 2^53 is rounded in `WHERE`
- **Status:** ✅ FIXED 2026-09-18 by [R13](ENGINE_REFACTORING.md#r13) slice 4:
  WHERE's comparison arms delegate to the value evaluator, whose literal reader
  was already right. 175 → **176 AGREE**; the four matrix entries went FIXED
  and nothing else moved.
- **Corpus:** `02_where.toml :: where_big_int_literal_equals` (AGREE); control
  `where_big_int_literal_in_list`.
- **Harness blind spot:** the harness compares numbers as floats, so both ids
  render as `9007199254740992.0` — only the `name` column showed the wrong row.
  A case that selects only a large integer cannot tell two of them apart; select
  something else from the row.
- **Still reads through f64:** a *legacy method call on the left* of a WHERE
  comparison (`name.Length() = 9007199254740993`) keeps WHERE's own reader until
  slice 5. Not a realistic shape; noted so the reader's last use is visible.
- **Observed:** `SELECT id, name FROM big_ids WHERE id = 9007199254740993`
  returns **the row with id 9007199254740992** — not zero rows, the neighbour.
  `SELECT id = 9007199254740993` on that row projects `false`, so one query
  contradicts itself.
- **Cause:** WHERE's operand reader (`number_literal_value` in
  `recursive_where_evaluator.rs`) parses every number literal as `f64` and
  turns whole values back into `Integer`. An `f64` holds every integer only up
  to 2^53, so a larger literal lands on the nearest representable value. The
  value evaluator parses `i64` first and is right.
- **Why it matters:** 64-bit identifiers (snowflake-style ids, hashes, epoch
  nanoseconds) sit well above 2^53 — filtering an extract by one silently
  returns a different record.
- **Already fixed for `IN` and `BETWEEN`**, unnoticed: R13 slice 4 part 1
  (2026-09-15) delegated those arms to the value evaluator, which reads
  literals correctly. That slice was checked with a byte-identical parity
  report, and no case held an integer this large — the control case exists so
  the next such change is seen.
- **Found:** 2026-09-18, pinning the operand readers for R13 slice 4.

### P55 — A `LIKE` pattern in `WHERE` is read as a regex
- **Status:** ✅ FIXED 2026-09-19 by [R13](ENGINE_REFACTORING.md#r13) slice 4:
  WHERE's LIKE delegates to the value evaluator, and both now call one
  function, `sql_like`, which treats only `%` and `_` as special. The regex
  path is gone. 176 → **179 AGREE**; the six matrix entries went FIXED and
  nothing else moved.
- **Corpus:** `02_where.toml :: where_like_dot_is_literal`,
  `where_like_bracket_is_literal`, `where_like_paren_is_literal` (all AGREE).
  The newline shapes are pinned in the evaluator matrix only (`EXPECTED_LIKE`);
  a CSV value with an embedded newline would test the loader as much as LIKE.
- **Found on the way:** the value evaluator's own matcher, correct on all ten
  patterns, was exponential — one 80-character value against
  `'%a%a%a%a%a%a%a%b'` ran for over a minute. Replaced with an iterative
  matcher before WHERE delegated to it, so the fix did not trade wrong rows for
  a hang.
- **Observed:** `WHERE s LIKE 'a.c'` returns `abc` as well as `a.c`;
  `LIKE '[a]bc'` returns `abc` and misses `[a]bc`; `LIKE 'a(b%'` fails the
  query with "regex parse error … unclosed group"; `LIKE '%'` misses a value
  containing a newline.
- **Cause:** WHERE builds its matcher by string replacement —
  `pattern.replace('%', ".*").replace('_', ".")` — in both
  `EvaluationContext::get_or_compile_like_regex` (the cached path every query
  takes) and the uncached fallback in `recursive_where_evaluator.rs`. Nothing
  else is escaped, so every regex metacharacter (`. [ ] ( ) + * ? ^ $ | \ { }`)
  in a pattern is live, and `.` does not match `\n`. The value evaluator's
  `sql_like_match` walks characters and treats only `%` and `_` specially — it
  gets all ten matrix patterns right.
- **Why it matters:** `.` and `(` are ordinary in the data people filter —
  file names (`LIKE '%.csv'` matches `xcsv`), versions, email addresses,
  `'price (usd)%'`.
- **Found:** 2026-09-19, pinning LIKE for R13 slice 4.

### P56 — A method call over a NULL receiver answers FALSE, not NULL
- **Status:** ✅ FIXED 2026-09-26 by [R13](ENGINE_REFACTORING.md#r13) slice 5,
  in two steps: the registry's search functions read NULL as NULL
  (179 → 180 AGREE), then WHERE delegated its method calls to them and its own
  arms were deleted (with P57 and D3, 180 → **183 AGREE**).
- **Corpus:** `02_where.toml :: where_not_method_null_receiver`,
  `select_method_null_receiver` (both AGREE). The methods DuckDB
  has no twin for are pinned in the evaluator matrix (`EXPECTED_METHODS`).
- **Observed:** `WHERE NOT label.contains('e')` returns every NULL label along
  with the labels lacking an `e`; `SELECT label.contains('e')` shows `false` for
  a NULL label. In WHERE, `s.Length()`, `s.IndexOf(..)` and `s.Trim*()` on the
  left of a comparison also give a non-NULL value for a NULL `s`:
  `WHERE s.IndexOf('z') = -1` selects the NULL rows.
- **Cause:** both evaluators. WHERE's hand-rolled `Contains` / `StartsWith` /
  `EndsWith` return `Trilean::False` for anything not a value, and its
  `evaluate_length` / `evaluate_indexof` / `evaluate_trim` read NULL as empty
  text. The registry's `CONTAINS` / `STARTSWITH` / `ENDSWITH` return
  `Boolean(false)` for a NULL argument.
- **Why it matters:** the same NULL rule as [P18](#p18) — a function of NULL is
  NULL, so `NOT` over it does not select the row.
- **Found:** 2026-09-26, pinning method calls for R13 slice 5.

### P57 — Only five methods may sit on the left of a WHERE comparison
- **Status:** ✅ FIXED 2026-09-26 by [R13](ENGINE_REFACTORING.md#r13) slice 5:
  WHERE's comparisons delegate whatever the left operand is, so any registry
  method works there.
- **Corpus:** `02_where.toml :: where_method_other_than_legacy_on_left`
  (AGREE); matrix rows `s.ToUpper() = 'ABC'`,
  `s.Replace('a', 'z') = 'zbc'`.
- **Observed:** `WHERE label.upper() = 'ECHO'` fails the query — "Method
  'upper' cannot be used in comparisons". The same expression works in SELECT,
  and chained forms such as `s.Trim().Length() = 2` already work in WHERE.
- **Cause:** a method call on the left of a comparison is the one shape WHERE
  did not delegate to the value evaluator; its own arm knows `Length`,
  `IndexOf`, `Trim`, `TrimStart` and `TrimEnd` and rejects everything else.
- **Found:** 2026-09-26, pinning method calls for R13 slice 5.

### P58 — A quoted column cannot follow an alias qualifier (`l."name.official"`)
- **Status:** 🟡 PARTIAL — expression positions fixed 2026-10-01 (#97);
  **JOIN ON keys still fail**.
- **Corpus:** none yet. Add to `01_select.toml` (SELECT / WHERE forms) and
  `04_joins.toml` (the ON form) with the fix — DuckDB 1.5.5 answers every form
  below, checked by hand against `data/countries.csv`.
- **Observed:** `countries.csv` flattens its JSON into columns such as
  `name.official`, which must be quoted. `SELECT "name.official" FROM countries`
  works, but qualifying it — unavoidable in a self-join, which is where it came
  from — failed to parse: `SELECT l."name.official" FROM countries l` →
  *Expected identifier after '.'*.
- **Cause:** `parse_primary` (`src/sql/parser/expressions/primary.rs`) accepted
  only a bare `Token::Identifier` after the dot.
- **Fixed so far:** that branch now also accepts `Token::QuotedIdentifier` and
  builds a quoted `ColumnRef` carrying the prefix. Nothing downstream needed
  changing for SELECT, WHERE, GROUP BY, ORDER BY or a CTE — verified with each.
- **Still failing — JOIN ON.** `... JOIN countries b ON a."name.common" =
  b."name.common"` → *Column 'a.name.common' not found in either table*. The
  join keeps a structured `ColumnRef`, but `hash_join::extract_simple_column_name`
  flattens it back to the string `a.name.common` and `find_column_index` splits
  that at the **last** dot, looking for a column called `common`. The same
  shape [P34](#p34) fixed in ORDER BY, in a resolver copy P34 did not reach —
  see [R14](ENGINE_REFACTORING.md#r14). Fix it there (pass the `ColumnRef`
  through, not a string), not by special-casing quotes in the join.
- **Related:** [P59](#p59) (quoted *alias*), [P34](#p34), [R11](ENGINE_REFACTORING.md#r11),
  [R14](ENGINE_REFACTORING.md#r14), [T19](TUI_FEATURES.md#t19) (completing the same shape).
- **Found:** 2026-10-01, field use — a self-join over `countries.csv` to list
  each country's neighbours.

### P59 — A quoted table alias is not accepted (`"l".cca3`, `FROM t "l"`)
- **Status:** 🔴 OPEN — hard error
- **Corpus:** none yet; add to `01_select.toml` with the fix.
- **Observed:** DuckDB accepts the qualifier quoted as well as the column, and
  a quoted alias in FROM. We fail each, in a different place:

  | Query | Ours | DuckDB |
  |---|---|---|
  | `SELECT "l"."name.official" FROM countries l` | parse error: *Expected identifier after '.'* | `Aruba` |
  | `SELECT "l".cca3 FROM countries l` | *Column '"l".cca3' not found* — parses, then fails to resolve | `ABW` |
  | `SELECT l."cca3" FROM countries "l"` | parse error: *Unexpected 'l' after end of statement* | `ABW` |

- **Cause (to confirm):** the `Token::QuotedIdentifier` arm of `parse_primary`
  never looks for a following `Dot`; the second row suggests a different path
  (the SELECT-list fast path?) builds the name as text. FROM's alias parsing
  accepts only a bare identifier.
- **Why it matters:** low on its own — few people quote an alias. But tools
  that generate SQL (and DuckDB's own `EXPLAIN` output) quote everything, and
  the second row is a silent mis-parse rather than a refusal.
- **Related:** [P58](#p58).
- **Found:** 2026-10-01, probing the P58 fix against DuckDB.

### P60 — `GROUP BY` an unknown column forms one NULL group instead of failing
- **Status:** ✅ FIXED 2026-12-25, with [P66](#p66).
- **Corpus:** `07_grouping.toml :: group_by_unknown_column`,
  `grouped_aggregate_unknown_column` (both BOTH_ERR).
- **Observed:** any name that resolves to nothing — bare, qualified or quoted —
  is grouped as NULL, and every row lands in that one group:

  | Query | Ours | DuckDB |
  |---|---|---|
  | `SELECT COUNT(*) AS n FROM countries GROUP BY nosuch` | `nosuch=NULL, n=250` | *Referenced column "nosuch" not found* |
  | `... FROM countries l GROUP BY l."no such"` | `no such=NULL, n=250` | *Table "l" does not have a column named "no such"* |

  The same name in SELECT or ORDER BY is an error, so it is GROUP BY alone.
  A one-character typo in a grouping key returns a plausible-looking total.
- **Cause:** `group_by_expressions.rs:96` evaluates each key with
  `.unwrap_or(DataValue::Null)` — every evaluation error, not only an unknown
  column, becomes NULL. Lines ~291 and ~309 have the same shape and want
  checking with it.
- **Decision:** propagate the error. Check first whether anything relies on the
  swallow (a key that errors on some rows but not others — e.g. a cast — would
  now fail the query, which is DuckDB's behaviour too).
- **Related:** [R14](ENGINE_REFACTORING.md#r14) — the sweep there should look for
  other `unwrap_or(Null)` around column resolution.
- **Found:** 2026-10-01, while testing P58 with a column name that does not exist.

### P61 — WHERE's `CASE` with no `ELSE` answers FALSE, so `NOT` selects the row
- **Status:** ✅ FIXED 2026-10-01 by [R13](ENGINE_REFACTORING.md#r13) slice 4:
  WHERE's CASE delegates to the value evaluator, whose CASE returns NULL with
  no ELSE (185 → 186 AGREE).
- **Corpus:** `02_where.toml :: where_not_case_without_else` (DIFFER → AGREE).
  Evaluator matrix: `CASE_NO_ELSE` entries in `KNOWN_TRUTH` / `KNOWN_TRUTH_BARE`.
- **Observed:** `WHERE NOT (CASE WHEN score > 40 THEN true END)` on
  `null_edges.csv` returns the seven rows with `score <= 40` or NULL; DuckDB
  returns none. A CASE with no ELSE is `ELSE NULL`, so a row no WHEN matches is
  UNKNOWN and `NOT` keeps it UNKNOWN.
- **Cause:** `RecursiveWhereEvaluator::evaluate_case_expression_as_bool` ends
  `Ok(Trilean::False)` when nothing matches and there is no ELSE. The value
  evaluator's CASE already returns NULL there — the same expression answers
  correctly in SELECT.
- **Found:** 2026-10-01, pinning AND / OR / NOT / CASE for R13 slice 4.

### P62 — Text and dates used as a truth value are read as TRUE when non-empty
- **Status:** ✅ FIXED 2026-10-01 by [R13](ENGINE_REFACTORING.md#r13) slice 4
  under [D4](#d4): `Trilean::from_value` is the one rule, and three of the
  five copies below are gone (183 → 185 AGREE). **The last two — HAVING's
  `is_truthy` and `IIF` — went 2026-10-03 in R13 slice 6** (pinned first: 7
  HAVING and 8 `IIF` matrix entries, all FIXED in one change; 190 → 191 AGREE).
  All five copies are now `Trilean::from_value`. `IIF('abc', …)` and
  `HAVING word` are errors, as WHERE already was.
- **Corpus:** `02_where.toml :: where_text_flag_as_predicate`,
  `where_not_text_flag` (DIFFER → AGREE), `where_text_not_a_boolean`
  (OURS_ONLY → `expect = "BOTH_ERR"`), over new `data/predicate_text.csv`. Evaluator
  matrix: `TEXT_TRUTHY` / `TEXT_REFUSED` / `DATE_TRUTHY` entries.
  Slice 6 (the two remaining copies): `07_grouping.toml ::
  having_text_flag_as_condition` (DIFFER → AGREE — `'f'`, `'N'`, `'no'`
  kept their groups), `having_text_not_a_boolean` (OURS_ONLY →
  `expect = "BOTH_ERR"`) and the guard `having_not_text_flag`. Matrix:
  `EXPECTED_TRUTH_HAVING` / `KNOWN_TRUTH_HAVING` (a new `Having` column — each
  row a group of its own through `QueryEngine`) and `EXPECTED_TRUTH_IIF` /
  `KNOWN_TRUTH_IIF`. **`IIF` has no corpus case:** DuckDB has no `IIF`; its
  expectations were generated with `if()`, which takes the same arguments.
  The pin also showed the two copies disagree with *each other* — empty text
  keeps a HAVING group but is FALSE to `IIF`; a date is TRUE to one and FALSE
  to the other — and that both read NaN as FALSE, where D4 reads it as
  non-zero.
- **Observed:** `WHERE flag` over `yes`, `no`, `true`, `f`, `N` returns every
  row with a value — `'no'` and `'f'` are TRUE because they are not empty.
  DuckDB reads boolean text (`yes`/`true` TRUE, `no`/`f`/`N` FALSE) and raises
  an error for text that is no boolean (`WHERE word`) and for a date.
- **Cause:** five separate "is this value true?" tables, which disagree:

  | Copy | Text | NULL | Date / other | NaN |
  |---|---|---|---|---|
  | WHERE `evaluate_value_as_predicate` | non-empty → TRUE | UNKNOWN | TRUE | TRUE |
  | value evaluator `truth_of` (AND / OR / NOT) | **error**, even `'true'` | UNKNOWN | error | TRUE |
  | value evaluator `evaluate_condition_as_bool` (CASE WHEN) | non-empty → TRUE | FALSE | TRUE | TRUE |
  | HAVING `is_truthy` | TRUE | FALSE | TRUE | FALSE |
  | `IIF` (`functions/comparison.rs`) | non-empty → TRUE | FALSE | FALSE | FALSE |

  So `WHERE flag` and `WHERE flag AND true` answered differently: the first
  read `'f'` as TRUE, the second failed the query.
- **Decision:** one function, DuckDB's rule — [D4](#d4). The first three copies
  go with R13 slice 4; HAVING's `is_truthy` and `IIF` are slice 6's collapse
  sites.
- **Found:** 2026-10-01, pinning AND / OR / NOT / CASE for R13 slice 4 — the
  two evaluators could not delegate to each other without choosing one rule.

### P63 — A single-condition RIGHT JOIN swaps the two tables' columns
- **Status:** ✅ FIXED 2026-10-10 — both cases DIFFER → AGREE. Outside
  [R13](ENGINE_REFACTORING.md#r13) (join result assembly, not evaluation), so
  its own PR, which also closed [P64](#p64).
- **Corpus:** `04_joins.toml :: right_join_single_condition`, and
  `10_aggregate_nulls.toml :: right_join_on_null_key_both_sides`, whose P52
  half was fixed first. Rust regression tests beside P8's in
  `tests/join_operand_order_tests.rs`, over an asymmetric `edges` table — the
  hash path checked against the nested loop as well as against expected rows.
- **Observed:** `null_edges a RIGHT JOIN null_edges b ON a.partner_id = b.id`
  returns 12 rows, as DuckDB does, but `a.*` holds the `b` row and `b.*` the
  `a` row: for `b.id = 1` we return `a.id = 3` (b's own partner) where DuckDB
  returns 2, and the five unmatched `b` rows come back with `b` NULL and `a`
  filled instead of the reverse.
- **Cause:** `execute_join` sends a single plain-column equality RIGHT join
  to `hash_join_left` with the tables swapped, and that builder emits its
  columns in `[left, right]` order under the original labels — exactly
  [P8](#p8)'s fault, which P8 fixed only for the multi-condition nested loop
  (`nested_loop_join_right_multi`) and whose scope note called this path safe.
- **Why it hid:** no corpus case had a single-condition RIGHT JOIN. R13 slice
  6 added one for P52 — a self-join on `label`, symmetric, so swapping `a` and
  `b` gave the same rows until the 5 × 5 NULL pairing went away.
- **Fix direction:** a `hash_join_right` that indexes the FROM table and
  probes with the joined table as the outer loop, sharing its column assembly
  with `nested_loop_join_right_multi` (factor it out) rather than copying it.
  Routing through `right_multi` would be correct but lose the hash path.
  Pin with a Rust regression test beside P8's in
  `tests/join_operand_order_tests.rs`.
- **Fix (as directed):** `hash_join_right` indexes the FROM table and probes
  it with each joined row in order, NULL-filling the FROM side when nothing
  matches; NULL keys are never indexed (P52). Its result table comes from
  `right_join_result_table`, factored out of `nested_loop_join_right_multi`,
  so the two RIGHT builders cannot drift apart on layout again.
- **Found:** 2026-10-03, R13 slice 6 (P52's RIGHT case stayed DIFFER after
  the NULL fix).
- **Fix:** key errors propagate, and every column named in a key or a SELECT
  expression is resolved up front, so a typo is caught even when no rows match.
  The other two sites were affected too: `SUM(nosuch)` under GROUP BY gave
  NULLs, where the ungrouped form was already an error.
- **Left as is:** a *data* error inside a grouped aggregate, such as a zero
  divisor or `SUM` over text, is still NULL for that group. Making it an error
  would fail the whole query, which is [P39](#p39)'s decision to make.

---

### P64 — A single-equality join reads `b.x = a.y` as `a.x = b.y`
- **Status:** ✅ FIXED 2026-10-10, in P63's PR — three new cases, all DIFFER
  on main, AGREE after.
- **Corpus:** `04_joins.toml :: {inner,left,right}_join_single_condition_joined_side_first`.
- **Observed:** `null_edges a JOIN null_edges b ON b.id = a.partner_id`
  returned `(1, 2)`, `(3, 1)`… — the rows of `a.id = b.partner_id`. Writing
  the same predicate as `a.partner_id = b.id` gave the right answer. INNER,
  LEFT and RIGHT alike.
- **Cause:** [P7](#p7)'s fault on the path P7 did not reach. `execute_join`
  resolves a simple column condition by taking the written-left name in the
  FROM table and the written-right name in the joined table, and the lookup
  drops the qualifier — so when both tables have both columns (a self-join,
  or two tables sharing column names) each name resolves in the wrong table,
  silently. When the names exist on one side only, the answer was already
  right (checked 2026-10-10 with a CTE renaming `id` as the joined table), so
  the fault needs both tables to hold both columns. P7 fixed the nested
  loop's *evaluation*, but every simple-column condition, multi-condition
  ones included, still passes through this resolver first.
- **Why it hid:** the P7 cases all have two conditions, which take the
  nested loop for evaluation; their resolution was self-join-symmetric.
  Found by P63's regression test, which wrote the predicate both ways.
- **Fix:** before resolving, route each operand by alias with P7's
  `operand_uses_right`; a condition written joined-side first is swapped,
  and its operator reversed (`reverse_operator`, which P63's change had
  left unused). An unqualified operand keeps its written position, as in
  the nested loop.
- **Found:** 2026-10-10, fixing P63.

---

### P65 — In batch mode, a window function without a batch arm returns NULL
- **Status:** ✅ FIXED 2026-12-25, with [P22](#p22).
- **Corpus:** `09_window.toml :: win_sum_expression_argument`,
  `win_count_expression_argument`, `win_lag_expression_argument`. Rust tests in
  `tests/aggregate_and_window_parity_tests.rs`.
- **Observed:** with batch evaluation on, which is the default, `STDDEV(x)
  OVER`, `MOVING_AVG`, `PERCENT_CHANGE`, `SUM(x * 2) OVER` and even
  `NOSUCH(x) OVER` all returned NULL for every row. `COUNT(x * 2) OVER` was
  counted as `COUNT(*)`. With `SQL_CLI_BATCH_WINDOW=0` each gave the right
  answer, or the right error.
- **Cause:** the batch dispatch in `query_engine.rs` had arms for eleven
  functions with a plain column argument. Its fallback logged "using per-row"
  and evaluated nothing, and the pass that fills the other columns skips
  window functions as already done.
- **Why it hid:** P22 recorded the symptom for the four functions that had no
  implementation at all, so the NULLs looked like the missing implementations.
  A window function inside a larger expression takes the row-wise path, so
  `ROUND(STDDEV(x) OVER (...), 2)` was always right.
- **Fix:** the fallback evaluates through
  `ArithmeticEvaluator::evaluate_window_function_batch`, which resolves the
  function and its window once and then computes each row.
- **Found:** 2026-12-25, probing P22 with a function that *is* implemented.

---

### P66 — `GROUP BY` keys are output even when they are not selected
- **Status:** ✅ FIXED 2026-12-25 — DIFFER → AGREE.
- **Corpus:** `10_aggregate_nulls.toml :: group_by_key_not_selected`; also
  the P66 block in `07_grouping.toml`. Column order is pinned in
  `tests/group_by_output_tests.rs`, which the harness cannot do.
- **Observed:** `SELECT MAX(score) AS hi FROM t GROUP BY team` returns columns
  `team, hi`; DuckDB returns `hi`. An expression key appears as
  `group_expr_N`. Keys also always come first, so `SELECT MAX(score) AS hi,
  team` returns `team, hi`. The harness matches columns by name, so it cannot
  see the ordering half.
- **Cause:** `apply_group_by_expressions` (`src/data/group_by_expressions.rs`)
  builds one result column per GROUP BY expression and then the aggregates,
  and nothing projects that back to the SELECT list.
- **Wider than filed:** `ORDER BY 1` sorted by the key instead of the first
  selected column, `x IN (SELECT MAX(y) ... GROUP BY z)` failed with "returned
  2 columns", `SELECT DISTINCT COUNT(*) ... GROUP BY z` removed nothing, and
  `SELECT z AS k ... ORDER BY z` was an error.
- **Fix:** the result has one column per SELECT item, in SELECT order. HAVING is
  evaluated against its own row of keys plus output columns, and ORDER BY on an
  unselected key already arrives as a hidden SELECT item.
- **Found:** 2026-12-25, by a regression test for [P47](#p47).

---

### P67 — `GROUP BY <ordinal>` and a constant beside grouped columns are rejected
- **Status:** 🔴 OPEN — hard error
- **Corpus:** `07_grouping.toml :: group_by_ordinal`, `group_by_with_constant`
  (both GAP).
- **Observed:** `SELECT team, COUNT(*) ... GROUP BY 1` and `SELECT 'x' AS k,
  team, COUNT(*) ... GROUP BY team` both fail with "must appear in GROUP BY
  clause". Other expressions with no column reference are rejected the same way.
- **Fix direction:** resolve the ordinal against the SELECT list before
  grouping, as [P16](#p16) did for ORDER BY; treat a constant as grouped in
  `plan_output` (`src/data/group_by_expressions.rs`).
- **Found:** 2026-12-25, fixing [P66](#p66).

---

### P68 — `IN` over an expression adds an internal column to `SELECT *`
- **Status:** ✅ FIXED 2027-01-01, by deleting `InOperatorLifter`
- **Corpus:** `02_where.toml :: in_computed_select_star`
- **Observed:** `SELECT * FROM t WHERE LOWER(region) IN ('east')` outputs
  `id, region, amt, __expr_1`. Same for `NOT IN` and any non-column left side.
- **Cause:** `InOperatorLifter` rewrites the query to read from a CTE of
  `*, LOWER(region) AS __expr_1`, and `SELECT *` then expands over the CTE. It
  only fires when the `IN` is the *whole* WHERE, so adding `AND 1 = 1` — or,
  since R13 slice 6d, a QUALIFY — makes the column disappear.
- **Fix:** deleted. The evaluator has handled an expression on the left of `IN`
  since [P46](#p46). The lifter was meant to speed up long lists but slowed them:
  on 200,000 rows, 0.46s against 0.31s with 5 values, 2.44s against 2.33s with 500.
- **Found:** 2026-12-26, checking R13 slice 6d for behaviour changes.

---

### P69 — A scalar subquery that finds no row is an error instead of NULL
- **Status:** ✅ FIXED 2026-12-26 — first PR of the [P3](#p3) plan
- **Corpus:** `05_subqueries.toml :: scalar_subquery_no_rows_in_where`,
  `_under_not`, `_is_null`, `_in_select` (all GAP → AGREE). Guards, BOTH_ERR
  before and after: `scalar_subquery_many_rows`,
  `scalar_subquery_two_columns_no_rows`.
- **Was:** `price > (SELECT price FROM trades WHERE symbol = 'NOPE')` failed with
  "Scalar subquery returned 0 rows, expected exactly 1".
- **Fix:** `execute_scalar_subquery` (`src/data/subquery_executor.rs`) rejects
  only *more* than one row. The NULL then behaves as any other: UNKNOWN in a
  comparison, still UNKNOWN under NOT.
- **Found:** 2026-12-26, probing for the P3 plan.

---

### P70 — A table name that does not exist reads the loaded file
- **Status:** ✅ FIXED 2026-12-27 — an unknown name is an error everywhere
- **Corpus:** `06_ctes_setops.toml :: unknown_table*`, `table_names_ignore_case`;
  `tests/python_tests/test_table_names.py`
- **Observed:** `WITH correct AS (…) SELECT * FROM not_correct` returned the
  loaded file, as did a misspelled table in a CTE, a derived table, `IN (…)`,
  `EXISTS (…)` or a UNION arm. With no file, it returned DUAL's one row. In a
  script, a subquery naming the file read the `#temp` table of the outer FROM.
- **Rule (agreed 2026-12-27):** a name in FROM or JOIN is, ignoring case, a CTE,
  a `#temp` table, the loaded file, or `DUAL`. Anything else is
  "Unknown table 'x'. Available: …".
- **The loaded file answers to** its own name, that name made SQL-friendly
  (`my-file` as `my_file`), and always `data`. `data` is ours, not DuckDB's: the
  Neovim plugin sends it whatever the file is called, the TUI used it for awkward
  names, and it lets a script run against any file.
- **Fix:** `resolve_loaded_table` in `query_engine.rs`. `StatementExecutor` now
  always passes the loaded file, so its search for a "base table" is gone.
- **Found:** 2026-12-26, probing `EXISTS`.

### P71 — A method call ignores its table prefix
- **Status:** ✅ FIXED 2026-12-27
- **Corpus:** `04_joins.toml :: join_method_on_joined_side`,
  `join_method_in_select`, `join_method_in_case`, `join_method_in_order_by`
  (AGREE). `tests/python_tests/test_method_receiver.py` covers the correlated
  case, which DuckDB cannot bind in this form.
- **Observed:** joining `l` and `r`, which both have `name`,
  `WHERE r.name.Contains('aa')` tests `l.name` and returns the wrong row.
  `WHERE r.name LIKE '%aa%'` is right.
- **Cause:** the parser builds `MethodCall { object: String }` from the column
  name alone, so the prefix is gone before evaluation.
- **Fix:** `MethodCall` and `ChainedMethodCall` are one variant whose base is an
  expression, so a receiver resolves as any column does and every walker sees
  it. That second part closed a silent hole: a correlated subquery whose only
  outer reference was a receiver ran as if uncorrelated.
- **Found:** 2026-12-26, by the formatter survey (`docs/FORMATTER_FIDELITY.md`).

### P72 — A SELECT alias beats a real column of the same name
- **Status:** ✅ FIXED 2026-12-27, in WHERE and GROUP BY
- **Corpus:** `02_where.toml :: where_alias_shadows_*`, `where_method_*alias*`,
  `where_alias_inside_cte`; `07_grouping.toml :: group_by_alias_*`.
- **Observed:** `SELECT id, amt * 2 AS amt FROM q WHERE amt > 15` filtered on
  `amt * 2`, and `UPPER(region) AS region … GROUP BY region` grouped by the
  upper-cased text. DuckDB uses an alias only when no column has that name.
  HAVING, ORDER BY and QUALIFY were checked and already agreed.
- **Cause:** `WhereAliasExpander` and `GroupByAliasExpander` rewrote the AST
  before the table's columns were known.
- **Fix:** both replaced by one resolver in the engine
  (`src/data/select_aliases.rs`), which sees each scope's own source. It also
  works in the WHERE of a CTE, where the old one never ran. The switches
  `--no-where-expansion` and `--no-group-by-expansion` went with them.
- **Left as is:** names are matched exactly, here and everywhere in the engine.
  With a column `Region`, the alias `region` still applies; DuckDB ignores case.
- **Found:** 2026-12-27, checking P71 for side effects.

### P73 — No subquery works inside a CTE, derived table or UNION arm
- **Status:** 🔴 OPEN for derived tables and UNION arms — an error, not a wrong
  answer. ✅ Subqueries in a top-level CTE work since [P80](#p80) (2027-01-01).
- **Corpus:** `05_subqueries.toml :: subquery_inside_*`
- **Observed:** `WITH c AS (SELECT id FROM t WHERE x > (SELECT AVG(x) FROM t)) …`
  fails with "Unsupported expression type for arithmetic evaluation". The same
  query at the top level works.
- **Cause:** `SubqueryExecutor` runs on the outermost statement (and on CTEs when
  building an execution plan). Nested scopes go straight to
  `build_view_with_context`.
- **Fix idea:** run it where each scope is built, as [P72](#p72) did for aliases.
  Do it before [P3](#p3) step 4, which needs the same place.
- **Found:** 2026-12-27, probing for P3 step 3.

### P74 — An aggregate in HAVING is wrong inside a subquery
- **Status:** ✅ FIXED 2027-01-01, with [P82](#p82) — was silent
- **Corpus:** `05_subqueries.toml :: subquery_with_having`,
  `subquery_with_having_max`, `scalar_subquery_with_having`, `exists_with_having`,
  `having_subquery_with_its_own_having`
- **Observed:** `WHERE team IN (SELECT team FROM t GROUP BY team HAVING COUNT(*) > 1)`
  returned no rows. With `MAX(score)` it was an error, "Column not found".
- **Cause:** `HavingAliasTransformer` replaced the aggregates in HAVING with
  computed columns. It entered CTEs, derived tables and UNION arms, but not
  subqueries in expressions, so there `COUNT(*)` counted the one-row table HAVING
  is evaluated on, and was always 1.
- **Same fault in other transformers:** QUALIFY is [P83](#p83), ORDER BY is
  [P85](#p85).
- **Found:** 2026-12-27, probing for P3 step 3.

### P75 — A SELECT alias needs `AS`
- **Status:** 🔴 OPEN — a parse error
- **Corpus:** `01_select.toml :: select_alias_without_as`
- **Observed:** `SELECT score * 2 dbl FROM t` is refused with "Unexpected 'dbl'
  after end of statement". DuckDB accepts it.
- **Found:** 2026-12-27, probing for P3 step 3.

### P76 — The loaded table cannot be joined when FROM is a CTE or derived table
- **Status:** ✅ FIXED 2026-12-27, by [P70](#p70)'s lookup
- **Corpus:** `04_joins.toml :: join_loaded_table_after_cte`
- **Observed:** `WITH c AS (…) SELECT … FROM c JOIN trades t ON …` failed with
  "Cannot resolve table 'trades' for JOIN". The other way round worked.
- **Found:** 2026-12-27, writing `examples/correlated_subqueries.sql`.

### P77 — Every UNION arm reads the first arm's table
- **Status:** ✅ FIXED 2026-12-27
- **Corpus:** `06_ctes_setops.toml :: union_all_*`, `except_two_ctes`,
  `intersect_two_ctes`
- **Observed:** `SELECT x FROM a UNION ALL SELECT x FROM b` returned `a` twice.
  `… UNION ALL SELECT 999` added one row per row of the first table. INTERSECT
  and EXCEPT had the same fault. The corpus missed it: in every set-operation
  case, both arms read the same table.
- **Cause:** arms ran on the first arm's resolved table, and their own FROM and
  JOINs were never looked at.
- **Fix:** `apply_set_operations` builds each arm like any other SELECT.
- **Found:** 2026-12-27, fixing [P70](#p70).

### P78 — What follows the last arm of a UNION belongs to that arm only
- **Status:** ✅ FIXED 2026-12-27
- **Corpus:** `06_ctes_setops.toml :: setop_*`, `union_order_by_limit`,
  `except_twice`
- **Observed:** `a UNION ALL b ORDER BY x LIMIT 3` sorted and limited `b`, then
  added it to all of `a`. `a EXCEPT b EXCEPT c` was read as
  `a EXCEPT (b EXCEPT c)`. `ORDER BY` a name only the first arm has was an error.
- **Cause:** each arm was parsed as a full SELECT, which took ORDER BY, LIMIT and
  any further set operation with it.
- **Second cause:** `UNION` removed duplicates once, at the very end, so
  `a UNION b UNION ALL c` lost rows. `examples/union.sql` recorded that as the
  rule.
- **Fix:** `parse_select_arm` stops where ORDER BY could start. The arms are a
  flat list on the first SELECT, which also holds the ORDER BY, LIMIT, OFFSET and
  INTO of the whole. Operations run left to right, each removing its own
  duplicates. INTERSECT binds tighter, so `a UNION b INTERSECT c` nests `c`
  under `b`.
- **As in DuckDB:** ORDER BY after a UNION can name an output column (by any
  arm's name for it) or a position, but not an expression. ORDER BY or LIMIT
  *before* a UNION is now an error that says to use a derived table; it used to
  be accepted.
- **Found:** 2026-12-27, fixing [P77](#p77).

### P79 — OFFSET without LIMIT is ignored
- **Status:** ✅ FIXED 2027-01-01
- **Corpus:** `08_ordering.toml :: offset_without_limit` , `offset_without_limit_*`
- **Observed:** `SELECT id FROM t ORDER BY id OFFSET 3` returned every row.
- **Cause:** `apply_order_and_limit` in `query_engine.rs` read OFFSET only when
  there was a LIMIT.
- **Found:** 2026-12-27, fixing [P78](#p78).

### P80 — The TUI runs none of the query rewriters
- **Status:** ✅ FIXED 2027-01-01 — was silent, in every version to v1.88.0
- **Test:** `tests/test_tui_matches_cli.rs` runs every corpus query through both,
  so what the harness proves for the command line now holds for the TUI.
- **Observed** on `null_edges`, TUI service against command line:

  | Query | Command line | TUI |
  |---|---|---|
  | `… GROUP BY team HAVING COUNT(*) > 2` | 2 rows | **0 rows** |
  | `… QUALIFY rn = 1` | 5 rows | **12 rows** |
  | `HAVING MAX(score) > 60` | works | error |
  | `ORDER BY` an expression, or a column not selected | works | error |
  | `ILIKE` | works | error |

- **Cause:** `QueryExecutionService::execute` parsed the query and ran two of
  the rewriters, then passed the original *text* to the engine, which parsed it
  again. The rewritten statement was dropped.
- **Fix:** everything a user types goes through `StatementExecutor`: the command
  line, the TUI, the chart tool, and the column lookup behind
  `--get-columns-at`. The last two had the same fault.
- **Also merged:** the engine had three copies of "run the CTEs, then the
  subqueries, then the query". Only the TUI's ran subqueries inside a CTE
  ([P73](#p73)). There is now one, `run_statement`, which does. `--execution-plan`
  shows the plan of the query that ran, instead of running the text a second time
  without the rewriters.
- **Found:** 2027-01-01, by the [R15](ENGINE_REFACTORING.md#r15) review.

### P81 — A computed `IN` reads the wrong table in a join
- **Status:** ✅ FIXED 2027-01-01, with [P68](#p68)
- **Corpus:** `02_where.toml :: in_computed_in_join`
- **Observed:** `FROM a JOIN b ON … WHERE UPPER(b.name) IN ('X')` tested `a.name`
  and returned the wrong row.
- **Cause:** `InOperatorLifter` moved `UPPER(b.name)` into a CTE over `a` alone.
- **Fix:** deleted. No corpus case needed it.
- **Found:** 2027-01-01, R15 review.

### P82 — HAVING confuses `COUNT(x)` with `COUNT(DISTINCT x)`
- **Status:** ✅ FIXED 2027-01-01 — was silent
- **Corpus:** `07_grouping.toml :: having_count_distinct_beside_count`,
  `having_count_beside_count_distinct`, `having_sum_distinct_beside_sum`,
  `having_median`, `having_stddev`, `having_without_group_by*`,
  `having_aggregate_under_an_alias_of_its_column`
- **Observed:** with both in one query, HAVING tested whichever was in the SELECT
  list. `MEDIAN`, `STDDEV` and other aggregates in HAVING were an error, and so
  was HAVING without GROUP BY.
- **Cause:** `HavingAliasTransformer` matched aggregates by a text form that
  left out DISTINCT, and knew only five names.
- **Fix:** the engine computes HAVING's aggregates for each group, with the
  evaluator it uses for SELECT (`group_by_expressions.rs`, `take_aggregates`). An
  aggregate that is also selected is computed once. Without GROUP BY the whole
  input is one group. `HavingAliasTransformer` and `--no-having-expansion` are
  gone.
- **Found:** 2027-01-01, R15 review.

### P83 — QUALIFY is ignored in a CTE, derived table, subquery or UNION arm
- **Status:** ✅ FIXED 2027-01-01 — was silent
- **Corpus:** `05_subqueries.toml :: qualify_inside_*`
- **Observed:** every row came back, as if QUALIFY were not there.
- **Cause:** `QualifyToWhereTransformer` changed only the outermost statement, and
  the engine never read `qualify`.
- **Fix:** the engine filters after computing the SELECT list
  (`query_engine.rs`, `apply_qualify`), so SELECT's own window functions still see
  the rows QUALIFY drops. What the condition reads is computed beside them in
  hidden columns. Also closes [P15](#p15). `QualifyToWhereTransformer` and
  `--no-qualify-to-where` are gone.
- **Left:** grouped queries followed with [P26](#p26). Without any window function, we accept QUALIFY and DuckDB does not.
- **Found:** 2027-01-01, R15 review.

### P84 — A CTE name reused in an inner query means the outer one
- **Status:** 🔴 OPEN — **silent**
- **Corpus:** `05_subqueries.toml :: cte_name_reused_inside*` (DIFFER),
  `with_inside_cte` (GAP)
- **Observed:** `WITH c AS (SELECT 1 AS x) SELECT x FROM (WITH c AS (SELECT 2 AS x)
  SELECT x FROM c) t` returns 1. A `WITH` directly inside a CTE does not parse.
- **Cause:** one map of CTE names is shared by every scope, in `CTEHoister` and in
  the engine, which skips a name it already has.
- **Fix idea:** with [P73](#p73), which needs the same per-scope work. The hoister
  cannot go before that: the engine reads FILE and WEB CTEs only at the top level,
  so `FROM (WITH f AS (FILE PATH …) …)` works only because it is hoisted.
- **Found:** 2027-01-01, R15 review.

### P85 — `SELECT DISTINCT` sorted by an unselected column keeps duplicates
- **Status:** 🔴 OPEN — **silent**
- **Corpus:** `08_ordering.toml :: distinct_order_by_unselected`
- **Observed:** `SELECT DISTINCT team FROM t ORDER BY id` returns every row.
- **Cause:** `OrderByAliasTransformer` adds `id` as a hidden column, and DISTINCT
  then compares it too.
- **Found:** 2027-01-01, R15 review.

### P86 — `SELECT * EXCLUDE (x), expr` crashed
- **Status:** ✅ FIXED 2027-01-01
- **Corpus:** `09_window.toml :: star_exclude_beside_an_expression`,
  `qualify_star_exclude`
- **Cause:** a SELECT list with an expression expanded `*`, but not `* EXCLUDE`.
- **Found:** 2027-01-01, while moving QUALIFY into the engine.

### P87 — A window function beside an ungrouped aggregate gives a row per input row
- **Status:** ✅ FIXED 2027-01-01, with [P26](#p26) — was silent
- **Corpus:** `09_window.toml :: window_beside_ungrouped_aggregate`,
  `ungrouped_aggregate_window_*`
- **Observed:** `SELECT COUNT(*), ROW_NUMBER() OVER () FROM t` returned every row,
  where DuckDB returns one.
- **Found:** 2027-01-01, while moving QUALIFY into the engine.

### P88 — `RANK` and `DENSE_RANK` put NULLs first
- **Status:** ✅ FIXED 2027-01-01 — was silent
- **Corpus:** `09_window.toml :: rank_*`, `dense_rank_nulls_ascending`
- **Observed:** `RANK() OVER (ORDER BY score)` gave rows with no score rank 1,
  beside the real first row, though they sort last. `NULLS FIRST` and
  `NULLS LAST` were ignored.
- **Cause:** the two had their own comparison, missed when [P13](#p13) changed
  where NULLs sort. They also rescanned the partition for every row: 8 s for
  30,000 rows.
- **Fix:** they read the tie groups that `PERCENT_RANK` already used.
- **Found:** 2027-01-01, comparing grouped window queries with DuckDB.

---

## Deferred / won't fix (intentional)

### D1 — Recursive CTEs (`WITH RECURSIVE`)
- **Status:** ⚪ DEFERRED (considered, not supported)
- **Corpus:** `06_ctes_setops.toml :: recursive_cte`
- **Observed:** Parser rejects the `name(col, ...)` column-list form;
  `WITH RECURSIVE` is not implemented.
- **Rationale:** Considered and consciously deferred. It belongs to a larger
  potential design direction — a script/session **scope** that can hold
  variables, staged temp tables, and iterative evaluation — which is out of scope
  for the current "vanilla SQL consistency" effort. Revisit if/when that scope
  layer is pursued. Not a bug; do not let the corpus case churn — keep `expect = "GAP"`.

### D2 — `LIKE` over a number matches the number's displayed text
- **Status:** ⚪ DELIBERATE (decided 2026-09-19, R13 slice 4).
- **Corpus:** none — DuckDB errors, so there is no reference answer to agree
  with. Pinned in the evaluator matrix (`EXPECTED_NUMBER_LIKE`), whose expected
  answers for these rows are this decision, not DuckDB output.
- **Behaviour:** a non-text operand of `LIKE` is matched as the text sql-cli
  displays for it: `51.5 LIKE '5%'` is TRUE; `5.0` displays as `5`, so it
  matches `'5%'` but not `'5.0'`. DuckDB rejects the query (no
  `LIKE(DOUBLE, VARCHAR)`) and asks for an explicit cast.
- **Rationale:** the tool is for exploring data, often loosely typed CSVs where
  an id or code column is inferred as a number; "does this id start with
  `9007`" should just work. Matching the displayed text means the pattern
  matches what the user can see. The value evaluator (SELECT, HAVING, CASE)
  already behaved this way; before R13 slice 4, WHERE answered FALSE for every
  number, so the same predicate disagreed with itself between clauses.
- **Considered:** erroring like DuckDB (strict, but breaks existing SELECTs that
  rely on it), and FALSE everywhere (a silent non-match is the least useful
  answer).
- **Extended 2026-09-26 (R13 slice 5)** to the string methods: `n.Contains('5')`,
  `n.StartsWith('1')` and `n.Length()` read a number as its displayed text.
  WHERE already did; the registry functions behind the value evaluator errored.
  Pinned in `EXPECTED_NUMBER_METHODS`. `Trim()` / `TrimStart()` / `TrimEnd()`
  likewise: WHERE trimmed a number's text, and once WHERE delegated, the
  registry's TRIM rejecting a number failed the `presidents` example
  (`r.Greatness.Trim() <> 'NA'` over a mostly numeric column) — fixed the same
  way and pinned (`n.Trim() = '7.5'`).

### D3 — String methods follow `--case-insensitive`, like every comparison
- **Status:** ⚪ DELIBERATE (decided 2026-09-26, R13 slice 5).
- **Corpus:** `02_where.toml :: where_method_contains_case_sensitive` (AGREE
  since 2026-09-26). The switch itself has no DuckDB
  counterpart; its expected answers are DuckDB's over `lower(s)`, in
  `EXPECTED_METHODS_CASE_INSENSITIVE`.
- **Behaviour:** `.Contains()`, `.StartsWith()`, `.EndsWith()` and `.IndexOf()`
  — and their function forms `CONTAINS`, `STARTSWITH`, `ENDSWITH`, `INDEXOF`,
  `INSTR` — search case-sensitively by default and case-insensitively under
  `--case-insensitive`: the same rule as `=`, `IN` and `LIKE`, in every clause.
  The mode reaches a function through `SqlFunction::evaluate_with_case`; a
  function that compares text overrides it, every other one ignores it.
- **Still to follow the switch:** the functions that *match* text while
  transforming it — `REPLACE`, `FREQUENCY`, `SUBSTRING_BEFORE` /
  `SUBSTRING_AFTER`, `SPLIT_PART`, `LEFT` / `RIGHT` with a delimiter. Each to be
  pinned then moved onto `evaluate_with_case` (user decision 2026-09-26: the
  switch applies across the whole range, even where captured smoke output has
  to be regenerated).
- **Before:** WHERE's own versions always ignored case (an early TUI choice),
  while the registry functions the same methods mean in SELECT never did, even
  under the switch. So `'ABC'.Contains('b')` was TRUE in WHERE and FALSE in
  SELECT.
- **Rationale:** one rule, tied to the one switch, rather than per-method
  decisions made at different times. Queries that relied on WHERE's
  `.Contains()` ignoring case change answer; they get it back with
  `--case-insensitive`. Consistent with DuckDB's `contains`, which is
  case-sensitive.
- **Considered:** keeping WHERE's behaviour and making the registry match it —
  rejected: it makes one family of predicates disagree with `=` and LIKE.

### D4 — A value used as a truth value follows DuckDB's cast to boolean
- **Status:** ⚪ DECIDED 2026-10-01 (user decision, R13 slice 4). Agrees with
  DuckDB, so not a divergence — recorded here because it changes answers that
  sql-cli gave before.
- **Corpus:** the [P62](#p62) cases; evaluator matrix `EXPECTED_TRUTH` /
  `EXPECTED_TRUTH_BARE`.
- **Rule**, in every clause (WHERE, AND / OR / NOT, CASE WHEN, and — with
  slice 6 — HAVING and `IIF`): a boolean is itself; a number is TRUE when
  non-zero (NaN included); NULL is UNKNOWN; text is read as a boolean,
  ignoring case — `true`/`t`/`yes`/`y`/`1` and `false`/`f`/`no`/`n`/`0` — and
  any other text is an error, as is a date.
- **Before:** non-empty text and any date counted as TRUE in WHERE and CASE
  WHEN, while AND / OR / NOT refused all text — see P62's table.
- **Rationale:** the lenient rule gave a confident wrong answer for the one
  case where text plainly *is* a boolean (`'f'`, `'no'`). Erroring on other
  text costs `WHERE name` as shorthand for "name is not empty"; write
  `name <> ''` (or `name IS NOT NULL`).
- **Considered:** lenient — boolean text converts, any other non-empty text or
  date is TRUE (nothing that runs today fails). Rejected in favour of one rule
  that matches the reference engine.

_When we consciously diverge from the reference engine on results (rather than
simply not implementing a feature), record it here with the rationale so the
DIFFER is understood, not mistaken for a bug._

---

## Workflow

1. Add/extend a tier in `tests/comparison/corpus/NN_*.toml` and run the harness.
2. For each `GAP`/`DIFFER`, add an entry here with a decision.
3. Annotate the corpus case with `expect = "GAP"` / `"DIFFER"` so the run flags
   the day the bucket changes.
4. On fix: implement, confirm the case flips to `AGREE`, drop the `expect`, set
   the entry to 🟢 FIXED (or move to Won't Fix with rationale).
