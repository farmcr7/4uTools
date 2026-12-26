# Dependency and attribution review

The [generated inventory](dependencies.json) lists 391 distinct locked npm and Cargo package versions from the two desktop target graphs, including build tools and optional npm entries. Run `node scripts/inventory.mjs` after a dependency change. Consult package-lock.json and src-tauri/Cargo.lock for resolution and integrity records. License strings are package declarations. Presence in the inventory does not imply a binary ships with that component.

| Component | Origin and review |
|---|---|
| Tauri, its CLI and JS API | [Tauri](https://github.com/tauri-apps/tauri), MIT or Apache-2.0. Preserve license and attribution for the chosen terms. |
| React and React DOM | [React](https://github.com/facebook/react), MIT. Preserve copyright and permission notice. |
| TypeScript and Vite | [TypeScript](https://github.com/microsoft/TypeScript), Apache-2.0. [Vite](https://github.com/vitejs/vite), MIT. Build-time dependencies. |
| Rust services | rusqlite with bundled SQLite, sha2, tempfile, uuid, rfd, serde, windows and libc. Review exact terms in the inventory. [SQLite](https://www.sqlite.org/copyright.html) is public domain. |
| OS components | WebView2, WPD, GTK/WebKitGTK and GVFS are platform dependencies. Verify runtime redistribution terms for each installer. |
| adb and fastboot | [Google Platform Tools](https://developer.android.com/tools/releases/platform-tools). User installation subject to Android SDK terms. No redistribution approval. |
| AAPT2 | [Android Build Tools](https://developer.android.com/tools/aapt2). User installation only. |
| scrcpy | Genymobile and contributors. The [v5.0.1 source license](https://github.com/Genymobile/scrcpy/blob/v5.0.1/LICENSE) is Apache-2.0. This corrects the former GPL attribution in the architecture document. Separately supplied FFmpeg, SDL, codecs, server and other binaries require their own provenance and license review. No scrcpy binary is included. |

The inventory includes MPL-2.0 components cssparser, cssparser-macros, dtoa-short, option-ext and selectors. Determine which covered files ship and provide corresponding source and notices as applicable. Preserve both licenses for conjunctive expressions including brotli and dpi. Account for Unicode data, LLVM exceptions, BSD and other permissive notices. Before redistribution collect the exact license texts, copyright notices, source offers and any installer-specific notices from the final payload. The current inventory is a review aid and does not complete this gate.

The repository has no project-level LICENSE grant. Maintainer approval of the project license and copyright authority is required before representing these sources as licensed for downstream redistribution. No new license grant is made here.

## Collecting notices

Run `node scripts/collect-notices.mjs` after inventory generation. It reads top-level notice files from resolved Cargo packages and installed npm packages and writes a local review set under src-tauri/target/release/review. The Windows run collected 547 documents. REVIEW-REQUIRED.txt lists 70 package versions without a local top-level notice, including 62 npm entries such as uninstalled platform variants. The eight Cargo items are alloc-stdlib, dlopen2, dlopen2_derive, libappindicator-sys, selectors, webview2-com, webview2-com-sys and webview2-com-macros. The collector now writes SUPPLEMENTAL-REFERENCES.txt with 70 references and fails for an unmapped gap. The [upstream map](licenses/sources.json) records Git blob IDs for four local texts. These match the published crate revisions for Dropbox alloc-stdlib, dlopen2 and its derive crate, and the two WebView2 revisions. The fsevents text matches its v2.3.3 tag. The other Cargo references pair the selectors source header with MPL 2.0 text and match libappindicator-sys to its parent at the identical commit. The remaining 61 npm entries reference the version-matched esbuild, Rollup and Tauri CLI packages. Review optional native components individually before redistribution. The dlopen2 copyright lines contain upstream author contact details as part of the unmodified license notice. Review nested licenses, bundled native sources and the final shipped subset independently. Do not equate absence from the top-level scan with absence of a license.
