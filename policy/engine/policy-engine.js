const fs = require('fs');
const crypto = require('crypto');

function stable(value) {
  return JSON.stringify(value, Object.keys(value || {}).sort());
}

function fingerprint(policy) {
  return crypto.createHash('sha256').update(stable(policy)).digest('hex');
}

function normalize(source, input) {
  const p = input || {};
  return {
    id: String(p.id || p.profileId || fingerprint(p).slice(0, 16)),
    source: String(source),
    name: String(p.name || `${source} policy`),
    enabled: p.enabled !== false,
    categories: { ...(p.categories || {}) },
    blockedDomains: [...new Set((p.blockedDomains || []).map(String))],
    allowedDomains: [...new Set((p.allowedDomains || []).map(String))],
    schedule: p.schedule || {},
    readOnly: Boolean(p.readOnly),
    importedAt: new Date().toISOString()
  };
}

function analyze(policies) {
  const allBlocked = new Map();
  const allAllowed = new Map();
  const recommendations = [];
  const conflicts = [];

  for (const policy of policies) {
    for (const d of policy.blockedDomains) {
      if (!allBlocked.has(d)) allBlocked.set(d, []);
      allBlocked.get(d).push(policy.source);
    }
    for (const d of policy.allowedDomains) {
      if (!allAllowed.has(d)) allAllowed.set(d, []);
      allAllowed.get(d).push(policy.source);
    }
  }

  for (const [domain, sources] of allBlocked) {
    if (allAllowed.has(domain)) {
      conflicts.push({ type: 'allow-block-conflict', domain, blockedBy: sources, allowedBy: allAllowed.get(domain) });
    }
  }

  const categories = new Set();
  for (const p of policies) Object.keys(p.categories).forEach(c => categories.add(c));
  if (!categories.has('adult')) recommendations.push({ type: 'coverage-gap', category: 'adult', action: 'review-and-enable-authorized-protection' });
  if (!categories.has('gambling')) recommendations.push({ type: 'coverage-gap', category: 'gambling', action: 'review-and-enable-authorized-protection' });

  return {
    policyCount: policies.length,
    categories: [...categories].sort(),
    conflicts,
    recommendations
  };
}

function buildCompatiblePolicy(policies, owner = 'pack-guardian') {
  const result = {
    profileId: `${owner}-${Date.now()}`,
    name: 'Pack Guardian Enhanced Policy',
    enabled: true,
    categories: {},
    blockedDomains: [],
    allowedDomains: [],
    schedule: {},
    provenance: []
  };

  for (const p of policies) {
    result.provenance.push({ source: p.source, id: p.id, readOnly: p.readOnly });
    for (const [key, value] of Object.entries(p.categories)) {
      if (result.categories[key] === undefined) result.categories[key] = value;
    }
    result.blockedDomains.push(...p.blockedDomains);
    result.allowedDomains.push(...p.allowedDomains);
  }

  result.blockedDomains = [...new Set(result.blockedDomains)];
  result.allowedDomains = [...new Set(result.allowedDomains)];
  return result;
}

function importPolicyFile(file, source) {
  const data = JSON.parse(fs.readFileSync(file, 'utf8'));
  return normalize(source || file, data);
}

module.exports = { normalize, analyze, buildCompatiblePolicy, importPolicyFile, fingerprint };

if (require.main === module) {
  const demo = [
    normalize('existing-browser-policy', { name: 'Existing browser policy', categories: { safeSearch: true }, blockedDomains: ['example.invalid'] }),
    normalize('existing-family-policy', { name: 'Family policy', categories: { adult: true, gambling: true }, blockedDomains: ['example.invalid'] })
  ];
  console.log(JSON.stringify({ policies: demo, analysis: analyze(demo), enhanced: buildCompatiblePolicy(demo) }, null, 2));
}
