# Install platesshells

## Requirements

- Go 1.24 or later (the `go` line of `go.mod`).
- No C compiler. The package does not use cgo.

## Install

Get the latest version:

```sh
go get ricemath.com/plates-shells@latest
```

Get a fixed version:

```sh
go get ricemath.com/plates-shells@v0.1.1
```

Import the package:

```go
import "ricemath.com/plates-shells"
```

## Check

```go
package main

import (
	"fmt"

	platesshells "ricemath.com/plates-shells"
)

func main() { fmt.Println(platesshells.Version) }
```

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later. The ricemath.com go-import page names the `go/` folder of the repository, and Go reads it from version 1.25.

## Offline builds

Run `go mod vendor` while you have network access. Then build with `go build -mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-plates-shells
cd ricemath-plates-shells/go
go test ./...
```

Some tests read files outside `go/`. They run only in a clone.
