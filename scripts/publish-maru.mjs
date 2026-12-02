// Publish against the version just read; the server rejects a concurrent update.
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const cli = fileURLToPath(new URL("../node_modules/maruaudio/bin/maru.mjs", import.meta.url));
const args = process.argv.slice(2);
if (args.some(arg => arg !== "--dry-run")) {
  console.error("Usage: npm run maru:publish -- [--dry-run]");
  process.exit(2);
}
const status = spawnSync(process.execPath, [cli, "firmware-status", "xentool", "--json"], {
  cwd: root, encoding: "utf8",
});
if (status.error) throw status.error;
let version;
if (status.status === 0) {
  const result = JSON.parse(status.stdout);
  version = result.version;
  if (!Number.isSafeInteger(version) || version < 1) {
    throw new Error("Maru returned an invalid publication version; nothing published.");
  }
} else {
  let error;
  try { error = JSON.parse(status.stderr).error; } catch {}
  if (!error?.message?.includes("firmware_publication_not_found")) {
    process.stderr.write(status.stderr || "Unable to read Maru publication status.\n");
    process.exit(status.status || 1);
  }
  // No author publication yet. Ownership is still enforced by the publish service.
  version = 0;
}
const published = spawnSync(process.execPath, [cli, "publish", ".", "--kind", "firmware",
  "--expected-version", String(version), ...args], { cwd: root, stdio: "inherit" });
if (published.error) throw published.error;
process.exit(published.status ?? 1);
