import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';

interface MockElement {
  id?: string;
  innerHTML: string;
  textContent: string;
  className: string;
  scrollTop: number;
  scrollHeight: number;
  offsetWidth: number;
  style: Record<string, string>;
  attributes: Record<string, string>;
  children: MockElement[];
  classList: {
    add: (cls: string) => void;
    remove: (cls: string) => void;
  };
  setAttribute: (k: string, v: string) => void;
  getAttribute: (k: string) => string | null;
  appendChild: (child: MockElement) => MockElement;
  addEventListener: () => void;
  querySelectorAll: () => MockElement[];
}

function createMockElement(id?: string): MockElement {
  const attributes: Record<string, string> = {};
  const classes = new Set<string>();
  const children: MockElement[] = [];
  return {
    id,
    innerHTML: '',
    textContent: '',
    className: '',
    scrollTop: 0,
    scrollHeight: 100,
    offsetWidth: 100,
    style: {},
    attributes,
    children,
    classList: {
      add: (cls: string) => classes.add(cls),
      remove: (cls: string) => classes.delete(cls),
    },
    setAttribute: (k: string, v: string) => {
      attributes[k] = v;
    },
    getAttribute: (k: string) => attributes[k] ?? null,
    appendChild: (child: MockElement) => {
      children.push(child);
      return child;
    },
    addEventListener: () => {},
    querySelectorAll: () => [],
  };
}

function loadRTW89ApiFromIndexHtml() {
  const htmlPath = path.resolve(process.cwd(), 'index.html');
  const html = fs.readFileSync(htmlPath, 'utf8');
  const scriptMatches = [...html.matchAll(/<script>([\s\S]*?)<\/script>/g)];
  const appScript = scriptMatches[scriptMatches.length - 1]?.[1];
  assert.ok(appScript && appScript.includes('window.RTW89_API'), 'Inline RTW89 script must exist in index.html');

  const elementsById = new Map<string, MockElement>();
  const getOrCreate = (id: string) => {
    if (!elementsById.has(id)) {
      elementsById.set(id, createMockElement(id));
    }
    return elementsById.get(id)!;
  };

  const body = createMockElement('body');
  const mockDocument = {
    readyState: 'complete',
    body,
    getElementById: (id: string) => getOrCreate(id),
    querySelector: () => createMockElement(),
    querySelectorAll: () => [],
    createElement: () => createMockElement(),
    addEventListener: () => {},
  };

  const timers: Array<ReturnType<typeof setInterval>> = [];
  const sandboxWindow: Record<string, any> = {};
  const context = vm.createContext({
    window: sandboxWindow,
    document: mockDocument,
    console,
    Math,
    Date,
    Number,
    String,
    Boolean,
    Object,
    Set,
    setInterval: () => {
      const id = 1 as unknown as ReturnType<typeof setInterval>;
      timers.push(id);
      return id;
    },
    clearInterval: () => {},
  });

  vm.runInContext(appScript, context);
  assert.ok(sandboxWindow.RTW89_API, 'window.RTW89_API should be initialized');

  return {
    api: sandboxWindow.RTW89_API,
    elementsById,
    body,
  };
}

test('RTW89_API initializes in full GeForce NOW / Gaming profile with expected hardware metadata', () => {
  const { api } = loadRTW89ApiFromIndexHtml();
  const state = api.getState();

  assert.equal(state.masterMode, true);
  assert.equal(state.pendingChanges, false);
  assert.equal(state.activeCount, 6);
  assert.equal(state.totalCount, 6);
  assert.equal(state.hardware.host, 'HP 15-fc0xxx');
  assert.equal(state.hardware.chipset, 'Realtek RTL8852BE');
  assert.equal(state.hardware.bssid, '00:11:41:14:28:1A');
  assert.equal(state.telemetry.latencyMs, 0.9);
  assert.equal(state.telemetry.jitterMs, 0.1);
  assert.equal(state.telemetry.signalDbm, -25);
  assert.equal(state.telemetry.ssid, 'Vasquez_5G');
});

test('setToggle updates single module, recomputes masterMode/pendingChanges, and shifts simulated latency', () => {
  const { api } = loadRTW89ApiFromIndexHtml();

  api.setToggle('bssid_lock', false);
  let state = api.getState();
  assert.equal(api.getToggle('bssid_lock'), false);
  assert.equal(state.masterMode, false);
  assert.equal(state.pendingChanges, true);
  assert.equal(state.activeCount, 5);
  assert.ok(state.telemetry.latencyMs > 0.9, 'Latency should increase when an optimization is disabled');

  api.setToggle('bssid_lock', true);
  state = api.getState();
  assert.equal(api.getToggle('bssid_lock'), true);
  assert.equal(state.masterMode, true);
  assert.equal(state.pendingChanges, false);
  assert.equal(state.activeCount, 6);
  assert.equal(state.telemetry.latencyMs, 0.9);
});

