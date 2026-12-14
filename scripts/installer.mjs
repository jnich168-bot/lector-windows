import { execFileSync } from "node:child_process";
import { readFileSync, readdirSync, renameSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";

if (process.platform !== "win32" || process.arch !== "x64") throw Error("Use x64 Windows");
const config = JSON.parse(readFileSync("src-tauri/tauri.conf.json"));
const manifest = JSON.parse(readFileSync("package.json"));
if (config.version !== manifest.version) throw Error("Version mismatch");
const out = "src-tauri/target/release";
const home = homedir();
const flags = [
  "--remap-path-prefix=" + home + "=/build",
  "-C", "link-arg=/PDBALTPATH:%_PDB%",
];
const env = { ...process.env, CARGO_ENCODED_RUSTFLAGS: flags.join("\x1f") };
const certificate = env.LECTOR_CERT_THUMBPRINT;
const beta = process.argv.includes("--beta");
if (beta && certificate) throw Error("Unset LECTOR_CERT_THUMBPRINT for an unsigned beta");
const options = [];
if (certificate) {
  if (!/^[0-9a-f]{40}$/i.test(certificate)) throw Error("Invalid signing thumbprint");
  options.push("--config", JSON.stringify({bundle:{windows:{
    certificateThumbprint: certificate, digestAlgorithm: "sha256",
    timestampUrl: "http://timestamp.digicert.com", tsp: true
  }}}));
}
delete env.RUSTFLAGS;
delete env.CARGO_TARGET_DIR;
execFileSync(process.execPath, ["node_modules/@tauri-apps/cli/tauri.js", "build",
  "--bundles", "nsis", "--features", beta ? "beta" : "direct-update", ...options, "--", "--locked"], { env, stdio: "inherit" });

const directory = join(out, "bundle/nsis");
const installers = readdirSync(directory).filter(file =>
  file.endsWith("_" + manifest.version + "_x64-setup.exe"));
if (installers.length !== 1) throw Error("Expected one versioned x64 installer");
for (const file of [join(out, manifest.name + ".exe"), join(directory, installers[0])]) {
  const data = readFileSync(file);
  for (const encoding of ["latin1", "utf16le"]) {
    const text = data.toString(encoding).replaceAll("\\", "/").toLowerCase();
    if (text.includes(home.replaceAll("\\", "/").toLowerCase()) ||
        /[a-z]:\/users\/|[a-z]:\/[^\x00\r\n]{1,180}\.pdb\x00/i.test(text)) {
      throw Error("Local path in " + file + ". Do not distribute.");
    }
  }
  console.log("Checked for local build paths:", file);
}
if (beta) {
  const path = join(directory, installers[0]);
  const output = path.replace(/-setup\.exe$/, "-beta-setup.exe");
  renameSync(path, output);
  console.log("Unsigned Windows beta:", output);
}
