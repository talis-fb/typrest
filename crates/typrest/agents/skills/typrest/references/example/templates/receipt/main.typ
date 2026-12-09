#import "/_shared/theme.typ": accent, money

#let data = json(bytes(sys.inputs.data))

#set page(paper: "a5", margin: 1.5cm)
#set text(font: "Libertinus Serif", size: 11pt)

#text(size: 20pt, weight: "bold", fill: accent)[Receipt #data.number]

Received from *#data.customer.name*

// The startup check renders with empty values: `items` is `()` and strings are `""`.
#let total = data.items.map(item => item.quantity * item.unit_price).sum(default: 0)

#table(
  columns: (1fr, auto, auto),
  table.header[*Item*][*Qty*][*Price*],
  ..data.items.map(item => (
    item.name,
    str(item.quantity),
    money(item.unit_price, data.currency),
  )).flatten(),
)

*Total:* #money(total, data.currency)

#if data.notes != "" [
  #emph(data.notes)
]
