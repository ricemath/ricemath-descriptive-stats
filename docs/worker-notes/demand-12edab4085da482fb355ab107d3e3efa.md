I will inspect the plan, header, existing language bindings, and Java tooling.
I will implement the Java FFM binding, plain Java tests, and user page within the task scope.
I will run focused Java checks and the repository gate, recording results and blockers here.
The initial Java contract test fails because Stats is absent; Java 25 can target release 22. The header has no callbacks. Implemented the loader and per-call memory/error support next.
Generated all typed statistical downcalls from the repository header. The first strict compile exposed restricted-FFM warnings on Java 25; checking the compiler native-access flag before choosing the portable gate command.
The native mean call now passes with strict compilation. Added full f64/f32 fixture replay, all-header coverage, error/mutation checks, and four-thread tests; documenting the API and integrating the gate next.
The Java user page now includes a complete runnable example, error fields, canonical function descriptions, and every C-to-Java mapping. Shared user-page links now point to Java. Running strict compilation, replay, page checks, and doclint together.
- 2026-12-22T17:29:42Z launcher: no commit for 60 s; 363 s elapsed. Files changed so far: AGENTS.md, README.md, docs/ada.md, docs/c-api.md, docs/excel.md, docs/matlab.md, docs/pages/functions.md, docs/pages/under-construction.md, docs/perl.md, docs/worker-notes/demand-12edab4085da482fb355ab107d3e3efa.md, go/README.md, java/README.md.
Full fixture replay passes: 3077 double and 3066 float rows. All 75 header functions map to Java; four-thread checks, error survival, array updates, pages, and doclint pass. Started the full gate and added 22 direct-C comparisons for the other operations plus loader subprocess tests.
