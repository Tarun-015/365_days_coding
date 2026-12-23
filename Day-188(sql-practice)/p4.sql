-- Find Each Customer's First Order and Days Until Their Second Order

-- Table: Orders(order_id, customer_id, order_date, amount)

WITH ranked AS (
    SELECT customer_id,
           order_date,
           ROW_NUMBER() OVER (PARTITION BY customer_id ORDER BY order_date) AS rn
    FROM Orders
)
SELECT f.customer_id,
       f.order_date AS first_order,
       s.order_date AS second_order,
       JULIANDAY(s.order_date) - JULIANDAY(f.order_date) AS days_between
FROM ranked f
LEFT JOIN ranked s
       ON s.customer_id = f.customer_id AND s.rn = 2
WHERE f.rn = 1;
-- Note: JULIANDAY is SQLite. In MySQL use DATEDIFF(s.order_date, f.order_date);
-- in PostgreSQL use s.order_date - f.order_date.
