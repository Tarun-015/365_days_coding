-- Find Customers Who Never Placed an Order

-- Tables:
-- Customers(customer_id, name)
-- Orders(order_id, customer_id, order_date, amount)

SELECT c.customer_id, c.name
FROM Customers c
LEFT JOIN Orders o ON c.customer_id = o.customer_id
WHERE o.order_id IS NULL;
