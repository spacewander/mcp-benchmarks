import http from 'k6/http';

//const url = 'http://localhost:3000'; // for AgentGateway
const url = 'http://localhost:1975/mcp'; // for Envoy AI Gateway

const headers = {
  Accept: 'application/json, text/event-stream',
  'Content-Type': 'application/json',
};

const body = JSON.stringify({
  method: 'initialize',
  params: {
    protocolVersion: '2025-06-18',
    capabilities: {},
    clientInfo: {
      name: 'example-client',
      version: '1.0.0',
    },
  },
  jsonrpc: '2.0',
  id: 0,
});

export default function () {
  http.post(url, body, { headers });
}

