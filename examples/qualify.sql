-- #! ../data/sales_data.csv
-- QUALIFY clause: Snowflake-style filtering on window function results
--
-- QUALIFY allows filtering on window function results without nested subqueries.
-- It can name a SELECT alias, or use a window function directly.

-- Example 1: Top 3 sales per region
SELECT
    region,
    sales_amount,
    ROW_NUMBER() OVER (PARTITION BY region ORDER BY sales_amount DESC) AS rn
FROM sales_data
QUALIFY rn <= 3
ORDER BY region, rn;
GO
