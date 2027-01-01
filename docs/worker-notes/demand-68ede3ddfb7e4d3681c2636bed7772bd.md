I will inspect the repository plan and the failing docs overview test, then identify which generated or joined page content lost the expected bullets.
I will make only a scoped documentation correction, run the focused test and applicable lint checks, and record outcomes here.
The focused test reproduced the failure: the number type examples counted as action bullets. I moved the existing number type block after the list and before the “Who uses it” subsection, preserving its text and all headings.
