# @moodbar/wasm

WebAssembly bindings for moodbar analysis and rendering.

**No audio decode** — the browser (or host) decodes audio to mono `Float32Array` PCM. Calls `moodbar-analysis` directly; options JSON is parsed via `moodbar-bindings-schema`.

## Install

```bash
npm install @moodbar/wasm
```

## Usage

The package is built with `wasm-pack --target bundler`: it has no default `init` export and no `init()` call. The `.wasm` file is loaded through an ESM import, so the module is ready once the import resolves.

```js
import { analyze, analyze_with_options, svg, png, raw_rgb } from "@moodbar/wasm";

const sampleRate = 44_100;
const pcm = new Float32Array(sampleRate).fill(0);

const analysis = analyze(pcm, sampleRate);

// or with JSON options (GenerateOptionsPatch fields)
const tuned = analyze_with_options(pcm, sampleRate, {
  normalize_mode: "GlobalPeak",
  max_target_frames: 1500,
});

const svgMarkup = svg(analysis, {
  width: 600,
  height: 64,
  shape: "SplitStacked",
});

const pngBytes = png(analysis, { width: 600, height: 64, shape: "SplitStacked" });

const legacyBytes = raw_rgb(analysis);
```

## Bundlers

- webpack 5: set `experiments: { asyncWebAssembly: true }`.
- Vite: add `vite-plugin-wasm` (and `vite-plugin-top-level-await` for older build targets) to `plugins`.

## Node

Run scripts as ESM (`.mjs`). Node versions that still gate `.wasm` imports need `node --experimental-wasm-modules script.mjs`; Node 26 runs without the flag. Node prints an `ExperimentalWarning` about WebAssembly modules either way.

## Svg `shape` values

`Strip`, `Waveform`, `SplitStacked`, `SplitWaveform`, `SplitLanes`, `SplitCentrifugal`, `SplitOverlapping` (PascalCase in JSON options).

Split SVG output includes CSS classes (`mood-low`, `mood-mid`, `mood-high`) for styling.

## Related crates

- [`moodbar-analysis`](https://crates.io/crates/moodbar-analysis) — Rust DSP/render core
- [`moodbar-bindings-schema`](https://crates.io/crates/moodbar-bindings-schema) — option patch types
