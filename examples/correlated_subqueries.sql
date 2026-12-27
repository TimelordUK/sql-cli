-- Correlated subqueries
-- Topics follow https://www.geeksforgeeks.org/sql/sql-correlated-subqueries/
--
-- A correlated subquery uses a column of the query around it, so its answer
-- changes from row to row. sql-cli refuses these for now (P3 in
-- docs/SQL_PARITY.md), so each is marked [SKIP] and followed by a query that
-- asks the same without correlation. Remove the [SKIP] lines when P3 step 4 lands.
-- tests/comparison/corpus/12_correlated.toml checks both forms against DuckDB.

-- Load each file into a temp table, so that every query can use both
SELECT * INTO #employees FROM READ_CSV('data/csq_employees.csv');
GO

SELECT * INTO #departments FROM READ_CSV('data/csq_departments.csv');
GO

-- 1. Scalar subquery: paid above their own department's average
-- Expect: Alice 5000 101 | Carol 7000 102 | Eve 4000 103
-- [SKIP]
SELECT emp.last_name, emp.salary, emp.department_id
FROM #employees emp
WHERE emp.salary > (
    SELECT AVG(peer.salary)
    FROM #employees peer
    WHERE peer.department_id = emp.department_id
)
ORDER BY emp.employee_id;
GO

-- 1, without correlation: work out each average once, then join
WITH dept AS (
    SELECT department_id AS dept_id, AVG(salary) AS average
    FROM #employees
    GROUP BY department_id
)
SELECT emp.last_name, emp.salary, emp.department_id
FROM #employees emp
JOIN dept ON emp.department_id = dept.dept_id
WHERE emp.salary > dept.average
ORDER BY emp.employee_id;
GO

-- 2. EXISTS: employees who manage somebody
-- Expect: 3 Carol Manager 102 | 5 Eve HR 103
-- [SKIP]
SELECT mgr.employee_id, mgr.last_name, mgr.job_id, mgr.department_id
FROM #employees mgr
WHERE EXISTS (
    SELECT 1
    FROM #employees report
    WHERE report.manager_id = mgr.employee_id
)
ORDER BY mgr.employee_id;
GO

-- 2, without correlation
SELECT employee_id, last_name, job_id, department_id
FROM #employees
WHERE employee_id IN (SELECT manager_id FROM #employees)
ORDER BY employee_id;
GO

-- 3. NOT EXISTS: departments with no staff
-- Expect: 104 Marketing | 105 Finance
-- [SKIP]
SELECT dept.department_id, dept.department_name
FROM #departments dept
WHERE NOT EXISTS (
    SELECT 1
    FROM #employees emp
    WHERE emp.department_id = dept.department_id
)
ORDER BY dept.department_id;
GO

-- 3, without correlation: a LEFT JOIN that finds nobody
SELECT dept.department_id, dept.department_name
FROM #departments dept
LEFT JOIN #employees emp ON dept.department_id = emp.department_id
WHERE emp.employee_id IS NULL
ORDER BY dept.department_id;
GO

-- 4. UPDATE: set department 101 salaries to the department average
-- Expect: Alice and Bob both 4750, everyone else unchanged
--
--   UPDATE #employees
--   SET salary = (
--       SELECT ROUND(AVG(peer.salary), 2)
--       FROM #employees peer
--       WHERE peer.department_id = #employees.department_id
--   )
--   WHERE department_id = 101;
--
-- The subquery must read pre-update values. An engine that updates rows in place
-- while reading them gives Bob 4625 instead (SQLite does this).
--
-- sql-cli only reads, so this selects what the table would hold afterwards.
-- [SKIP]
SELECT employee_id, last_name,
    CASE WHEN department_id = 101 THEN (
        SELECT ROUND(AVG(peer.salary), 2)
        FROM #employees peer
        WHERE peer.department_id = #employees.department_id
    ) ELSE salary END AS salary
FROM #employees
ORDER BY employee_id;
GO

-- 4, without correlation: a window function
WITH paid AS (
    SELECT employee_id, last_name, department_id, salary,
        AVG(salary) OVER (PARTITION BY department_id) AS average
    FROM #employees
)
SELECT employee_id, last_name,
    CASE WHEN department_id = 101 THEN ROUND(average, 2) ELSE salary END AS salary
FROM paid
ORDER BY employee_id;
GO

-- 5. DELETE: remove employees whose department is Sales
-- Expect: Alice and Bob removed, 4 rows remain
--
--   DELETE FROM #employees
--   WHERE EXISTS (
--       SELECT 1
--       FROM #departments dept
--       WHERE dept.department_id = #employees.department_id
--         AND dept.department_name = 'Sales'
--   );
--
-- As above, this selects the rows that would remain.
-- [SKIP]
SELECT *
FROM #employees
WHERE NOT EXISTS (
    SELECT 1
    FROM #departments dept
    WHERE dept.department_id = #employees.department_id
      AND dept.department_name = 'Sales'
)
ORDER BY employee_id;
GO

-- 5, without correlation
SELECT *
FROM #employees
WHERE department_id NOT IN (
    SELECT department_id FROM #departments WHERE department_name = 'Sales'
)
ORDER BY employee_id;
GO
