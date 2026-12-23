-- Share of Each Product in Its Category's Total Sales

-- Table: Sales(product, category, amount)

SELECT product,
       category,
       amount,
       ROUND(100.0 * amount / SUM(amount) OVER (PARTITION BY category), 1) AS pct_of_category
FROM Sales
ORDER BY category, pct_of_category DESC;
