# @ricemath/ht-conv

JavaScript wrapper of the ricemath-ht-conv WebAssembly module: heat transfer convection
correlations. The package holds the `.wasm` file; the wrapper itself computes nothing.

```sh
npm install @ricemath/ht-conv
```

Node 22 or later:

```js
import { load, HEAT_FLOW } from '@ricemath/ht-conv';

// With no argument, load() reads the htconv.wasm file of the package.
const htconv = await load();

// Dittus-Boelter Nusselt number, Re = 1e5, Pr = 0.7, fluid heated.
const { value, outOfRange } = htconv.f64.dittusBoelterNusselt(1e5, 0.7, HEAT_FLOW.TO_FLUID);
console.log(value, outOfRange);
```

`load(bytes)` also takes the module bytes or a compiled `WebAssembly.Module`. In a browser,
`load()` fetches `htconv.wasm` next to `htconv.js`.

All functions, error kinds and range flags: [docs/wasm.md](https://github.com/ricemath/ricemath-ht-conv-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE.
