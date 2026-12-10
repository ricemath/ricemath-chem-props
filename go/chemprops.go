package chemprops

// Version is the library version shared with the Rust crate.
const Version = "0.1.1"

// Float accepts both floating-point types and types defined from them.
type Float interface{ ~float32 | ~float64 }
