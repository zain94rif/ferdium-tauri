// Baseline benchmark Electron untuk Phase 0.
// Jalankan lewat /usr/lib/electron43/electron electron_bench.js dengan env:
// PHASE0_SERVICES, PHASE0_HOLD_SECS, PHASE0_USER_DATA.

const { app, BrowserWindow } = require('electron');
const path = require('path');

const count = Number.parseInt(process.env.PHASE0_SERVICES || '0', 10) || 0;
const holdSeconds = Number.parseInt(process.env.PHASE0_HOLD_SECS || '5', 10) || 5;
const userData = process.env.PHASE0_USER_DATA;
if (userData) {
  app.setPath('userData', path.resolve(userData));
}

const URLS = [
  'https://web.whatsapp.com/',
  'https://app.slack.com/client',
  'https://mail.google.com/',
  'https://web.telegram.org/',
  'https://discord.com/app',
];

function msSinceStart() {
  return Math.round(process.uptime() * 1000);
}

app.disableHardwareAcceleration();
app.commandLine.appendSwitch('disable-gpu');
app.commandLine.appendSwitch('no-sandbox');
app.commandLine.appendSwitch('disable-dev-shm-usage');
app.commandLine.appendSwitch('ozone-platform', 'x11');

app.whenReady().then(() => {
  const loaded = new Array(count).fill(false);
  const windows = [];
  for (let index = 0; index < count; index += 1) {
    const label = `svc-${index}`;
    const win = new BrowserWindow({
      width: 900,
      height: 650,
      show: true,
      webPreferences: {
        partition: `persist:${label}`,
        contextIsolation: true,
        sandbox: true,
        backgroundThrottling: false,
      },
    });
    windows.push(win);
    win.webContents.once('did-finish-load', () => {
      loaded[index] = true;
    });
    win.loadURL(URLS[index % URLS.length]).catch(() => {});
  }
  console.log(`-- ui_ready_ms ${msSinceStart()}`);

  const deadline = Date.now() + 45000;
  const check = () => {
    const allLoaded = loaded.every(Boolean);
    if (allLoaded || Date.now() >= deadline) {
      console.log(`-- all_loaded_ms ${msSinceStart()}`);
      const readyCount = loaded.filter(Boolean).length;
      console.log(`-- windows ${windows.length} loaded ${readyCount}`);
      setTimeout(() => {
        for (const win of windows) {
          if (!win.isDestroyed()) win.destroy();
        }
        app.exit(0);
      }, holdSeconds * 1000);
      return;
    }
    setTimeout(check, 200);
  };
  check();
});

app.on('window-all-closed', () => {});
