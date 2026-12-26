# Injectra

**Retrofitting extensibility into Web-based desktop applications.**
**为基于 Web 的桌面应用补充可复用的扩展能力。**

[English](README.md) · [简体中文](README.zh-CN.md) · [Usage & Agent Guide](docs/usage-and-agent-guide.md) · [Paper](https://arxiv.org/abs/2611.20713) · [Documentation](docs/README.md) · [Validation matrix](docs/compatibility/current-matrix.md)

Injectra is a **Rust CLI and reusable injection infrastructure** for adding user-provided JavaScript, HTML, and CSS to accessible desktop Web UI contexts. It separates application access from enhancement logic, so payload authors can reuse discovery, target binding, execution, incremental iteration, and diagnostics instead of rebuilding an integration stack for every enhancement.

Use your existing editor and inspect the result **inside the real application**. Injectra provides the access and execution machinery; payload authors remain responsible for selectors, application-specific behavior, rerendering, and side effects.

## Paper and citation

Qin Sun (2026). *Injectra: Retrofitting Extensibility into Web-Based Desktop Applications*. arXiv:2611.20713 [cs.SE].

[Read the paper on arXiv](https://arxiv.org/abs/2611.20713) · [PDF](https://arxiv.org/pdf/2611.20713) · [BibTeX](https://arxiv.org/bibtex/2611.20713) · [DOI](https://doi.org/10.48550/arXiv.2611.20713)

Use **Cite this repository** to copy the paper citation. When reporting results obtained with the software, also record the Git commit or tag you used. [Citation metadata](CITATION.cff)

## What Injectra provides

| Capability | Purpose |
| --- | --- |
| Runtime injection | Discover a running application (`web_ready_cdp` / `web_ready_bidi` via loopback TCP port probing), wait for its engine or CDP endpoint with `session wait`, then filter pages with `targets` (`--url-exact`/`--url-prefix`/`--url-glob`/`--url-exclude-glob`/`--title-exact`/`--title-contains`/`--title-glob`/`--context`/`--ignore-case`). CDP and Gecko BiDi support frame selection. Optional routes include Windows WebView2 (STA thread marshaling and `get_DocumentTitle`), Electron Gadget, WKWebView and Windows MSVC V8, each with its own prerequisites. |
| Session and recipe lifecycle | Use `preload` within an explicit session. Use `recipe compile`, `recipe verify` and `recipe run` to execute full stateless lifecycles (`apply`/`preload`/`remove`/`list`/`eval`/`state`, plus in-run `bind_as` → `target_alias` identity re-verification) across launches without saving transient process, port or page IDs. |
| Lightweight pre-runtime & cross-engine `dev` | Prepare a **derived application copy** with a small Bootstrap entry (`prepare` / `dev --artifact`), or attach zero-repackage runtime `dev` (`--port` / `--backend gecko-bidi|webview2|electron-gadget|webkit`) with external-cache lock/journal isolation and zero-idle Frida polling. Editing a payload does not require preparing the application again; blocked static paths return structured `reason_codes` and `suggested_routes`. |
| One shared Web runtime | Load JS/HTML/CSS, replace an existing Bundle with the same ID, and expose owned-node removal and registered cleanup callbacks across Web backends. |
| Explicit execution feedback | Preserve target identity, emit `observed`/`rejected_by`/`samples` selector diagnostics on zero-match, and distinguish `NotExecuted`, `Executed`, and `Unknown`. Uncertain results are not automatically replayed. |
| Replaceable access mechanisms | Separate protocols, host layouts, platform operations, and execution domains; detect `Electron` (including Fuse v1 bits), `QtWebEngine`, `CEF`/`JCEF`, `NW.js`, `CustomChromium`, `Gecko`, and system WebViews via generic structural/PE-import/binary markers rather than application-brand branches. |

**Two timings, one execution path:** runtime connects to an already accessible application; pre-runtime prepares an entry before a development instance starts. Pre-runtime page updates then reuse the Web contracts and shared runtime.

## Architecture

```mermaid
flowchart TD
    CLI["Rust CLI"] --> APP["Application use cases / dev loop"]
    CLI --> RECIPE["HostRecipe + PayloadBinding"]
    RECIPE --> APP
    CLI --> WAIT["session wait"]
    WAIT --> HOST["Host readiness"]
    APP --> SELECT["Target selection"]
    SELECT --> WEB
    APP --> RT["Bundle + shared runtime program"]
    RT --> WEB["WebBackend / WebSession"]
    WEB -.-> PRELOAD["Session preload (supported top-level pages)"]
    WEB --> CDP["CDP (main & subframes)"]
    WEB --> GECKO["Gecko BiDi"]
    WEB --> WV2["WebView2 (Windows x64)"]
    WEB --> GADGET["Electron Gadget / V8 bridge"]
    WEB --> WK["WKWebView bridge"]
    WEB --> BOOT["Bootstrap channel"]
    CLI --> PREP["prepare: host / resource format / platform"]
    PREP --> COPY["Derived development app"]
    COPY --> BOOT
    CDP --> PAGE["Selected real application page / frame"]
    GECKO --> PAGE
    WV2 --> PAGE
    GADGET --> PAGE
    WK --> PAGE
    BOOT --> PAGE
```

The common `core` contains identity, capabilities, errors, and execution certainty without assuming a page, JavaScript, or JSON. The `web` domain owns page execution; the separate `native` domain defines process/address and memory-operation contracts. **General native process-memory access is not implemented.** Platform and host preparation remain outside the domain-independent core. See the [execution-domain boundaries](docs/architecture/boundaries.md) and [code map](docs/architecture/code-map.md).

## Implementation and validation scope

| Area | Current evidence and boundary |
| --- | --- |
| macOS | Apple Silicon only. CDP, Electron Gadget, and WKWebView have recorded fixture/application results under specific versions and access conditions. Intel Mac is outside the current scope. |
| CLI `prepare` / `dev` | macOS & Windows Electron CommonJS/ESM (`directory`, `asar`, `nested-asar`, `esm`, `esm-asar`) fixtures and commercial hosts (macOS `draw.io`, `Logseq`, `Folo`, `Super Productivity`, `Obsidian`, `Anytype`, `抖音`; Windows `draw.io`, `Folo`, `Logseq`, `Super Productivity`, `Claude`, `Devin`, `VS Code`, `CocosDashboard`), plus Windows `QQ` via `session attach-v8 --bootstrap-output` → `--backend bootstrap` / `dev`. Zero-repackage runtime `dev` verified across CDP (Electron, CustomChromium, CEF, QtWebEngine, NW.js), Gecko BiDi (`Firefox`, `Zen`, `LibreWolf`), Windows WebView2 (5 commercial apps across Tauri, Go/Wails, .NET Blazor Hybrid), ad-hoc macOS WKWebView (`Tiny RDM`), and macOS `electron-gadget` (`Electron 36.4.0`). Unsupported layouts (such as `.jsc` bytecode) are rejected. |
| Trusted Types / CSP | Declarative DOM mounting (`html_mode: "dom"`, blocking `<script>`, `on*`, and `iframe[srcdoc]` with XHTML/XML namespace support), silent `style-src` CSP detection (`style.sheet === null` → `PolicyBlocked`), explicit opt-in `css_mode: "adopted-stylesheet"` and `mount_mode: "shadow"` verified on Chromium Electron 45.2.1 (`trusted-types 'none'` and `style-src 'none'`), Firefox 160.0 (`style-src 'none'`), pure WPF WebView2 (`shadow` + `adopted-stylesheet`), and commercial hosts (macOS `Devin.app`, Windows `Devin`, Windows `Quark`). |
| Windows | **35 of 38 installed applications obtained page-injection evidence** in the recorded `T-043`/`T-044` campaign (combining native CLI/CDP, Gecko test clients, and experimental Bootstrap/V8 routes; preserved read-only without rewriting historical counts). Subsequent formal Windows CLI commercial proofs are recorded separately in `T-088`. |
| Windows gaps | Youku: startup/Widevine dependency failure. Baidu Netdisk and WeCom: Web entry not obtained in the observed native welcome/login state. FlowUs and Manus were skipped separately by user request. |
| [Recipe replay](docs/validation/m6-recipe.md) | CDP replay passed on owned Electron 45.2.1 copies on macOS and Windows (including zero-handle 7-step `bind_as` → `target_alias` lifecycles in M-009/M-010). In the original M-006 campaign (WebView2 Runtime 159.0.4402.55), the independent `webview2` route passed on the Win32 fixture while WinForms failed to connect; in M-009 ([T-143](docs/archive/T-143.md#t-143) / [T-144](docs/archive/T-144.md#m-009)) and M-010 ([T-147](docs/archive/T-147.md#t-147) / [T-149](docs/archive/T-149.md#m-010), WebView2 Runtime 159.0.4402.78), owned Win32, WinForms, and pure WPF WebView2 fixtures all passed zero-CDP multi-op replay with real `ICoreWebView2::get_DocumentTitle`, 33% fewer Frida attaches on recipes (`12→8` / `9→6`, single `eval` `2→1`), fail-fast `Unsupported` on `--context sub-frame` (`0` attaches), 0 ms post-exit wait, and zero leftovers (WinUI 3 remains unverified live because `Microsoft.WindowsAppSDK` is absent on the validation host). See [WebView2 timing and cleanup](docs/validation/m7-webview2-latency.md) and the separate [Electron pipe limitation](docs/dev.md#machine-output). |
| Gecko | Formal Firefox WebDriver BiDi CLI backend (`--backend gecko-bidi`) verified on macOS Firefox 160.0 and Windows x64 Firefox 160.0 (including running-instance `web_ready_bidi` discovery, `session wait --stage web-ready-bidi`, single-run BiDi connection pooling with 1 `session.new`/`session.end` across 5-binding zero-handle `recipe run`, lazy pre-filtered real `document.title` resolution, fail-fast `Unsupported` on `guest-view`, strict `style-src 'none'` + `adopted-stylesheet` / `shadow`, and cross-navigation `preload` with immediate single-slot release on Unix `SIGTERM` and Windows `CTRL_BREAK_EVENT`); Thunderbird Marionette remains a separate test-client path. |
| Linux and native memory | No real-application compatibility claim for Linux; native memory operations remain contract tests using owned buffers. |

These are **version × platform × route × page × validation-contract** results. A DLL, an open port, successful attachment, or a test double is not proof of page execution. Different historical batches are not merged into one experiment; this page does not assert a consolidated macOS success rate.

Start with the [Usage & Agent Guide](docs/usage-and-agent-guide.md), [current matrix](docs/compatibility/current-matrix.md), [M-012 dual-OS 7-engine commercial matrix](docs/validation/m12-commercial-matrix/README.md), [M-011 pre-runtime report](docs/validation/m11-pre-runtime/README.md), and [M-008 desktop application baseline](docs/validation/m8-baseline/README.md).

## Getting started

Tool versions are declared in [mise.toml](mise.toml): Rust **1.93.0** and Node **24.6.0**. Build the Rust CLI with Cargo and a native linker. Node is used for development checks and optional preparation tooling; the compiled CDP CLI does not require Node or Frida.

```sh
git clone https://github.com/sqmw/injectra.git
cd injectra
make build
make run ARGS="--help"

# Or install a standalone release binary (all first-party helpers embedded):
cargo install --path crates/cli --locked
# From a tagged release without cloning:
cargo install --git https://github.com/sqmw/injectra --tag v0.2.0 --locked injectra-cli
```

Default cache root is `${XDG_CACHE_HOME:-$HOME/.cache}/injectra` on Unix and `%LOCALAPPDATA%\injectra` on Windows (`INJECTRA_CACHE_DIR` overrides the cache root; `CARGO_TARGET_DIR` overrides Cargo outputs). Keep runtime data outside the source tree.

### Runtime: discover, select, apply

The CDP examples below use an authorized **loopback** debugging endpoint. Startup plans are read-only. The optional Gadget and WKWebView sessions have separate prerequisites.

```sh
make run ARGS="inspect-app --app PATH --port 9222"
make run ARGS="launch-plan --app PATH --port 9222"
make run ARGS="targets --port 9222"
# Inspect title/URL, then use the exact target ID and an external manifest.
make run ARGS="apply --port 9222 --target PAGE_ID --bundle MANIFEST_PATH"
make run ARGS="list --port 9222 --target PAGE_ID"
make run ARGS="eval --port 9222 --target PAGE_ID --expression 'document.title'"
make run ARGS="remove --port 9222 --target PAGE_ID --id BUNDLE_ID"
# Optional Gadget/WKWebView sessions (after make setup-frida and make setup-gadget):
make run ARGS="session launch --app APP_BUNDLE --route webkit"
make run ARGS="session verify --session SESSION_JSON --route webkit"
# Machine callers can pass --machine for single-line JSON envelopes and certainty exit codes (0/2/3/4/5).
make run ARGS="--machine targets --port 9222"
```

For paths with spaces, invoke the built executable directly with properly quoted arguments. A native Windows CDP build can use PowerShell:

```powershell
cargo build --workspace --locked --target-dir "$env:LOCALAPPDATA\Injectra\build"
$Injectra = "$env:LOCALAPPDATA\Injectra\build\debug\injectra.exe"
& $Injectra targets --port 9222
& $Injectra apply --port 9222 --target '<PAGE_ID>' --bundle '<MANIFEST_PATH>'
```

An Electron, CEF or custom Chromium application needs a usable page endpoint for CDP. See [CLI usage](docs/dev.md), [optional Frida backends](docs/frida-backends.md), and [WKWebView conditions](docs/webkit-backend.md).

### Readiness, navigation and replay

Use these checks with an authorized test application. Substitute its path, page title and loopback port. Here `injectra` is the built CLI.

```sh
injectra session wait --app "$APP" --stage web-ready-cdp --wait-ms 15000
# For Gecko BiDi hosts (Firefox / Zen / LibreWolf):
injectra session wait --app "$APP" --stage web-ready-bidi --wait-ms 15000
injectra targets --port 9222 --title-contains "Fixture" --wait-ms 5000
injectra preload --help
injectra recipe compile --help
injectra recipe verify --help
injectra recipe run --help
```

- **Readiness.** `web-engine-loaded` can succeed before a page is available. Filter `targets` by `--url-exact`, `--url-prefix`, `--url-glob`, `--url-exclude-glob`, `--title-exact`, `--title-contains`, `--title-glob`, `--context`, and `--ignore-case`, then confirm the intended page. A filter can return multiple matches.
- **Navigation.** `preload` holds a session on a supported top-level CDP or Gecko BiDi target. It applies to the current page by default and registers for new documents until the session ends. `--skip-initial-apply` skips the current page. A positive `--duration-ms` sets a time limit. Closing the session does not reverse arbitrary script effects.
- **Replay.** `recipe compile` creates a stateless `HostRecipe` (with optional `--env` and `--executable-override`) for the application and route. `recipe verify` checks compatibility. `recipe run` takes the host file via `--host` and one or more external `PayloadBinding` files via `--binding`, supporting `apply`, `preload`, `remove`, `list`, `eval`, and `state` plus single-run `bind_as` → `target_alias` identity re-verification. Bindings run in order. `ExactOne` rejects ambiguity. A later error may follow a completed operation, so check [execution certainty](docs/dev.md#machine-output) before retrying.
- **Windows WebView2.** The optional `--backend webview2` requires a running Windows x64 host, a loaded WebView2 runtime and the [Frida environment](docs/frida-backends.md). Identify the authorized instance with `--app` or `--pid`. It marshals COM calls per STA UI thread, reads `ICoreWebView2::get_DocumentTitle`, and supports page evaluation only (no subframe or preload capability), without requiring a CDP port or an application restart.

See [CLI options](docs/dev.md#runtime-access), [recipe compatibility](docs/dev.md#recipe-compatibility) and the [two-platform test report](docs/validation/m6-recipe.md).

### Pre-runtime: prepare once, edit external increments

The following workflow targets supported **macOS and Windows Electron** layouts (`directory`, `asar`, `nested-asar`, `esm`, `esm-asar`):

```sh
# macOS / Unix (or Windows without make):
make setup-preparation   # or: node scripts/setup-preparation-tools.mjs
# Set these paths to your original app, a new derived-copy directory,
# an external Bundle manifest, and the artifact_file returned by prepare.
injectra prepare --app "$APP" --output "$DERIVED_DIR" --data-mode isolated
injectra dev --artifact "$ARTIFACT_JSON" --bundle "$BUNDLE_MANIFEST"
```

Here `injectra` denotes the compiled executable. The original installation is retained. `dev` applies the current payload and watches its declared JS/HTML/CSS files; saving in your editor updates the selected real page. Multiple targets require an explicit choice. A page rebuild/closure stops the current update session. Ctrl-C stops the CLI connection without undoing arbitrary JS or automatically quitting the app. Shared data mode requires explicit acceptance for that application. See [dev-mode semantics](docs/architecture/dev-mode.md) and [full commands](docs/dev.md).

## External Bundles and ownership

A manifest v1 specifies a unique `id`, `version: 1`, and relative `js` / `html` / `css` resource paths, with at least one non-empty resource, plus optional `html_mode` (`"inner-html"` default or `"dom"` for declarative safe DOM construction via `createElement`/`createElementNS`/`createTextNode` on Trusted Types / strict CSP pages, reporting policy blocks separately as `PolicyBlocked`). JS is an async function body with optional `context.root` and `context.onCleanup(callback)` support. Paths, file sizes, versions, and IDs are checked before execution. Detailed rules are in the [Bundle contract](docs/dev.md) and [dependency evaluation](docs/architecture/dependency-reduction.md).

**Actual plugins and distributable examples live in the separate `web-ui-plugins` repository.** This repository contains the injector, access implementations, shared runtime, and minimal test fixtures; it does not vendor an application plugin catalog. Use an external manifest path rather than copying plugins into Injectra.


## Development and checks

```sh
make setup-tests       # locked test dependencies in the external cache
make check             # Rust formatting/lint/tests, Web tests, architecture/docs
make test-electron     # isolated Electron fixture, not a user application
make test-recipe       # owned Electron replay fixture
make check-workspace   # fresh Windows CI contracts, also runnable on macOS
make setup-preparation
make test-preparation  # explicit preparation/dev acceptance
```

The [manual CI workflow](docs/github.md) runs source checks and controlled contracts. The Rust tests use Python for a local file-only worker fixture. The [isolated workspace check](docs/dev.md#workspace-contracts) requires Python 3.11+ and installs two locked Node test environments outside the repository. Real application tests require explicit authorization and a precise target.

## Boundaries

- Payloads are trusted local code, not sandboxed extensions; they execute with the target page's available authority.
- `remove` and registered cleanup cover owned resources, not arbitrary external or persistent side effects. A failed replacement does not automatically restore the previous Bundle.
- `Unknown` is never automatically replayed. Outside an active `preload` session, navigation or page replacement requires rediscovery and explicit reapplication.
- Background monitoring and automatic reinjection after the session ends, a plugin marketplace, an embedded editor/workbench, arbitrary JS rollback, and application-business adapters are outside the current product scope.

## Contributing, support, and license

Read [CONTRIBUTING.md](CONTRIBUTING.md), [SUPPORT.md](SUPPORT.md), [SECURITY.md](SECURITY.md), and the [Code of Conduct](CODE_OF_CONDUCT.md). Report reproducible engine/access failures separately from payload-specific UI behavior. Contributions to a reference enhancement belong in its own project.

Licensed under [Apache-2.0](LICENSE). Third-party components retain their respective licenses.

[GitHub repository configuration and checks / GitHub协作配置](docs/github.md)
