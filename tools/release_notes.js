// Used by .github/workflows/release.yml.
// node tools/release_notes.js v1.2.3 notes.md
// Fails unless the tag, package.json and Cargo.toml agree, then writes that version's CHANGELOG.md section.
const fs = require("fs");

const [tag, out] = process.argv.slice(2);
const fail = (message) => {
  console.error(message);
  process.exit(1);
};
const read = (file) => fs.readFileSync(file, "utf8").replace(/\r\n/g, "\n");

if (!/^v\d+\.\d+\.\d+$/.test(tag)) fail(`Tag "${tag}" is not of the form v1.2.3`);
const version = tag.slice(1);

const npm = JSON.parse(read("package.json")).version;
const cargo = read("Cargo.toml").match(/^\[package\][^[]*?^version\s*=\s*"([^"]+)"/m)?.[1];
if (npm !== version || cargo !== version)
  fail(`Versions disagree: tag ${version}, package.json ${npm}, Cargo.toml ${cargo}`);

const section = read("CHANGELOG.md")
  .split(/^## /m)
  .find((s) => s.split("\n")[0].trim() === tag);
const notes = section?.slice(section.indexOf("\n") + 1).trim();
if (!notes) fail(`CHANGELOG.md has no "## ${tag}" section with text in it`);

fs.writeFileSync(out, notes + "\n");
