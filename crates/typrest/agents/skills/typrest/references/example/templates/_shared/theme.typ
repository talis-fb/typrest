// Imported from any template as "/_shared/theme.typ".
#let accent = rgb("#0f766e")

#let money(amount, currency) = currency + " " + str(calc.round(amount, digits: 2))
