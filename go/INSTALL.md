# Install

## Requirements

- Go 1.24 or later (the `go` line of go.mod).
- No C compiler. The package does not use cgo.

## Install the module

```sh
go get ricemath.com/descriptive-stats@latest
```

To use a fixed version, write `@v<version>`. For example: `go get ricemath.com/descriptive-stats@v0.1.1`.

Import the package:

```go
import "ricemath.com/descriptive-stats"
```

## Check the install

```go
package main

import (
	"fmt"

	stats "ricemath.com/descriptive-stats"
)

func main() {
	m, err := stats.Mean([]float64{1, 2, 3})
	fmt.Println(m, err)
}
```

The output is `2 <nil>`.

## GOPROXY=direct

With GOPROXY=direct, use Go 1.25 or later. The ricemath.com go-import page names the go/ folder of the repository. Go reads that from version 1.25.

## Offline builds

Run `go mod vendor` in your application. Then build with `-mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-descriptive-stats
cd ricemath-descriptive-stats/go
go test ./...
```

The repository-only tests run only in a clone.

## For maintainers

This module has no cgo package. If a cgo package is added in go/cgo, it uses the build tag `ricemath_capi`.
