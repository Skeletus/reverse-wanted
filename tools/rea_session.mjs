// Task-local REA MCP client. Requests are JSON files; full responses stay on disk.
// This uses the existing installed REA package and never executes the target.
import { createRequire } from 'node:module';
import { pathToFileURL } from 'node:url';
import fs from 'node:fs/promises';
import path from 'node:path';

const [packageRoot, requestDir, outputDir, ghidraDir, javaHome] = process.argv.slice(2);
if (!javaHome) throw new Error('Usage: node rea_session.mjs REA_ROOT REQUEST_DIR OUTPUT_DIR GHIDRA_DIR JAVA_HOME');
const require = createRequire(path.join(packageRoot, 'package.json'));
const { Client } = await import(pathToFileURL(require.resolve('@modelcontextprotocol/client')));
const { StdioClientTransport } = await import(pathToFileURL(require.resolve('@modelcontextprotocol/client/stdio')));
await fs.mkdir(requestDir, { recursive: true });
await fs.mkdir(outputDir, { recursive: true });
const transport = new StdioClientTransport({
  command: process.execPath,
  args: [path.join(packageRoot, 'scripts', 'rea.mjs'), '--mcp'],
  env: { ...process.env, GHIDRA_INSTALL_DIR: ghidraDir, JAVA_HOME: javaHome,
    REA_ANALYSIS_PROVIDER: 'ghidra', REA_GHIDRA_STARTUP_TIMEOUT_MS: '1200000' },
  stderr: 'pipe',
});
transport.stderr?.on('data', chunk => fs.appendFile(path.join(outputDir, 'server-stderr.log'), chunk).catch(() => {}));
const client = new Client({ name: 'nfsmw-local-investigation', version: '1' });
const seen = new Set();
let opened = false;
try {
  await client.connect(transport, { timeout: 60000 });
  console.log('REA connected; waiting for request files.');
  while (true) {
    const files = (await fs.readdir(requestDir)).filter(x => x.endsWith('.json')).sort();
    let stop = false;
    for (const file of files) {
      if (seen.has(file)) continue;
      const request = JSON.parse(await fs.readFile(path.join(requestDir, file), 'utf8'));
      seen.add(file);
      console.log(JSON.stringify({ started: file, tool: request.name, at: new Date().toISOString() }));
      const response = await client.callTool(request, { timeout: 1260000 });
      await fs.writeFile(path.join(outputDir, file), JSON.stringify(response, null, 2), { flag: 'wx' });
      if (request.name === 'open_binary' && !response.isError) opened = true;
      if (request.name === 'close_binary' && !response.isError) { opened = false; stop = true; }
      console.log(JSON.stringify({ finished: file, error: response.isError ?? false, at: new Date().toISOString() }));
      if (stop) break;
    }
    if (stop) break;
    await new Promise(resolve => setTimeout(resolve, 500));
  }
} finally {
  if (opened) await client.callTool({ name: 'close_binary', arguments: {} }, { timeout: 60000 }).catch(() => {});
  await client.close();
}
