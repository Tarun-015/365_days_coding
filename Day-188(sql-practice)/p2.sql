-- Month-over-Month Revenue Change Using LAG

-- Table: Orders(order_id, customer_id, order_date, amount)

WITH monthly AS (
    SELECT SUBSTR(order_date, 1, 7) AS month,
           SUM(amount) AS revenue
    FROM Orders
    GROUP BY SUBSTR(order_date, 1, 7)
)
SELECT month,
       revenue,
       LAG(revenue) OVER (ORDER BY month) AS prev_revenue,
       ROUND(100.0 * (revenue - LAG(revenue) OVER (ORDER BY month))
             / LAG(revenue) OVER (ORDER BY month), 1) AS pct_change
FROM monthly
ORDER BY month;
