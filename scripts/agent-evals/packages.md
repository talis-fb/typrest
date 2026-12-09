Create a Typrest project in the current directory with one template whose ID is `sales-chart`.

It renders an A4 page with the title and period, a bar chart of the series drawn with a Typst
Universe package, and a table of the values with their total. `title`, `period`, and `series` are
required, and each series entry has a string `label` and a number `value`: requests that break this
must be rejected.

This is a real payload. The template must accept it:

```json
{
  "title": "Regional Sales",
  "period": "Q3 2026",
  "unit": "k USD",
  "series": [
    { "label": "North", "value": 128.5 },
    { "label": "South", "value": 94 },
    { "label": "East", "value": 151.2 },
    { "label": "West", "value": 76.8 },
    { "label": "Online", "value": 203 }
  ]
}
```
