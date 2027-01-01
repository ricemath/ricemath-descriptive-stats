# Verification finding dispositions after independent recheck

Grade B, 2027-01-01, verification base 4fe38fc82d771f043b69129e000a904763746968.
Current evidence and commands are in report.md, final independent recheck and retained review revalidation.
No numerical implementation change is requested or made by this verification task.

| Finding or statement | Disposition | Proof or reason |
|---|---|---|
| F1 | repaired | Independently confirmed by tests/reexports.rs::all_functions_at_crate_root and PLAN.md decision 10. |
| F2 | repaired | Thirty-six number-type doc lines and scale rounding rules inspected; all 131 doctests pass. |
| F3 | repaired | Python fixture replay independently rerun; details in report.md. |
| F4 | open | Grade B: supply independent route X comparisons for the conditional odds ratio and interval (D2.17) and the seven functions of D2.20-D2.22. The current 678 route X rows cover 23 functions and pass, but do not establish these missing comparisons. |
| F5 | repaired | Independently confirmed: all three tests in tests/buffers.rs pass; fixture counts are twenty scratch, two order and two out. |
| F6 | repaired | Historical continuation tables independently summed to 1469 outcomes, zero untested; documented miss reasons checked and tests/mutants_3_root_functions.rs passes. No new mutation run claimed. |
| F7 | repaired | All 131 doctests pass, including the seven formerly missing function examples. |
| F8 | repaired | Independently reproduced 853 numeric rows; fresh_binding_inputs_cover_ten_per_function passes without ignore. C replays 850 callable rows; Go checks 853 rows within one ulp. WebAssembly also replays 850 callable rows with equal bits, and Python replays all 853 with identical Rust bits. |
| API tool | open | Tooling limit: cargo public-api --version still exits 101, no such command. No installation or network access attempted; root-export tests remain available. This optional tool does not lower the grade independently. |
| D2.20-D2.22 | open | Grade B, included in F4: correlation tests, weighted quantiles and corrected weighted variances have no route X fields in the current fresh stream. Route O passes. |
| D6.4 historical | repaired | Superseded absence of examples rechecked by the 131 passing doctests. |
| D7.7 historical | repaired | Superseded absence of buffer errors rechecked through tests/buffers.rs and buffers.tsv. |
| F9 | open | Grade B: expand and verify the required fresh counts in D2.1 (twenty per type), D2.4 (forty per quantile type), D2.5 (fifty samples) and D2.19 (a hundred pairs). Current counts are ten each or ten per type. Preserve existing bounds and generate every reference value. |
| F10 | open | Grade B: independently compute the oracle on f32-rounded inputs for every function and the required twenty inputs per function (D2.23); extend the rounded-input f32/f64 property beyond its nine selected functions (D4.20). |

These open numerical verification limits can use permitted exact arithmetic and
approved numpy/scipy/mpmath value calls. None needs an impermissible source.
The absence of new external documentation does not establish a source comparison;
no external page was read and no unavailable source is claimed as evidence.

The factory must run tools/gate.sh on the final head. The full-gate acceptance
criterion remains pending; this recheck does not replace it with focused results.
The existing tests/sverif_followups.rs accounting check retains every original
finding and superseded no statement. The grade check in tests/sverif.rs verifies
that the report ends with the lowest current open grade and the assigned base.
