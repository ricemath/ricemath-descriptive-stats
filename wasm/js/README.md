# @ricemath/stats

Statistics in WebAssembly. The module is built from the `ricemath-stats` Rust crate; this package is a thin
JavaScript wrapper that only moves numbers in and out of the module. All computation is in the module.

## Install

```sh
npm install @ricemath/stats
```

Node 22 or later.

## Use from Node

```js
import { load, StatsError } from "@ricemath/stats";

const m = await load(); // loads the stats.wasm file of this package
console.log(m.f64.mean([1.25, 2.5, 4.75, 8.125, 9]));
try {
  m.f64.mean([1, Number.NaN]);
} catch (e) {
  if (e instanceof StatsError) console.log(e.code, e.input, e.reason);
}
```

`load(bytes)` also takes the bytes of a module or a compiled `WebAssembly.Module`. In a browser, `load()`
fetches `stats.wasm` next to `stats.js`.

## Documentation

The functions, arguments, error codes and the module ABI are in
[docs/wasm.md](https://github.com/ricemath/ricemath-stats-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
