const { app, BrowserWindow } = require("electron");
const http = require("node:http");
const path = require("node:path");

// This fixture owns its process and profile. It never attaches to a user's application.
app.setPath("userData", process.env.INJECTRA_FIXTURE_PROFILE);
if (process.env.INJECTRA_FIXTURE_PORT) app.commandLine.appendSwitch("remote-debugging-port", process.env.INJECTRA_FIXTURE_PORT);
app.commandLine.appendSwitch("remote-debugging-address", "127.0.0.1");
let crossOriginServer = null;
const control = process.env.INJECTRA_FIXTURE_CONTROL;
if (control) {
  const fs = require("node:fs");
  fs.writeFileSync(control + ".pid", String(process.pid), { flag: "wx" });
  const timer = setInterval(() => {
    if (!fs.existsSync(control + ".stop")) return;
    clearInterval(timer);
    crossOriginServer?.close();
    app.quit();
  }, 100);
  timer.unref();
}
app.whenReady().then(async () => {
  crossOriginServer = http.createServer((req, res) => {
    if (req.url === "/strict-style-csp") {
      res.writeHead(200, {
        "Content-Type": "text/html; charset=utf-8",
        "Content-Security-Policy": "style-src 'none'",
        "Cache-Control": "no-store",
      });
      res.end('<!doctype html><meta charset=utf-8><title>Injectra · Strict Style CSP</title><p id="csp-text">strict-style</p>');
      return;
    }
    if (req.url === "/webview-guest") {
      res.writeHead(200, { "Content-Type": "text/html; charset=utf-8", "Cache-Control": "no-store" });
      res.end('<!doctype html><meta charset=utf-8><title>Injectra · WebView guest</title><p id="wv-guest-marker">webview-guest-ready</p>');
      return;
    }
    if (req.url === "/preload-1") {
      res.writeHead(200, { "Content-Type": "text/html; charset=utf-8", "Cache-Control": "no-store" });
      res.end('<!doctype html><meta charset=utf-8><title>Injectra · Preload 1</title><p id="preload-stage">stage-1</p>');
      return;
    }
    if (req.url === "/preload-2") {
      res.writeHead(200, { "Content-Type": "text/html; charset=utf-8", "Cache-Control": "no-store" });
      res.end('<!doctype html><meta charset=utf-8><title>Injectra · Preload 2</title><p id="preload-stage">stage-2</p>');
      return;
    }
    res.writeHead(200, { "Content-Type": "text/html; charset=utf-8", "Cache-Control": "no-store" });
    res.end('<!doctype html><meta charset=utf-8><title>Injectra · Cross-origin OOPIF</title><p id="oopif-marker">oopif-ready</p>');
  });
  await new Promise(resolve => crossOriginServer.listen(0, "127.0.0.1", resolve));
  const baseOrigin = `http://127.0.0.1:${crossOriginServer.address().port}`;
  const oopifUrl = `${baseOrigin}/oopif`;
  const webviewGuestUrl = `${baseOrigin}/webview-guest`;

  const window = new BrowserWindow({
    show: false,
    width: 800,
    height: 600,
    webPreferences: { contextIsolation: true, nodeIntegration: false, sandbox: true },
  });
  await window.loadFile(path.join(__dirname, "index.html"));
  const trustedTypesWindow = new BrowserWindow({
    show: false,
    width: 600,
    height: 400,
    webPreferences: { contextIsolation: true, nodeIntegration: false, sandbox: true },
  });
  await trustedTypesWindow.loadFile(path.join(__dirname, "trusted-types.html"));
  const framesWindow = new BrowserWindow({
    show: false,
    width: 600,
    height: 400,
    webPreferences: { contextIsolation: true, nodeIntegration: false, sandbox: true },
  });
  await framesWindow.loadFile(path.join(__dirname, "frames.html"), { search: `oopif=${encodeURIComponent(oopifUrl)}` });
  const webviewWindow = new BrowserWindow({
    show: false,
    width: 600,
    height: 400,
    webPreferences: {
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: false,
      webviewTag: true,
      backgroundThrottling: false,
    },
  });
  await webviewWindow.loadFile(path.join(__dirname, "webview-host.html"), { search: `guest=${encodeURIComponent(webviewGuestUrl)}` });
});
process.on("SIGTERM", () => {
  try { crossOriginServer?.close(); } catch {}
  app.quit();
});
