const DEFAULT_POLICY = {
  version: 1,
  enabled: true,
  blockedCategories: ["adult", "gambling"],
  blockedDomains: [],
  allowedDomains: [],
  sync: { enabled: false, url: "", intervalMinutes: 15 }
};

const SYNC_ALARM = "packguardian-policy-sync";

function normalizeDomain(value) {
  return String(value || "")
    .trim()
    .toLowerCase()
    .replace(/^https?:\/\//, "")
    .split("/")[0]
    .replace(/^\*\./, "")
    .replace(/:\d+$/, "");
}

function makeRule(id, domain) {
  return {
    id,
    priority: 100,
    action: { type: "block" },
    condition: {
      urlFilter: `||${domain}^`,
      resourceTypes: ["main_frame"]
    }
  };
}

async function applyPolicy(policy) {
  const current = await chrome.declarativeNetRequest.getDynamicRules();
  const removeRuleIds = current.map(rule => rule.id);

  const allowed = new Set((policy.allowedDomains || []).map(normalizeDomain).filter(Boolean));
  const domains = [...new Set((policy.blockedDomains || [])
    .map(normalizeDomain)
    .filter(Boolean)
    .filter(domain => !allowed.has(domain)))].slice(0, 5000);

  const addRules = policy.enabled === false ? [] : domains.map((domain, index) => makeRule(1000 + index, domain));

  await chrome.declarativeNetRequest.updateDynamicRules({ removeRuleIds, addRules });
  await chrome.storage.local.set({ appliedRuleCount: addRules.length, appliedAt: Date.now() });
}

async function getPolicy() {
  const { policy } = await chrome.storage.local.get("policy");
  return { ...DEFAULT_POLICY, ...(policy || {}), sync: { ...DEFAULT_POLICY.sync, ...(policy?.sync || {}) } };
}

async function savePolicy(policy) {
  await chrome.storage.local.set({ policy });
  await applyPolicy(policy);
}

async function syncPolicy() {
  const policy = await getPolicy();
  if (!policy.sync?.enabled || !policy.sync.url) return { skipped: true };

  const response = await fetch(policy.sync.url, {
    method: "GET",
    cache: "no-store",
    headers: { "Accept": "application/json" }
  });
  if (!response.ok) throw new Error(`Policy server returned HTTP ${response.status}`);

  const remote = await response.json();
  if (!remote || typeof remote !== "object") throw new Error("Invalid policy response");

  const merged = {
    ...DEFAULT_POLICY,
    ...remote,
    sync: policy.sync
  };
  await savePolicy(merged);
  await chrome.storage.local.set({ lastSyncAt: Date.now(), lastSyncError: "" });
  return { synced: true };
}

async function configureAlarm(policy) {
  await chrome.alarms.clear(SYNC_ALARM);
  if (policy.sync?.enabled && policy.sync.url) {
    const minutes = Math.max(5, Math.min(1440, Number(policy.sync.intervalMinutes) || 15));
    await chrome.alarms.create(SYNC_ALARM, { periodInMinutes: minutes });
  }
}

chrome.runtime.onInstalled.addListener(async () => {
  const policy = await getPolicy();
  await savePolicy(policy);
  await configureAlarm(policy);
});

chrome.runtime.onStartup.addListener(async () => {
  const policy = await getPolicy();
  await applyPolicy(policy);
  await configureAlarm(policy);
});

chrome.alarms.onAlarm.addListener(async alarm => {
  if (alarm.name !== SYNC_ALARM) return;
  try {
    await syncPolicy();
  } catch (error) {
    await chrome.storage.local.set({ lastSyncError: String(error?.message || error) });
  }
});

chrome.runtime.onMessage.addListener((message, sender, sendResponse) => {
  (async () => {
    try {
      if (message?.type === "get-policy") {
        sendResponse({ ok: true, policy: await getPolicy() });
        return;
      }
      if (message?.type === "save-policy") {
        const policy = { ...DEFAULT_POLICY, ...(message.policy || {}), sync: { ...DEFAULT_POLICY.sync, ...(message.policy?.sync || {}) } };
        await savePolicy(policy);
        await configureAlarm(policy);
        sendResponse({ ok: true, policy });
        return;
      }
      if (message?.type === "sync-now") {
        const result = await syncPolicy();
        await configureAlarm(await getPolicy());
        sendResponse({ ok: true, result });
        return;
      }
      if (message?.type === "get-status") {
        const data = await chrome.storage.local.get(["appliedRuleCount", "appliedAt", "lastSyncAt", "lastSyncError"]);
        sendResponse({ ok: true, status: data });
        return;
      }
      sendResponse({ ok: false, error: "Unknown message" });
    } catch (error) {
      sendResponse({ ok: false, error: String(error?.message || error) });
    }
  })();
  return true;
});
