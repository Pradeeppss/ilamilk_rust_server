curl -i -X POST http://localhost:3000/consumers \
  -H "Content-Type: application/json" \
  -d '{
    "name": "teacher",
    "house_name": "kunnath",
    "identification": "kunninmel",
    "amount_unit": 1,
    "discount_per_unit": 0,
    "discount_per_day": 0,
    "added_date": "2026-11-29T14:45:38.254Z"
  }'