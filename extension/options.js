async function load() {
  const { policy } = await chrome.storage.local.get('policy');
  document.getElementById('enabled').checked = policy?.enabled !== false;
}

document.getElementById('save').addEventListener('click', async () => {
  const { policy = { blockedCategories: ['adult', 'gambling'], blockedDomains: [] } } = await chrome.storage.local.get('policy');
  policy.enabled = document.getElementById('enabled').checked;
  await chrome.storage.local.set({ policy });
  document.getElementById('status').textContent = 'Saved.';
});
load();
