// Imported from any template as "/_shared/theme.typ".
#let accent = rgb("#0f766e")

// Two decimals, as money needs them: 95.5 -> "USD 95.50", 300 -> "USD 300.00".
#let money(amount, currency) = {
  let cents = int(calc.round(calc.abs(amount) * 100))
  let fraction = str(calc.rem(cents, 100))
  let sign = if amount < 0 { "-" } else { "" }
  currency + " " + sign + str(calc.quo(cents, 100)) + "." + "0" * (2 - fraction.len()) + fraction
}
