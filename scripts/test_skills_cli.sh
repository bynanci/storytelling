#!/usr/bin/env bash
set -euo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
source_skill="$repo/skills/storytelling"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export DISABLE_TELEMETRY=1 npm_config_ignore_scripts=true
skills=(npx --yes skills@1.8.1)

check_agents() {
  local installed=(.agents/skills/*)
  test "${#installed[@]}" -eq 1
  test "${installed[0]}" = .agents/skills/storytelling
  for target in .agents/skills/storytelling .claude/skills/storytelling; do
    diff -r "$source_skill/." "$target/."
  done
}

mkdir "$work/from-repo" "$work/from-npm" "$work/from-sync"

cd "$work/from-repo"
npm init --yes >/dev/null
# Select every discovered skill to catch duplicate or unintended entries.
"${skills[@]}" add "$repo" --skill '*' --agent codex claude-code --yes
check_agents

cd "$repo"
npm pack --silent --pack-destination "$work"
for project in from-npm from-sync; do
  cd "$work/$project"
  npm init --yes >/dev/null
  npm install --offline --save-dev --no-audit --no-fund "$work"/*.tgz
done

cd "$work/from-npm"
"${skills[@]}" add ./node_modules/@bynanci/storytelling/skills/storytelling --skill storytelling -a codex claude-code --copy -y
check_agents
test ! -L .agents/skills/storytelling
test ! -L .claude/skills/storytelling

# SK-D01: two local tarballs can carry the same development version.
# Only the scratch copy gets a distinguishing line. No upgrade is published.
mkdir "$work/revision-b" "$work/pack-b"
cp "$repo"/{package.json,LICENSE,README.md,README.en.md,README.zh-TW.md} "$work/pack-b/"
mkdir "$work/pack-b/skills"
cp -R "$source_skill" "$work/pack-b/skills/storytelling"
printf '\nOffline update rehearsal.\n' >> "$work/pack-b/skills/storytelling/SKILL.md"
(cd "$work/pack-b" && npm pack --offline --silent --pack-destination "$work/revision-b")
cp package.json "$work/package-a.json"
cp package-lock.json "$work/lock-a.json"
printf 'Keep this project note.\n' > rough-cut.txt
cp rough-cut.txt "$work/original-note"
installed_skill=node_modules/@bynanci/storytelling/skills/storytelling

check_copies() {
  local expected="$1" copy
  for copy in .agents/skills/storytelling .claude/skills/storytelling; do
    test -d "$copy" || return 1
    test ! -L "$copy" || return 1
    diff -qr "$expected/." "$copy/." || return 1
  done
}

echo "SK-D01: update dependency between same-version tarballs"
npm install --offline --save-dev --no-audit --no-fund "$work/revision-b"/*.tgz
diff -qr "$work/pack-b/skills/storytelling/." "$installed_skill/."
check_copies "$source_skill"
refresh_verified_copies() {
  "${skills[@]}" add "./$installed_skill" --skill storytelling -a codex claude-code --copy -y
}
refresh_verified_copies
check_copies "$installed_skill"

echo "SK-D01: restore the original dependency and verify both agent copies"
cp "$work/package-a.json" package.json
cp "$work/lock-a.json" package-lock.json
npm ci --offline --no-audit --no-fund
diff -qr "$source_skill/." "$installed_skill/."
check_copies "$work/pack-b/skills/storytelling"
refresh_verified_copies
check_copies "$installed_skill"
cmp package-lock.json "$work/lock-a.json"

echo "SK-D01: remove only the development dependency"
npm uninstall --offline --save-dev --no-audit --no-fund @bynanci/storytelling
test ! -e node_modules/@bynanci/storytelling
node -e '
  const pkg = require("./package.json");
  const lock = require("./package-lock.json");
  if (pkg.devDependencies?.["@bynanci/storytelling"] ||
      lock.packages["node_modules/@bynanci/storytelling"]) process.exit(1);
'
check_copies "$source_skill"
# Retire only these two verified copies. Keep the originals for recovery.
mv .agents/skills/storytelling "$work/retired-codex"
mv .claude/skills/storytelling "$work/retired-claude"
test ! -e .agents/skills/storytelling
test ! -e .claude/skills/storytelling
diff -qr "$source_skill/." "$work/retired-codex/."
diff -qr "$source_skill/." "$work/retired-claude/."
cmp rough-cut.txt "$work/original-note"
echo "SK-D01: offline dependency and copy checks passed"

cd "$work/from-sync"
sync_args=(experimental_sync --include @bynanci/storytelling --no-remote --agent codex claude-code --yes)
"${skills[@]}" "${sync_args[@]}" --no-frozen-lockfile
check_agents
cp skills-lock.json "$work/before-replay.json"
"${skills[@]}" "${sync_args[@]}" --frozen-lockfile
cmp skills-lock.json "$work/before-replay.json"
check_agents
