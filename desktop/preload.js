const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('packGuardianPolicy', {
  get: () => ipcRenderer.invoke('policy:get'),
  save: (policy) => ipcRenderer.invoke('policy:save', policy)
});
