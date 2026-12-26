(() => {
  const ELECTRON_KEY = Symbol.for('injectra.electron.v1');

  function getElectron() {
    if (!globalThis[ELECTRON_KEY]) {
      let mod;
      if (typeof require === 'function') {
        mod = require('electron');
      } else if (process.mainModule && process.mainModule.require) {
        mod = process.mainModule.require('electron');
      } else {
        mod = process.getBuiltinModule('module').createRequire(process.execPath)('electron');
      }
      if (!mod.webContents) {
        throw new Error('Electron main-process API unavailable');
      }
      globalThis[ELECTRON_KEY] = mod;
    }
    return globalThis[ELECTRON_KEY];
  }

  function walkFrames(frame, parentKey, depth) {
    const list = [];
    for (const child of (frame && frame.frames) || []) {
      const key = `${child.processId}:${child.routingId}`;
      list.push({
        frame_key: key,
        parent_key: parentKey,
        depth,
        url: child.url || '',
        name: child.name || '',
        routing: child.routingId,
        process: child.processId,
      });
      list.push(...walkFrames(child, key, depth + 1));
    }
    return list;
  }

  function listPages() {
    return getElectron()
      .webContents.getAllWebContents()
      .filter((w) => !w.isDestroyed() && w.mainFrame && ['window', 'browserView', 'webview'].includes(w.getType()))
      .map((w) => ({
        native_id: w.id,
        wc_type: w.getType(),
        host_id:
          w.getType() === 'webview' && w.hostWebContents && !w.hostWebContents.isDestroyed()
            ? w.hostWebContents.id
            : null,
        title: w.getTitle(),
        url: w.getURL(),
        routing: w.mainFrame.routingId,
        process: w.mainFrame.processId,
        subframes: walkFrames(w.mainFrame, 'main', 1),
      }));
  }

  async function evalInPage(target, wrappedSource) {
    const w = getElectron().webContents.fromId(target.native_id);
    if (!w || w.isDestroyed()) {
      return {
        ok: false,
        kind: 'target_not_found',
        message: 'Page changed before execution',
        certainty: 'NotExecuted',
      };
    }
    let targetFrame = w.mainFrame;
    if (target.frame_key) {
      targetFrame = ((w.mainFrame && w.mainFrame.framesInSubtree) || []).find(
        (f) => `${f.processId}:${f.routingId}` === target.frame_key && f.url === target.url,
      );
      if (!targetFrame) {
        return {
          ok: false,
          kind: 'target_not_found',
          message: 'Subframe changed before execution',
          certainty: 'NotExecuted',
        };
      }
    } else if (
      w.getURL() !== target.url ||
      w.mainFrame.routingId !== target.routing ||
      w.mainFrame.processId !== target.process
    ) {
      return {
        ok: false,
        kind: 'target_not_found',
        message: 'Page changed before execution',
        certainty: 'NotExecuted',
      };
    }
    try {
      return JSON.parse(await targetFrame.executeJavaScript(wrappedSource));
    } catch (e) {
      return {
        ok: false,
        kind: 'connection',
        message: String(e),
        certainty: 'Unknown',
      };
    }
  }

  return { listPages, evalInPage };
})()
