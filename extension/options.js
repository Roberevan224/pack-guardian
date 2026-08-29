async function load() {
  const { response = {}, status = {} } = await new Promise(resolve => {
    chrome.runtime.sendMessage({ type: 'get-policy' }, policyResponse => {
      chrome.runtime.sendMessage({ type: 'get-status' }, statusResponse => resolve({ response: policyResponse, status: statusResponse?.status || {} }));
    });
  });
  const policy = response.policy || {};
  document.getElementById('enabled').checked = policy.enabled !== false;
  document.getElementById('blocked').value = (policy.blockedDomains || []).join('\n');
  document.getElementById('status').textContent = status.lastSyncError ? `Sync error: ${status.lastSyncError}` : `Rules applied: ${status.appliedRuleCount || 0}`;
}

function lines(value) { return value.split(/\r?\n/).map(v => v.trim().toLowerCase()).filter(Boolean); }

document.getElementById('save').addEventListener('click', () => {
  chrome.runtime.sendMessage({ type: 'save-policy', policy: {
    enabled: document.getElementById('enabled').checked,
    blockedDomains: lines(document.getElementById('blocked').value),
    allowedDomains: [],
    sync: { enabled: true, url: 'http://127.0.0.1:48721/policy', intervalMinutes: 1 }
  }}, response => {
    document.getElementById('status').textContent = response?.ok ? 'Saved and applied.' : `Save failed: ${response?.error || 'unknown error'}`;
  });
});

document.getElementById('sync').addEventListener('click', () => {
  chrome.runtime.sendMessage({ type: 'sync-now' }, response => {
    document.getElementById('status').textContent = response?.ok ? 'Policy synchronized.' : `Sync failed: ${response?.error || 'desktop app may be offline'}`;
    load();
  });
});

load();
