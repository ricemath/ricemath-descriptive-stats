I will inspect the plan, header, existing language bindings, and Java tooling.
I will implement the Java FFM binding, plain Java tests, and user page within the task scope.
I will run focused Java checks and the repository gate, recording results and blockers here.
The initial Java contract test fails because Stats is absent; Java 25 can target release 22. The header has no callbacks. Implemented the loader and per-call memory/error support next.
Generated all typed statistical downcalls from the repository header. The first strict compile exposed restricted-FFM warnings on Java 25; checking the compiler native-access flag before choosing the portable gate command.
The native mean call now passes with strict compilation. Added full f64/f32 fixture replay, all-header coverage, error/mutation checks, and four-thread tests; documenting the API and integrating the gate next.
The Java user page now includes a complete runnable example, error fields, canonical function descriptions, and every C-to-Java mapping. Shared user-page links now point to Java. Running strict compilation, replay, page checks, and doclint together.
