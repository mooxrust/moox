---
impact: major
---

Orders carry a due time and an attempt count. `pending` is replaced by `take_due`, which reserves the orders it returns. Consumers must call `take_due` instead and run the new migration. Orders without a result back off, and every result is due again after 30 days.
