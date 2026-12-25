Start: checking whether Rust running quantile/histogram types exist on base (dependency RS is in-progress).
Plan: pure-Go port (Go has no cgo) of Rust RunningHistogram/QuantileSketch into go/streaming_quantiles.go + PushSliceSkipping for 4 old types; tests in go/; feature file + bdd step file; docs/go.md.
