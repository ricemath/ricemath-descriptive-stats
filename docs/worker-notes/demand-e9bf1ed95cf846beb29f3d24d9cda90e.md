Start: checking whether Rust running quantile/histogram types exist on base (dependency RS is in-progress).
Plan: pure-Go port (Go has no cgo) of Rust RunningHistogram/QuantileSketch into go/streaming_quantiles.go + PushSliceSkipping for 4 old types; tests in go/; feature file + bdd step file; docs/go.md.
Wrote go/streaming_quantiles.go + _test.go, focused tests pass. Next: full go test, docs/go.md, missing lists.
Docs added; no per-language missing lists exist on this base (nothing to change). Done.
