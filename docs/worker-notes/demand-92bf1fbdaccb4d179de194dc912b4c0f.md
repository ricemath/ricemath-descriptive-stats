I will inspect the MATLAB binding and coverage rules for the 30 named C functions.
I will preserve the existing API and use aliases only where the existing binding proves equivalence.
I will add focused MATLAB tests and documentation, then regenerate the language gap list.
I will run focused checks; the full gate is reserved for the factory by the session instructions.
The 29 streaming operations already exist as class constructors and methods; Theil–Sen owns its gateway workspace. I will record aliases and strengthen replay coverage rather than duplicate the API.
The new MATLAB coverage regression failed on running_covariance_init before the documentation change. Added all 30 coverage rows and README calls; building the C static library for direct Octave replay. mw-test cannot run .m files (it passed pytest flags to cargo), so focused Octave tests will be invoked directly.
Coverage now passes and the generated MATLAB gap list dropped the 30 requested names. Extended the existing streaming replay with moments, weighted and covariance accessors, merges, and input errors; compiled the streaming MEX and started runtime and lint checks.
All numeric streaming replay assertions passed; one new negative-weight test expected different error wording, now corrected to the C error field and reason. MATLAB style/lint/metrics and page/checker tests pass; all checked code generators currently match their output.
