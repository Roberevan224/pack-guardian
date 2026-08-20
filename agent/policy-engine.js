const fs = require('fs');
const path = require('path');

const DEFAULT_POLICY = Object.freeze({
  enabled: true,
  blockedCategories: ['adult', 'gambling'],
  blockedDomains: [],
  allowedDomains: []
});

function normalizePolicy(input = {}) {
  return {
    enabled: input.enabled !== false,
    blockedCategories: Array.isArray(input.blockedCategories) ? [...new Set(input.blockedCategories.map(String))] : [...DEFAULT_POLICY.blockedCategories],
    blockedDomains: Array.isArray(input.blockedDomains) ? [...new Set(input.blockedDomains.map(String))] : [],
    allowedDomains: Array.isArray(input.allowedDomains) ? [...new Set(input.allowedDomains.map(String))] : []
  };
}

function domainMatches(hostname, rule) {
  const h = String(hostname || '').toLowerCase().replace(/^www\./, '');
  const r = String(rule || '').toLowerCase().replace(/^\*\./, '').replace(/^www\./, '');
  return h === r || h.endsWith(`.${r}`);
}

function isBlocked(hostname, policy) {
  const p = normalizePolicy(policy);
  if (!p.enabled) return false;
  if (p.allowedDomains.some(d => domainMatches(hostname, d))) return false;
  return p.blockedDomains.some(d => domainMatches(hostname, d));
}

function loadPolicy(file) {
  try { return normalizePolicy(JSON.parse(fs.readFileSync(file, 'utf8'))); }
  catch { return DEFAULT_POLICY; }
}

function savePolicy(file, policy) {
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, JSON.stringify(normalizePolicy(policy), null, 2), 'utf8');
}

module.exports = { DEFAULT_POLICY, normalizePolicy, domainMatches, isBlocked, loadPolicy, savePolicy };
