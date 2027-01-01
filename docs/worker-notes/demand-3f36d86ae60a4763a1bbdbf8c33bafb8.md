I will check the 26 Go gaps against existing methods and replay tests.
I will add missing Go behavior or document existing names, preserving the C and Rust APIs.
I will regenerate the Go gap list and run focused Go, coverage, and page checks.
The full gate is reserved for the factory under the session instructions.

Existing-name audit found 21 methods/constructors; five entry points are now implemented. Initial focused tests failed on the missing entry points as expected.
Coverage table now maps the 23 constructor/method names; missing functions have initial passing replay tests. Expanding whole-task field and error checks next.
