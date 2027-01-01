I will check the 23 COBOL interfaces against the existing copybooks, documentation, and replay tests.
I will add the missing CALL declarations and documentation in the existing COBOL style, retaining existing tests where sufficient.
I will regenerate the COBOL gap list and any affected generated pages, then run focused gate checks.
The full gate is reserved for factory validation as required by the session instructions.
The existing streaming replay covers several moment and weighted calls; version is already tested in rejected.cob. I added a regression test for all 23 documented CALL forms and started the focused C library build.
