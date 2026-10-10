// No GitHub token/API or dependency install. Used by the optional CI mirror.
const { execFileSync } = require("node:child_process");
function frontendChanged(files) {
  return files.some(file => file.startsWith("apps/cansim-desktop/") ||
    file.startsWith(".github/") || file.startsWith("scripts/ci/"));
}
function changedFiles(base, head, git = args => execFileSync("git", args, { encoding: "utf8" })) {
  if (!/^[0-9a-f]{40}$/i.test(base ?? "") || !/^[0-9a-f]{40}$/i.test(head ?? "") || /^0{40}$/.test(head)) {
    throw Error("Expected full base/head commit SHAs");
  }
  // An initial push has no parent. Otherwise include removals and both sides
  // of renames: moving a frontend file away still changes the frontend.
  const args = /^0{40}$/.test(base) ? ["ls-tree", "-r", "--name-only", "-z", head] :
    ["diff", "--no-renames", "--name-only", "--diff-filter=ACDMRT", "-z", base, head, "--"];
  return git(args).split("\0").filter(Boolean);
}
module.exports = { frontendChanged, changedFiles };
if (require.main === module) {
  try { console.log(frontendChanged(changedFiles(process.argv[2], process.argv[3])) ? "true" : "false"); }
  catch (error) { console.error(`Frontend change detection failed: ${error.message}`); process.exitCode = 1; }
}
