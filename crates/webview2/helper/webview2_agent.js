// Windows x64 WebView2 COM page agent entrypoint.

if (Process.platform !== 'windows' || Process.arch !== 'x64') {
  rpc.exports = {
    targets: () => unsupported('Windows WebView2 COM agent requires a Windows x64 target'),
    evaluate: () => unsupported('Windows WebView2 COM agent requires a Windows x64 target'),
    shutdown: () => ({ closed: true, pending: 0 }),
    status: () => ({ closed: true, pending: 0 }),
  };
} else {
  const ui = createWin32UiBridge();
  const discovery = createComDiscovery(ui);
  const executor = createComExecutor(ui, discovery);

  rpc.exports = {
    targets() {
      try {
        const res = discovery.enumerateLiveWebViews();
        if (!res.ok) return res.error;
        return { ok: true, value: res.views };
      } catch (e) {
        return failure('connection', String(e && e.message ? e.message : e), 'NotExecuted');
      }
    },
    evaluate(corePtrStr, expectedUrl, source, timeoutMs) {
      return executor.evaluate(corePtrStr, expectedUrl, source, timeoutMs);
    },
    shutdown() {
      return executor.shutdown();
    },
    status() {
      return executor.status();
    },
  };
}
