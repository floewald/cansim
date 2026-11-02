export type AiClientFormat = 'generic' | 'vscode';

// Only adapt the client envelope. The native owner supplies the executable,
// ephemeral endpoint, credential and exact grant; formatting cannot widen it.
export function formatAiConfig(config: string | null, format: AiClientFormat): string {
  if (!config) return '';
  const parsed = JSON.parse(config);
  const server = parsed?.mcpServers?.cansim;
  if (!server || typeof server.command !== 'string' || !Array.isArray(server.args)) {
    throw new Error('Native MCP configuration is unavailable. Disable and re-enable access.');
  }
  return JSON.stringify(format === 'vscode'
    ? {servers: {cansim: {type: 'stdio', ...server}}}
    : parsed, null, 2);
}
