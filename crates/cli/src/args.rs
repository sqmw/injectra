use clap::{Args as ClapArgs, Parser, Subcommand, ValueEnum};
use std::path::PathBuf;
#[derive(Parser)]
#[command(
    version,
    about = "Injectra: runtime Web injection and pre-runtime CLI dev"
)]
pub struct Args {
    /// Emit single-line structured JSON envelopes and certainty-mapped exit codes.
    #[arg(long, global = true)]
    pub machine: bool,
    #[command(subcommand)]
    pub command: Command,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Backend {
    Cdp,
    GeckoBidi,
    ElectronGadget,
    Webkit,
    Webview2,
    Bootstrap,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum SessionRouteArg {
    Cdp,
    GeckoBidi,
    ElectronGadget,
    Webkit,
}
#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum LauncherArg {
    Direct,
    #[value(name = "launchservices")]
    LaunchServices,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
#[allow(clippy::enum_variant_names)]
pub enum WaitStageArg {
    WebReadyCdp,
    WebReadyBidi,
    WebEngineLoaded,
}
#[derive(Subcommand)]
pub enum SessionCommand {
    /// Discover running main/auxiliary processes, active CDP ports, and loaded Web/V8 engine modules.
    Discover {
        #[arg(long, required_unless_present = "pid")]
        app: Option<PathBuf>,
        #[arg(long, required_unless_present = "app")]
        pid: Option<u32>,
    },
    /// Poll a running host within a bounded window until web_ready_cdp, web_ready_bidi, or web_engine_loaded.
    Wait {
        #[arg(long, required_unless_present = "pid")]
        app: Option<PathBuf>,
        #[arg(long, required_unless_present = "app")]
        pid: Option<u32>,
        #[arg(long, value_enum, default_value_t = WaitStageArg::WebReadyCdp)]
        stage: WaitStageArg,
        #[arg(long, default_value_t = 15000)]
        wait_ms: u64,
        #[arg(long, default_value_t = 250)]
        poll_ms: u64,
    },
    /// Launch an isolated target instance (loopback CDP/Gecko BiDi or macOS Gadget/WebKit session).
    Launch {
        #[arg(long)]
        app: PathBuf,
        #[arg(long)]
        gadget: Option<PathBuf>,
        #[arg(long, value_enum, default_value_t = SessionRouteArg::ElectronGadget)]
        route: SessionRouteArg,
        #[arg(long, value_enum, default_value_t = LauncherArg::Direct)]
        launcher: LauncherArg,
        #[arg(long)]
        port: Option<u16>,
        #[arg(long)]
        user_data_dir: Option<PathBuf>,
        #[arg(long, default_value_t = 15000)]
        wait_ms: u64,
        #[arg(long)]
        output: Option<PathBuf>,
        #[arg(long = "arg", allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Register a v2 session descriptor from an explicit state.json file without launching an app.
    Register {
        #[arg(long)]
        state: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long, value_enum, default_value_t = SessionRouteArg::ElectronGadget)]
        route: SessionRouteArg,
    },
    /// Verify an existing Gadget/WebKit session file and attached process identity without exposing tokens.
    Verify {
        #[arg(long)]
        session: PathBuf,
        #[arg(long, value_enum)]
        route: Option<SessionRouteArg>,
    },
    /// Attach to a Windows process via MSVC V8 symbols (x64/x86) using --app or --pid (zero-glue auto-resolution).
    AttachV8 {
        #[arg(long, required_unless_present = "pid")]
        app: Option<PathBuf>,
        #[arg(long, required_unless_present = "app")]
        pid: Option<u32>,
        #[arg(long)]
        exe: Option<PathBuf>,
        #[arg(long)]
        started: Option<u64>,
        #[arg(long)]
        module: Option<PathBuf>,
        #[arg(
            long,
            required_unless_present = "source_file",
            conflicts_with = "source_file"
        )]
        bootstrap_output: Option<PathBuf>,
        #[arg(
            long,
            required_unless_present = "bootstrap_output",
            conflicts_with = "bootstrap_output"
        )]
        source_file: Option<PathBuf>,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum RecipeRouteArg {
    Cdp,
    GeckoBidi,
    Webview2,
    ElectronGadget,
    Webkit,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum DataModeArg {
    IsolatedSandbox,
    UserProfile,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum ContextFilterArg {
    MainFrame,
    SubFrame,
    GuestView,
    Any,
}
impl From<ContextFilterArg> for injectra_web::ContextFilter {
    fn from(value: ContextFilterArg) -> Self {
        match value {
            ContextFilterArg::MainFrame => Self::MainFrame,
            ContextFilterArg::SubFrame => Self::SubFrame,
            ContextFilterArg::GuestView => Self::GuestView,
            ContextFilterArg::Any => Self::Any,
        }
    }
}
#[derive(Subcommand)]
pub enum RecipeCommand {
    /// Compile a stateless HostRecipe v1 (never stores transient PID/port/target_id).
    Compile {
        #[arg(long)]
        app: PathBuf,
        #[arg(long, value_enum)]
        route: RecipeRouteArg,
        #[arg(long, value_enum, default_value_t = DataModeArg::IsolatedSandbox)]
        data_mode: DataModeArg,
        #[arg(long)]
        user_data_dir: Option<PathBuf>,
        #[arg(long, default_value_t = true, action = clap::ArgAction::Set)]
        allow_attach_running: bool,
        #[arg(long)]
        gadget: Option<PathBuf>,
        #[arg(long, value_enum)]
        launcher: Option<LauncherArg>,
        #[arg(long, default_value_t = 15000)]
        wait_ms: u64,
        #[arg(long = "arg", allow_hyphen_values = true)]
        args: Vec<String>,
        /// Extra environment variables (KEY=VALUE) passed when launching loopback CDP/BiDi hosts.
        #[arg(long = "env")]
        envs: Vec<String>,
        /// Optional alternate executable path (relative to --app or absolute) for multi-executable bundles.
        #[arg(long)]
        executable_override: Option<PathBuf>,
        #[arg(long)]
        output: PathBuf,
    },
    /// Verify cached L1 exe_digest / L2 host_fingerprint against an installed app.
    Verify {
        #[arg(long)]
        host: PathBuf,
        #[arg(long)]
        app: Option<PathBuf>,
        #[arg(long)]
        write_renewed: bool,
    },
    /// Execute one HostRecipe session (or an existing Bootstrap artifact) once and apply/preload 1..N PayloadBindings deterministically.
    Run {
        #[arg(
            long,
            required_unless_present = "artifact",
            conflicts_with = "artifact"
        )]
        host: Option<PathBuf>,
        /// Optional Bootstrap artifact.json (derived copy or session attach-v8 output) for artifact-backed multi-binding replay.
        #[arg(long, required_unless_present = "host", conflicts_with = "host")]
        artifact: Option<PathBuf>,
        #[arg(long = "binding", required = true)]
        bindings: Vec<PathBuf>,
        #[arg(long)]
        app: Option<PathBuf>,
        #[arg(long)]
        skip_verify: bool,
        #[arg(long)]
        write_renewed: bool,
        /// Explicitly allow a new mutating attempt after this unresolved Bootstrap request ID.
        #[arg(long)]
        acknowledge_unknown: Option<String>,
    },
}
#[derive(ClapArgs)]
pub struct Endpoint {
    /// Defaults to CDP when omitted.
    #[arg(long, value_enum)]
    pub backend: Option<Backend>,
    #[arg(
        long,
        required_if_eq_any([("backend", "cdp"), ("backend", "gecko-bidi")]),
        required_unless_present_any = ["backend", "session", "pid", "app", "artifact"],
        conflicts_with_all = ["session", "pid", "app", "artifact"]
    )]
    pub port: Option<u16>,
    #[arg(
        long,
        required_if_eq_any([("backend", "electron-gadget"),("backend", "webkit")]),
        requires = "backend",
        conflicts_with_all = ["port", "pid", "app", "artifact"]
    )]
    pub session: Option<PathBuf>,
    #[arg(
        long,
        requires = "backend",
        conflicts_with_all = ["port", "session", "app", "artifact"]
    )]
    pub pid: Option<u32>,
    #[arg(
        long,
        requires = "backend",
        conflicts_with_all = ["port", "session", "pid", "artifact"]
    )]
    pub app: Option<PathBuf>,
    #[arg(
        long,
        required_if_eq("backend", "bootstrap"),
        requires = "backend",
        conflicts_with_all = ["port", "session", "pid", "app"]
    )]
    pub artifact: Option<PathBuf>,
}
#[derive(ClapArgs)]
pub struct DevEndpoint {
    /// Backend selector (defaults to bootstrap with --artifact, or cdp with --port).
    #[arg(long, value_enum)]
    pub backend: Option<Backend>,
    #[arg(
        long,
        required_if_eq_any([("backend", "cdp"), ("backend", "gecko-bidi")]),
        required_unless_present_any = ["backend", "session", "pid", "app", "artifact"],
        conflicts_with_all = ["session", "pid", "app", "artifact"]
    )]
    pub port: Option<u16>,
    #[arg(
        long,
        required_if_eq_any([("backend", "electron-gadget"), ("backend", "webkit")]),
        requires = "backend",
        conflicts_with_all = ["port", "pid", "app", "artifact"]
    )]
    pub session: Option<PathBuf>,
    #[arg(
        long,
        requires = "backend",
        conflicts_with_all = ["port", "session", "app", "artifact"]
    )]
    pub pid: Option<u32>,
    #[arg(
        long,
        requires = "backend",
        conflicts_with_all = ["port", "session", "pid", "artifact"]
    )]
    pub app: Option<PathBuf>,
    #[arg(
        long,
        required_if_eq("backend", "bootstrap"),
        conflicts_with_all = ["port", "session", "pid", "app"]
    )]
    pub artifact: Option<PathBuf>,
}
#[derive(Subcommand)]
pub enum Command {
    /// Prepare a derived Electron app with a small dev entry.
    Prepare {
        #[arg(long)]
        app: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long,value_parser=["shared","isolated"])]
        data_mode: String,
    },
    /// Watch external page increments and apply them in a prepared app or running Web host.
    Dev {
        #[command(flatten)]
        endpoint: DevEndpoint,
        #[arg(long)]
        bundle: PathBuf,
        #[arg(long)]
        target: Option<String>,
        /// Explicitly allow a new attempt after this unresolved request.
        #[arg(long)]
        acknowledge_unknown: Option<String>,
        /// Opt-in: re-apply the current increment after same-page reload with identical URL and clean journal (active on bootstrap, cdp, and gecko-bidi; no-op on on-demand Frida backends).
        #[arg(long)]
        reapply_on_reload: bool,
    },
    /// Discover main pages (or nested iframes/webviews with --include-frames) using the explicitly selected backend.
    Targets {
        #[command(flatten)]
        endpoint: Endpoint,
        #[arg(long)]
        include_frames: bool,
        /// Optional bounded wait in milliseconds for at least one target to appear.
        #[arg(long, default_value_t = 0)]
        wait_ms: u64,
        /// Optional exact URL filter.
        #[arg(long)]
        url_exact: Option<String>,
        /// Optional URL prefix filter.
        #[arg(long)]
        url_prefix: Option<String>,
        /// Optional declarative URL glob filter (compatible with existing JSON projection).
        #[arg(long)]
        url_glob: Option<String>,
        /// Optional repeatable URL exclusion glob filters (e.g. devtools://*).
        #[arg(long = "url-exclude-glob")]
        url_exclude_globs: Vec<String>,
        /// Optional exact title filter.
        #[arg(long)]
        title_exact: Option<String>,
        /// Optional declarative title substring filter.
        #[arg(long)]
        title_contains: Option<String>,
        /// Optional declarative title glob filter.
        #[arg(long)]
        title_glob: Option<String>,
        /// Optional page context filter (automatically enables frame discovery when needed).
        #[arg(long, value_enum)]
        context: Option<ContextFilterArg>,
        /// Match URL and title filters case-insensitively.
        #[arg(long)]
        ignore_case: bool,
    },
    /// Arm document-start preload across navigations on supported top-level CDP or Gecko BiDi targets until stopped or duration expires.
    Preload {
        #[command(flatten)]
        endpoint: Endpoint,
        #[arg(long)]
        target: String,
        #[arg(long)]
        bundle: PathBuf,
        #[arg(long)]
        skip_initial_apply: bool,
        #[arg(long)]
        remove_on_exit: bool,
        #[arg(long, default_value_t = 0)]
        duration_ms: u64,
        #[arg(long)]
        ready_file: Option<PathBuf>,
    },
    /// Apply a trusted local bundle to exactly one page (no automatic reinjection).
    Apply {
        #[command(flatten)]
        endpoint: Endpoint,
        #[arg(long)]
        target: String,
        #[arg(long)]
        bundle: PathBuf,
        /// Explicitly allow a new mutating attempt after this unresolved Bootstrap request ID.
        #[arg(long)]
        acknowledge_unknown: Option<String>,
    },
    /// Remove managed nodes and execute registered cleanup callbacks.
    Remove {
        #[command(flatten)]
        endpoint: Endpoint,
        #[arg(long)]
        target: String,
        #[arg(long)]
        id: String,
        /// Explicitly allow a new mutating attempt after this unresolved Bootstrap request ID.
        #[arg(long)]
        acknowledge_unknown: Option<String>,
    },
    /// List managed bundles currently registered in the selected page.
    List {
        #[command(flatten)]
        endpoint: Endpoint,
        #[arg(long)]
        target: String,
    },
    /// Evaluate a JavaScript expression in the selected page context (trusted local code).
    Eval {
        #[command(flatten)]
        endpoint: Endpoint,
        #[arg(long)]
        target: String,
        #[arg(long, required_unless_present = "file", conflicts_with = "file")]
        expression: Option<String>,
        #[arg(
            long,
            required_unless_present = "expression",
            conflicts_with = "expression"
        )]
        file: Option<PathBuf>,
        /// Explicitly allow a new mutating attempt after this unresolved Bootstrap request ID.
        #[arg(long)]
        acknowledge_unknown: Option<String>,
    },
    /// Read-only host architecture detection and route diagnostics; never starts or modifies an application.
    InspectApp {
        #[arg(long)]
        app: PathBuf,
        #[arg(long)]
        port: Option<u16>,
    },
    /// Print a read-only launch plan (loopback CDP, QtWebEngine/WebView2 env, or Gecko BiDi); never starts an application.
    LaunchPlan {
        #[arg(long)]
        app: PathBuf,
        #[arg(long)]
        port: u16,
    },
    /// Discover running hosts, wait for readiness, launch isolated instances, attach Windows V8, or manage Gadget/WKWebView sessions.
    Session {
        #[command(subcommand)]
        action: SessionCommand,
    },
    /// Compile, verify, and execute stateless HostRecipe + PayloadBinding replays.
    Recipe {
        #[command(subcommand)]
        action: RecipeCommand,
    },
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn backend_arguments_are_explicit_and_legacy_port_still_works() {
        assert!(Args::try_parse_from(["injectra", "targets", "--port", "9222"]).is_ok());
        assert!(
            Args::try_parse_from(["injectra", "targets", "--port", "9222", "--include-frames"])
                .is_ok()
        );
        assert!(Args::try_parse_from(["injectra", "targets"]).is_err());
        assert!(
            Args::try_parse_from([
                "injectra",
                "targets",
                "--backend",
                "webkit",
                "--session",
                "s.json"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "targets",
                "--backend",
                "webkit",
                "--port",
                "9222"
            ])
            .is_err()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "targets",
                "--backend",
                "electron-gadget",
                "--session",
                "s.json"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "targets",
                "--backend",
                "electron-gadget",
                "--port",
                "9222"
            ])
            .is_err()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "targets",
                "--backend",
                "gecko-bidi",
                "--port",
                "9222"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "session",
                "launch",
                "--app",
                "Firefox.app",
                "--route",
                "gecko-bidi",
                "--user-data-dir",
                "profile"
            ])
            .is_ok()
        );
        assert!(Args::try_parse_from(["injectra", "targets", "--session", "s.json"]).is_err());
        assert!(
            Args::try_parse_from(["injectra", "targets", "--port", "9222", "--wait-ms", "5000"])
                .is_ok()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "session",
                "wait",
                "--app",
                "App",
                "--stage",
                "web-engine-loaded",
                "--wait-ms",
                "8000"
            ])
            .is_ok()
        );
        let bidi_wait = Args::try_parse_from([
            "injectra",
            "--machine",
            "session",
            "wait",
            "--app",
            "Firefox.app",
            "--stage",
            "web-ready-bidi",
            "--wait-ms",
            "8000",
        ])
        .expect("parse session wait --stage web-ready-bidi");
        assert!(bidi_wait.machine);
        match bidi_wait.command {
            Command::Session {
                action: SessionCommand::Wait { stage, .. },
            } => assert_eq!(stage, WaitStageArg::WebReadyBidi),
            _ => panic!("expected session wait command"),
        }
        assert!(
            Args::try_parse_from([
                "injectra",
                "session",
                "wait",
                "--pid",
                "1234",
                "--stage",
                "invalid-stage",
            ])
            .is_err()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "preload",
                "--port",
                "9222",
                "--target",
                "T1",
                "--bundle",
                "manifest.json",
                "--duration-ms",
                "2000",
                "--remove-on-exit"
            ])
            .is_ok()
        );
    }

    #[test]
    fn machine_flag_and_observation_subcommands_parse_as_specified() {
        let before = Args::try_parse_from(["injectra", "--machine", "targets", "--port", "9222"])
            .expect("global --machine before subcommand");
        assert!(before.machine);

        let after = Args::try_parse_from(["injectra", "targets", "--port", "9222", "--machine"])
            .expect("global --machine after subcommand");
        assert!(after.machine);

        assert!(
            Args::try_parse_from(["injectra", "list", "--port", "9222", "--target", "p1"]).is_ok()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "list",
                "--backend",
                "webkit",
                "--session",
                "s.json",
                "--target",
                "p1"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "eval",
                "--port",
                "9222",
                "--target",
                "p1",
                "--expression",
                "document.title"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from([
                "injectra", "eval", "--port", "9222", "--target", "p1", "--file", "probe.js"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from(["injectra", "eval", "--port", "9222", "--target", "p1"]).is_err()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "eval",
                "--port",
                "9222",
                "--target",
                "p1",
                "--expression",
                "1",
                "--file",
                "probe.js"
            ])
            .is_err()
        );
    }

    #[test]
    fn inspect_app_and_session_subcommands_parse_as_specified() {
        assert!(Args::try_parse_from(["injectra", "inspect-app", "--app", "App.app"]).is_ok());
        assert!(
            Args::try_parse_from([
                "injectra",
                "--machine",
                "inspect-app",
                "--app",
                "App.app",
                "--port",
                "9222"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "session",
                "launch",
                "--app",
                "App.app",
                "--route",
                "webkit",
                "--launcher",
                "launchservices",
                "--arg",
                "--foo"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "session",
                "launch",
                "--app",
                "App.app",
                "--gadget",
                "FridaGadget.dylib",
                "--route",
                "electron-gadget",
                "--arg",
                "main.cjs"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "session",
                "register",
                "--state",
                "state.json",
                "--output",
                "session.json",
                "--route",
                "electron-gadget"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "--machine",
                "session",
                "verify",
                "--session",
                "session.json",
                "--route",
                "webkit"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "session",
                "attach-v8",
                "--pid",
                "1234",
                "--exe",
                "Host.exe",
                "--source-file",
                "probe.js"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "--machine",
                "session",
                "attach-v8",
                "--pid",
                "1234",
                "--exe",
                "Host.exe",
                "--module",
                "Engine.dll",
                "--bootstrap-output",
                "out"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "session",
                "attach-v8",
                "--app",
                "QQ",
                "--bootstrap-output",
                "out"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from(["injectra", "session", "discover", "--app", "App.app"]).is_ok()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "session",
                "launch",
                "--app",
                "App.app",
                "--route",
                "cdp",
                "--user-data-dir",
                "profile"
            ])
            .is_ok()
        );
        assert!(Args::try_parse_from(["injectra", "session", "discover"]).is_err());
        assert!(
            Args::try_parse_from([
                "injectra",
                "session",
                "attach-v8",
                "--pid",
                "1234",
                "--exe",
                "Host.exe"
            ])
            .is_err()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "targets",
                "--backend",
                "webview2",
                "--pid",
                "42"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "targets",
                "--backend",
                "webview2",
                "--app",
                "C:\\Program Files\\pot"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "targets",
                "--backend",
                "webview2",
                "--pid",
                "42",
                "--port",
                "9222"
            ])
            .is_err()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "targets",
                "--backend",
                "webview2",
                "--pid",
                "42",
                "--app",
                "App"
            ])
            .is_err()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "targets",
                "--port",
                "9222",
                "--url-exact",
                "https://app.local/main",
                "--url-prefix",
                "https://app.local/",
                "--url-glob",
                "https://*",
                "--url-exclude-glob",
                "devtools://*",
                "--url-exclude-glob",
                "chrome-extension://*",
                "--title-exact",
                "Main Window",
                "--title-contains",
                "Main",
                "--title-glob",
                "*App*",
                "--context",
                "sub-frame",
                "--ignore-case"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "recipe",
                "compile",
                "--app",
                "Demo.app",
                "--route",
                "cdp",
                "--data-mode",
                "user-profile",
                "--allow-attach-running",
                "false",
                "--env",
                "QTWEBENGINE_CHROMIUM_FLAGS=--remote-allow-origins=*",
                "--executable-override",
                "Contents/MacOS/ebook-viewer",
                "--output",
                "host.recipe.json"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "recipe",
                "verify",
                "--host",
                "host.recipe.json",
                "--write-renewed"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "recipe",
                "run",
                "--host",
                "host.recipe.json",
                "--binding",
                "a.json",
                "--binding",
                "b.json",
                "--write-renewed"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from(["injectra", "recipe", "run", "--host", "host.recipe.json"])
                .is_err()
        );
    }

    #[test]
    fn missing_endpoint_errors_never_demand_mutually_exclusive_flags() {
        let webkit_err = Args::try_parse_from(["injectra", "targets", "--backend", "webkit"])
            .err()
            .expect("webkit without --session must fail")
            .to_string();
        assert!(webkit_err.contains("--session"), "{webkit_err}");
        assert!(!webkit_err.contains("--port"), "{webkit_err}");

        let gadget_err =
            Args::try_parse_from(["injectra", "targets", "--backend", "electron-gadget"])
                .err()
                .expect("electron-gadget without --session must fail")
                .to_string();
        assert!(gadget_err.contains("--session"), "{gadget_err}");
        assert!(!gadget_err.contains("--port"), "{gadget_err}");

        // WebView2 requires --pid/--app validated by endpoint resolution, never --port.
        assert!(Args::try_parse_from(["injectra", "targets", "--backend", "webview2"]).is_ok());
        // Default omitted backend still requires --port.
        let default_err = Args::try_parse_from(["injectra", "targets"])
            .err()
            .expect("default CDP without --port must fail")
            .to_string();
        assert!(default_err.contains("--port"), "{default_err}");

        let bootstrap_err = Args::try_parse_from(["injectra", "targets", "--backend", "bootstrap"])
            .err()
            .expect("bootstrap without --artifact must fail")
            .to_string();
        assert!(bootstrap_err.contains("--artifact"), "{bootstrap_err}");
        assert!(!bootstrap_err.contains("--port"), "{bootstrap_err}");
    }

    #[test]
    fn bootstrap_cli_recipe_artifact_and_dev_reapply_flags_parse_cleanly() {
        assert!(
            Args::try_parse_from([
                "injectra",
                "targets",
                "--backend",
                "bootstrap",
                "--artifact",
                "artifact.json",
                "--include-frames"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "apply",
                "--backend",
                "bootstrap",
                "--artifact",
                "artifact.json",
                "--target",
                "t1",
                "--bundle",
                "manifest.json",
                "--acknowledge-unknown",
                "req-1"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "recipe",
                "run",
                "--artifact",
                "artifact.json",
                "--binding",
                "b1.json",
                "--acknowledge-unknown",
                "req-1"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "recipe",
                "run",
                "--host",
                "host.json",
                "--artifact",
                "artifact.json",
                "--binding",
                "b1.json"
            ])
            .is_err()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "dev",
                "--artifact",
                "artifact.json",
                "--bundle",
                "manifest.json",
                "--reapply-on-reload"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "dev",
                "--backend",
                "bootstrap",
                "--artifact",
                "artifact.json",
                "--bundle",
                "manifest.json"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "dev",
                "--port",
                "9222",
                "--bundle",
                "manifest.json"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "dev",
                "--backend",
                "gecko-bidi",
                "--port",
                "9222",
                "--bundle",
                "manifest.json",
                "--reapply-on-reload"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "dev",
                "--backend",
                "webview2",
                "--pid",
                "42",
                "--bundle",
                "manifest.json"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "dev",
                "--backend",
                "webkit",
                "--session",
                "s.json",
                "--bundle",
                "manifest.json"
            ])
            .is_ok()
        );
        assert!(Args::try_parse_from(["injectra", "dev", "--bundle", "manifest.json"]).is_err());
        assert!(
            Args::try_parse_from([
                "injectra",
                "dev",
                "--artifact",
                "artifact.json",
                "--port",
                "9222",
                "--bundle",
                "manifest.json"
            ])
            .is_err()
        );
        assert!(
            Args::try_parse_from([
                "injectra",
                "dev",
                "--backend",
                "cdp",
                "--artifact",
                "artifact.json",
                "--bundle",
                "manifest.json"
            ])
            .is_err()
        );
    }
}
