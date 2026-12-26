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

The maintainer approved [MIT](../LICENSE) for 4uTools contributors in 2026. Preserve the copyright and permission notice in copies and substantial portions. The application shows the original English license in About and includes LICENSE.txt in its resources. Third-party code, notices, Android tools and dependencies retain their own terms.

## Collecting notices

Run `node scripts/collect-notices.mjs` after inventory generation. It reads top-level notice files from resolved Cargo packages and installed npm packages and writes a local review set under src-tauri/target/release/review. The Windows run collected 547 documents. REVIEW-REQUIRED.txt lists 70 package versions without a local top-level notice, including 62 npm entries such as uninstalled platform variants. The eight Cargo items are alloc-stdlib, dlopen2, dlopen2_derive, libappindicator-sys, selectors, webview2-com, webview2-com-sys and webview2-com-macros. The collector now writes SUPPLEMENTAL-REFERENCES.txt with 70 references and fails for an unmapped gap. The [upstream map](licenses/sources.json) records Git blob IDs for four local texts. These match the published crate revisions for Dropbox alloc-stdlib, dlopen2 and its derive crate, and the two WebView2 revisions. The fsevents text matches its v2.3.3 tag. The other Cargo references pair the selectors source header with MPL 2.0 text and match libappindicator-sys to its parent at the identical commit. The remaining 61 npm entries reference the version-matched esbuild, Rollup and Tauri CLI packages. Review optional native components individually before redistribution. The dlopen2 copyright lines contain upstream author contact details as part of the unmodified license notice. Review nested licenses, bundled native sources and the final shipped subset independently. Do not equate absence from the top-level scan with absence of a license.

## Distribution decision gate

Run `node scripts/inventory.mjs --check` then `node scripts/collect-notices.mjs` after a locked install. The [per-version register](licenses/clearance.json) covers all 402 registry crates and 84 npm versions in the locks. Every row specifies a versioned upstream archive, integrity value, declared and selected terms, platform scope, decision and evidence. These are engineering decisions for an unmodified private evaluation. They confer no independent legal approval. The review owner is the release maintainer.

* **include-notices** covers 206 distinct potential runtime versions across [146 Windows, 184 Linux and four frontend entries](runtime-candidates.json). The digest covers the collected sections for each component. Include the notices for both platforms. Cross-check generated code, native inputs and actual binary contents before approval.
* **exclude-build-or-optional** covers 185 versions in the target inventory. **exclude-other-target** covers 95 additional lock entries. Do not redistribute these under this decision. Reclassify any code copied from build tools, platform variants or procedural macros if found in a final payload.
* `--proposal` writes only to the ignored review directory. Inspect new terms, compare exact texts and platform graphs and review exclusions before updating the tracked register. An unexpected license, lost notice, stale digest or missing entry blocks packaging. The checks compare markers and hashes. They cannot establish copyright ownership or detect every embedded third party.
* `node scripts/collect-notices.mjs --release` additionally checks the [native register](licenses/native.json). Conditional and pending records both block distribution. For each bundled item require an accountable reviewer's identity and evidence specific to the final payload before marking it approved. External records require verifying absence. Never change statuses simply to get a pass.

## Terms applied to each chosen expression

Each included row is conditionally eligible only if all applicable obligations below are met. Preserve separate attributions and every conjunct of an AND expression. Review changes, patents, brand use and additional source notices before redistribution. Escalate modified components, exceptions, missing grants or unclear provenance for separate review.

| Selected grant | Distribution conditions and modification policy |
|---|---|
| [MIT](https://opensource.org/license/mit), [ISC](https://opensource.org/license/isc-license-txt) | Include applicable copyright and permission text with copies. Preserve disclaimers and downstream notices. |
| [BSD-3-Clause](https://opensource.org/license/bsd-3-clause) | Carry copyright, conditions and disclaimer into source and binary documentation. No endorsement. |
| [Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0) | Include the license, applicable notices and attribution. Mark changed files and observe patent provisions. The LLVM exception entry is excluded from the shipping graph. Re-review before use. |
| [Unicode-3.0](https://www.unicode.org/license.txt) | Supply copyright and permission notice in copies or accompanying documentation. Avoid promotional use of names. Include nested Unicode tables. |
| [Zlib](https://opensource.org/license/zlib), [CC0](https://creativecommons.org/publicdomain/zero/1.0/) | For zlib preserve source notice, identify altered sources and credit original authorship accurately. Retain the CC0 dedication and fallback text. No trademark grant assumed. |
| [MPL-2.0](https://www.mozilla.org/en-US/MPL/2.0/FAQ/) | Include the license, retain notices, make covered source including any modifications available under MPL and tell recipients how to obtain it. The sole runtime candidate is [option-ext 0.2.0](https://crates.io/crates/option-ext/0.2.0). THIRD-PARTY-NOTICES.txt includes the source URL, original manifest and both Rust sources. Reconfirm exact coverage with the shipped executable. |

## Native review for 0.9.0

- Matched the static x64 loader in webview2-com-sys against [Microsoft's SDK](https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.3800.47) byte-for-byte. The collector checks that library, SDK license, SDK notice and both installers' license texts. The [WebView2 runtime](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution) is a prerequisite. It is neither included nor fetched by the installer.
- The [NSIS](https://nsis.sourceforge.io/License) build selects zlib. The installer uses the x86-Unicode Tauri plug-in. Verify the actual stub, plug-in dependencies and compiled payload before distribution. The local MSI Binary table contains WixUIWixca and UI resources. WixUIValidatePath and WixUIPrintEula are present. Resolve [MS-RL section 3](https://opensource.org/license/ms-rl) for the corresponding [WiX 3.14.1 sources](https://github.com/wixtoolset/wix3/releases/tag/wix3141rtm) and covered files, or change packaging and repeat review. A copy of the license alone is insufficient evidence.
- Check compiler runtimes and linked native objects on clean builders, including bundled SQLite, Rust standard library, MSVC and Linux distribution libraries. The Linux libdbus-sys graph uses system D-Bus. Android SDK executables and scrcpy stay external under [Google terms](https://developer.android.com/studio/terms) and the [scrcpy license](https://github.com/Genymobile/scrcpy/blob/v5.0.1/LICENSE). No Android or media distribution grant is assumed.

## Final binary evidence

The release verifier permits external status only for Android tools and system libraries. A change to that boundary requires code review. Once conditional and pending entries are actually resolved, stage copies of the final packages privately in src-tauri/target/release/review/final as setup.exe, installer.msi and desktop.deb. Every native entry, including exclusion attestations, must include nonempty reviewer and evidence strings, an artifacts object mapping these three names to their lowercase SHA-256 values, and notices set to the SHA-256 of the current LF-normalized runtime notices. The release check compares actual bytes. It does not authenticate a reviewer or replace examination of code and sources. Recheck after signing. No attestations have been manufactured.
