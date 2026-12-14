import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join, resolve } from "node:path";

const test = process.argv.includes("--test-identity");
const name = test ? "Lector.LocalPackagingTest" : process.env.STORE_IDENTITY_NAME;
const publisher = test ? "CN=Lector Local Packaging Test" : process.env.STORE_PUBLISHER;
const display = test ? "Lector packaging test" : process.env.STORE_DISPLAY_NAME;
const author = test ? "Lector local test" : process.env.STORE_PUBLISHER_DISPLAY_NAME;
if (!/^[A-Za-z0-9.-]{3,50}$/.test(name ?? "") || !publisher?.startsWith("CN=") || !display || !author)
  throw Error("Supply the four identity values from Partner Center, or use --test-identity");
const xml = s => s.replaceAll("&", "&amp;").replaceAll('"', "&quot;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");
const { version } = JSON.parse(readFileSync("package.json"));
const sdk = join(process.env["ProgramFiles(x86)"], "Windows Kits/10/bin");
const tool = readdirSync(sdk).sort((a,b) => b.localeCompare(a, "en", { numeric: true }))
  .map(v => join(sdk,v,"x64/MakeAppx.exe")).find(path => existsSync(path));
if (!tool) throw Error("Install the Windows SDK with MakeAppx");
const base = resolve("src-tauri/target/store");
mkdirSync(base, {recursive:true});
const work = mkdtempSync(join(base, "build-"));
const payload = join(work, "payload");
const assets = join(payload, "Assets");
mkdirSync(assets, { recursive:true });
const tauri = (...args) => execFileSync(process.execPath, ["node_modules/@tauri-apps/cli/tauri.js", ...args], {
  stdio:"inherit", env: {...process.env, CARGO_TARGET_DIR:resolve("src-tauri/target"),
    CARGO_ENCODED_RUSTFLAGS:["--remap-path-prefix=" + homedir() + "=/build", "-C", "link-arg=/PDBALTPATH:%_PDB%"].join("\x1f")}
});
tauri("build", "--no-bundle", "--features", "store", "--config",
  JSON.stringify({identifier: "com.byjacknicholson.lector.store", plugins: {updater: null}}), "--", "--locked");
const exe = "lector-windows.exe";
const binary = join("src-tauri/target/release", exe);
const bytes = readFileSync(binary).toString("latin1").replaceAll("\x00","");
if (/[a-z]:[\\/]users[\\/]|releases\/latest\/download\/latest\.json|Check automatically/i.test(bytes))
  throw Error("A local path or the direct updater was included in the Store package");
copyFileSync(binary,join(payload,exe));
for (const file of ["LICENSE","THIRD-PARTY-NOTICES.txt","PRIVACY.md","SUPPORT.md","BRANDING.md"])
  copyFileSync(file,join(payload,file));
tauri("icon","src-tauri/icons/icon.png","-o",join(work,"icons"));
for (const file of ["StoreLogo.png","Square44x44Logo.png","Square150x150Logo.png"])
  copyFileSync(join(work,"icons",file),join(assets,file));
writeFileSync(join(payload,"AppxManifest.xml"), `<?xml version="1.0" encoding="utf-8"?>
<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10"
 xmlns:uap="http://schemas.microsoft.com/appx/manifest/uap/windows10"
 xmlns:uap7="http://schemas.microsoft.com/appx/manifest/uap/windows10/7"
 xmlns:desktop="http://schemas.microsoft.com/appx/manifest/desktop/windows10"
 xmlns:rescap="http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities"
 IgnorableNamespaces="uap uap7 desktop rescap">
 <Identity Name="${xml(name)}" Publisher="${xml(publisher)}" Version="${version}.0" ProcessorArchitecture="x64"/>
 <Properties><DisplayName>${xml(display)}</DisplayName><PublisherDisplayName>${xml(author)}</PublisherDisplayName><Logo>Assets\\StoreLogo.png</Logo></Properties>
 <Dependencies><TargetDeviceFamily Name="Windows.Desktop" MinVersion="10.0.22000.0" MaxVersionTested="10.0.26100.0"/></Dependencies>
 <Resources><Resource Language="en-US"/></Resources>
 <Applications>
  <Application Id="Lector" Executable="${exe}" EntryPoint="Windows.FullTrustApplication">
   <uap:VisualElements DisplayName="${xml(display)}" Description="Playback controls for your Windows taskbar" BackgroundColor="transparent"
      Square150x150Logo="Assets\\Square150x150Logo.png" Square44x44Logo="Assets\\Square44x44Logo.png"/>
   <Extensions><desktop:Extension Category="windows.startupTask" Executable="${exe}" EntryPoint="Windows.FullTrustApplication">
    <desktop:StartupTask TaskId="LectorStartup" Enabled="false" DisplayName="${xml(display)}"/>
   </desktop:Extension></Extensions>
  </Application>
 </Applications>
 <Capabilities>
  <uap7:Capability Name="globalMediaControl"/>
  <rescap:Capability Name="runFullTrust"/>
 </Capabilities>
</Package>`);
const file = join(base, `Lector-${version}-x64${test ? "-TEST-ONLY" : ""}.msix`);
execFileSync(tool, ["pack", "/d", payload, "/p", file, "/o"], {stdio:"inherit"});
console.log(test ? "Test identity only. Do not submit." : "Unsigned package for Partner Center.", file);
