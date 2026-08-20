const DEFAULT_POLICY = {
  enabled: true,
  blockedCategories: ["adult", "gambling"],
  blockedDomains: []
};

chrome.runtime.onInstalled.addListener(async () => {
  const { policy } = await chrome.storage.local.get("policy");
  if (!policy) await chrome.storage.local.set({ policy: DEFAULT_POLICY });
});

chrome.runtime.onMessage.addListener((message, sender, sendResponse) => {
  if (message?.type === "get-policy") {
    chrome.storage.local.get("policy").then(({ policy }) => sendResponse(policy || DEFAULT_POLICY));
    return true;
  }
});
