# Install htconv

## Requirements

- Go 1.24 or later (the `go` line of [go.mod](go.mod)).
- No C compiler. The package is pure Go.

## Add the module

```sh
go get ricemath.com/ht-conv@latest
```

To use a fixed version, give the version:

```sh
go get ricemath.com/ht-conv@v0.1.1
```

Import the package:

```go
import "ricemath.com/ht-conv"
```

## Check the install

```go
package main

import (
	"fmt"

	htconv "ricemath.com/ht-conv"
)

func main() { fmt.Println(htconv.Version) }
```

## Direct access

With `GOPROXY=direct`, use Go 1.25 or later. The ricemath.com go-import page names the `go/` folder of the repository. Go reads that form from version 1.25.

## Offline builds

Run `go mod vendor` while you have network access. Then build with the `vendor` folder.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-ht-conv
cd ricemath-ht-conv/go
go test ./...
```

The tests that need the files of the repository run only in a clone.

## For maintainers: the cgo package

The folder `cgo/` holds an optional package. It builds only with cgo and the build tag `ricemath_capi`. It needs the Rust static library. See https://github.com/ricemath/ricemath-ht-conv/blob/HEAD/docs/go.md.
