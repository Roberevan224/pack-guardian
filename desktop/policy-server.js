const http = require('http');
const fs = require('fs');
const path = require('path');

const POLICY_PORT = 48721;
const POLICY_PATH = path.join(__dirname, 'policy.json');

function readPolicy() {
  try {
    return JSON.parse(fs.readFileSync(POLICY_PATH, 'utf8'));
  } catch {
    return {
      version: 1,
      enabled: true,
      categories: { adult: true, gambling: true, malware: true },
      blockedDomains: [],
      allowedDomains: [],
      updatedAt: null
    };
  }
}

function writePolicy(policy) {
  const normalized = {
    version: 1,
    enabled: policy.enabled !== false,
    categories: {
      adult: policy.categories?.adult !== false,
      gambling: policy.categories?.gambling !== false,
      malware: policy.categories?.malware !== false
    },
    blockedDomains: Array.isArray(policy.blockedDomains) ? [...new Set(policy.blockedDomains.map(String).map(v => v.trim().toLowerCase()).filter(Boolean))] : [],
    allowedDomains: Array.isArray(policy.allowedDomains) ? [...new Set(policy.allowedDomains.map(String).map(v => v.trim().toLowerCase()).filter(Boolean))] : [],
    updatedAt: new Date().toISOString()
  };
  fs.writeFileSync(POLICY_PATH, JSON.stringify(normalized, null, 2));
  return normalized;
}

function send(res, status, data) {
  res.writeHead(status, {
    'Content-Type': 'application/json; charset=utf-8',
    'Access-Control-Allow-Origin': '*',
    'Access-Control-Allow-Headers': 'Content-Type'
  });
  res.end(JSON.stringify(data));
}

function startPolicyServer() {
  const server = http.createServer((req, res) => {
    if (req.method === 'OPTIONS') {
      res.writeHead(204, {
        'Access-Control-Allow-Origin': '*',
        'Access-Control-Allow-Methods': 'GET, OPTIONS',
        'Access-Control-Allow-Headers': 'Content-Type'
      });
      return res.end();
    }

    if (req.method === 'GET' && req.url === '/policy') {
      return send(res, 200, readPolicy());
    }

    if (req.method === 'GET' && req.url === '/health') {
      return send(res, 200, { name: 'Pack Guardian Policy Service', status: 'online', version: 1 });
    }

    return send(res, 404, { error: 'Not found' });
  });

  server.listen(POLICY_PORT, '127.0.0.1', () => {
    console.log(`[Pack Guardian] Policy service listening on http://127.0.0.1:${POLICY_PORT}`);
  });

  server.on('error', (error) => {
    console.warn('[Pack Guardian] Policy service unavailable:', error.message);
  });

  return server;
}

module.exports = { startPolicyServer, readPolicy, writePolicy, POLICY_PATH, POLICY_PORT };
