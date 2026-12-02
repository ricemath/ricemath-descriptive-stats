I will inspect the existing Fisher and Mann–Whitney Go port and the repository rules.
This attempt addresses the post-check finding: reduce the four task files to at most 400 added lines.
I will preserve the numerical methods and test coverage, then run focused Go tests and the project gate.
The existing port is 693 lines. I identified duplicate Fisher probability walks and will share the traversal; fixture and error replays remain mandatory, with property ports omitted only as needed for the 400-line cap.