test('setMasterMode toggles all 6 modules simultaneously and updates DOM gaming attribute', () => {
  const { api, body } = loadRTW89ApiFromIndexHtml();

  api.setMasterMode(false);
  let state = api.getState();
  assert.equal(state.masterMode, false);
  assert.equal(state.activeCount, 0);
  assert.equal(body.getAttribute('data-gaming-mode'), 'off');

  api.setMasterMode(true);
  state = api.getState();
  assert.equal(state.masterMode, true);
  assert.equal(state.activeCount, 6);
  assert.equal(body.getAttribute('data-gaming-mode'), 'on');
});

test('applyConfig and resetFactory dispatch commands to registered Rust bridge and track pendingChanges', () => {
  const { api } = loadRTW89ApiFromIndexHtml();
  const dispatched: Array<{ command: string; payload: any }> = [];

  api.registerRustBridge((command: string, payload: any) => {
    dispatched.push({ command, payload });
  });

  api.setToggle('tcp_bbr', false);
  assert.equal(api.getState().pendingChanges, true);

  const applied = api.applyConfig();
  assert.equal(api.getState().pendingChanges, false);
  assert.equal(applied.toggles.tcp_bbr, false);
  assert.equal(applied.bssid, '00:11:41:14:28:1A');

  api.resetFactory();
  const afterReset = api.getState();
  assert.equal(afterReset.activeCount, 0);
  assert.equal(afterReset.masterMode, false);
  assert.equal(afterReset.pendingChanges, false);

  const commandNames = dispatched.map((d) => d.command);
  assert.deepEqual(commandNames, ['rtw89_set_toggle', 'rtw89_apply_config', 'rtw89_reset_factory']);
});

test('updateTelemetry from Rust overrides simulated telemetry and notifies subscribers', () => {
  const { api } = loadRTW89ApiFromIndexHtml();
  const events: string[] = [];
  const unsubscribe = api.onStateChange((_snap: any, eventType: string) => {
    events.push(eventType);
  });

  api.updateTelemetry({ latencyMs: 0.7, signalDbm: -24 }, { source: 'rust' });
  const state = api.getState();
  assert.equal(state.telemetrySource, 'rust');
  assert.equal(state.telemetry.latencyMs, 0.7);
  assert.equal(state.telemetry.signalDbm, -24);
  assert.deepEqual(events, ['telemetry']);

  unsubscribe();
  api.setToggle('unknown_module', true);
  assert.equal(events.length, 1);
});

test('getLatencyHistory maintains a rolling 60-second window and records latency changes', () => {
  const { api } = loadRTW89ApiFromIndexHtml();

  const initialHistory = api.getLatencyHistory();
  assert.equal(initialHistory.length, 60);
  assert.equal(initialHistory[0].secondsAgo, 59);
  assert.equal(initialHistory[59].secondsAgo, 0);
  assert.equal(initialHistory[59].ms, 0.9);

  api.updateTelemetry({ latencyMs: 3.4 }, { source: 'rust' });
  const updatedHistory = api.getLatencyHistory();
  assert.equal(updatedHistory.length, 60, 'History window must remain bounded to 60 seconds');
  assert.equal(updatedHistory[59].ms, 3.4);
  assert.equal(updatedHistory[59].secondsAgo, 0);
});

test('getSpeedHistory maintains a rolling 60-second window for upload (TX) and download (RX) speeds', () => {
  const { api } = loadRTW89ApiFromIndexHtml();

  const initialSpeed = api.getSpeedHistory();
  assert.equal(initialSpeed.length, 60);
  assert.equal(initialSpeed[0].secondsAgo, 59);
  assert.equal(initialSpeed[59].secondsAgo, 0);
  assert.equal(initialSpeed[59].txMbps, 433.3);
  assert.equal(initialSpeed[59].rxMbps, 390.0);

  api.updateTelemetry({ txMbps: 412.5, rxMbps: 342.8 }, { source: 'rust' });
  const updatedSpeed = api.getSpeedHistory();
  assert.equal(updatedSpeed.length, 60, 'Speed history window must remain bounded to 60 seconds');
  assert.equal(updatedSpeed[59].txMbps, 412.5);
  assert.equal(updatedSpeed[59].rxMbps, 342.8);
});
