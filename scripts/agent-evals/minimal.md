Create a Typrest project in the current directory with one template whose ID is `hello`.

It renders a one-page A5 greeting card: the greeting, then the person's name in large type. The name
is a required string. The greeting is one of `Hello`, `Hi`, or `Welcome`, and is `Hello` when left
out. Requests with a missing or wrongly typed name must be rejected.

This is a real payload. The template must accept it:

```json
{ "name": "Ada", "greeting": "Welcome" }
```
