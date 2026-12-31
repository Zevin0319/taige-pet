const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('pet', {
  drag: (dx, dy) => ipcRenderer.send('pet:drag', dx, dy),
  dragEnd: () => ipcRenderer.send('pet:drag-end'),
  contextMenu: () => ipcRenderer.send('pet:context-menu'),
  activity: () => ipcRenderer.send('pet:activity'),
  onTyping: (cb) => ipcRenderer.on('pet:typing', (_e, isTyping) => cb(isTyping)),
  onRest: (cb) => ipcRenderer.on('pet:rest', (_e, resting) => cb(resting)),
  onAction: (cb) => ipcRenderer.on('pet:action', (_e, action) => cb(action)),
  onBubble: (cb) => ipcRenderer.on('pet:bubble', (_e, text) => cb(text)),
});
