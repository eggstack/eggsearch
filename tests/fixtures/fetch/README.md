# Fetch fixtures

| Fixture | Provenance |
|---------|------------|
| `js_gate.html` | Synthetic: a short page that instructs the reader to enable JavaScript. |
| `js_gate_negative.html` | Synthetic: an ordinary page with no gate instruction. |
| `nextjs-streamed.html` | **Synthetic reconstruction** of a React streaming-SSR response. It is not a live capture and is not presented as one. |

## `nextjs-streamed.html`

The fixture reproduces the shape of a React 18 streaming response: a pending Suspense boundary
(`<!--$?-->`), a `<template id="B:0">` placeholder, the loading fallback, the closing boundary
comment (`<!--/$-->`), a second template placeholder, two `hidden` content segments, and one
inline script that relocates them with `$RC("B:0","S:0")` and `$RS("B:1","S:1")`.

The `id` values, the paragraph text, and the script body are invented for this repository. The
protocol shape is taken from the public React streaming markup.
