const { app, BrowserWindow, dialog, ipcMain } = require('electron');
const path = require('path');
const { autoUpdater } = require('electron-updater');
const { readPolicy, writePolicy, startPolicyServer } = require('./policy-server');

let mainWindow;
let updateTimer;
let policyServer;

function createWindow() {
  mainWindow = new BrowserWindow({
    width: 1100,
    height: 720,
    minWidth: 800,
    minHeight: 600,
    webPreferences: {
      contextIsolation: true,
      nodeIntegration: false,
      preload: path.join(__dirname, 'preload.js')
    }
  });
  mainWindow.loadFile(path.join(__dirname, 'index.html'));
}

ipcMain.handle('policy:get', () => readPolicy());
ipcMain.handle('policy:save', (_event, policy) => {
  const saved = writePolicy(policy || {});
  return { ok: true, policy: saved };
});

function configureUpdater() {
  if (!app.isPackaged) return;
  autoUpdater.autoDownload = true;
  autoUpdater.autoInstallOnAppQuit = false;
  autoUpdater.allowPrerelease = false;
  autoUpdater.logger = console;
  autoUpdater.on('checking-for-update', () => console.log('[Pack Guardian] Checking for updates...'));
  autoUpdater.on('update-available', info => console.log(`[Pack Guardian] Update available: ${info.version}`));
  autoUpdater.on('update-not-available', info => console.log(`[Pack Guardian] Up to date: ${info.version}`));
  autoUpdater.on('download-progress', progress => console.log(`[Pack Guardian] Update download: ${Math.round(progress.percent)}%`));
  autoUpdater.on('update-downloaded', async info => {
    const result = await dialog.showMessageBox(mainWindow, {
      type: 'info', title: 'Pack Guardian update ready',
      message: `Pack Guardian ${info.version} has been downloaded.`,
      detail: 'Restart Pack Guardian to install the update. Your local protection settings will remain in place.',
      buttons: ['Restart and install', 'Later'], defaultId: 0, cancelId: 1, noLink: true
    });
    if (result.response === 0) autoUpdater.quitAndInstall(false, true);
  });
  autoUpdater.on('error', error => console.warn('[Pack Guardian] Update check failed:', error.message));
  const check = () => autoUpdater.checkForUpdates().catch(error => console.warn('[Pack Guardian] Update check failed:', error.message));
  setTimeout(check, 10000);
  updateTimer = setInterval(check, 6 * 60 * 60 * 1000);
}

app.whenReady().then(() => {
  policyServer = startPolicyServer();
  createWindow();
  configureUpdater();
  app.on('activate', () => {
    if (BrowserWindow.getAllWindows().length === 0) createWindow();
  });
});

app.on('before-quit', () => {
  if (updateTimer) clearInterval(updateTimer);
  if (policyServer) policyServer.close();
});

app.on('window-all-closed', () => {
  if (process.platform !== 'darwin') app.quit();
});
