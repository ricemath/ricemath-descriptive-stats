package stats

// Version is the library version, matching the Rust crate.
const Version = "0.1.1"

// Float permits the two floating-point types and types with those underlying types.
type Float interface{ ~float32 | ~float64 }
