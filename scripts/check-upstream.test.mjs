import test from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { upstreamStatus, needsCurrentUpstream, upstreamImpact } from "./check-upstream.mjs";

test("freshness distinguishes divergence from containing current upstream", t => {
  const cwd = mkdtempSync(join(tmpdir(), "tripviewer-upstream-"));
  t.after(() => rmSync(cwd, { recursive: true, force: true }));
  const env = { ...process.env, GIT_AUTHOR_NAME: "Fixture", GIT_COMMITTER_NAME: "Fixture",
    GIT_AUTHOR_EMAIL: "fixture@example.invalid", GIT_COMMITTER_EMAIL: "fixture@example.invalid" };
  const git = (...args) => execFileSync("git", args, { cwd, env, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] }).trim();
  git("init");
  git("-c", "commit.gpgsign=false", "commit", "--allow-empty", "-m", "base");
  const base = git("rev-parse", "HEAD");
  git("checkout", "-b", "upstream");
  git("-c", "commit.gpgsign=false", "commit", "--allow-empty", "-m", "upstream addition");
  const upstream = git("rev-parse", "HEAD");
  git("checkout", "-b", "fork", base);
  git("-c", "commit.gpgsign=false", "commit", "--allow-empty", "-m", "fork addition");
  const before = git("rev-parse", "HEAD");
  assert.deepEqual([upstreamStatus(upstream, "HEAD", cwd).behind, upstreamStatus(upstream, "HEAD", cwd).ahead], [1, 1]);
  assert.equal(git("rev-parse", "HEAD"), before, "check must not modify HEAD");
  git("-c", "commit.gpgsign=false", "merge", "--no-edit", upstream);
  assert.equal(upstreamStatus(upstream, "HEAD", cwd).current, true);
});

test("code and packaging require freshness; policy-only checks report drift", () => {
  for (const key of ["frontend", "backend", "bundle", "audit"]) assert.equal(needsCurrentUpstream({ [key]: true }), true);
  assert.equal(needsCurrentUpstream({ docs: true, tooling: true }), false);
});

test("impact lists upstream changes and exact overlapping paths without changing HEAD", t => {
  const cwd = mkdtempSync(join(tmpdir(), "tripviewer-impact-"));
  t.after(() => rmSync(cwd, { recursive: true, force: true }));
  const env = {
    ...process.env,
    GIT_AUTHOR_NAME: "Fixture",
    GIT_COMMITTER_NAME: "Fixture",
    GIT_AUTHOR_EMAIL: "fixture@example.invalid",
    GIT_COMMITTER_EMAIL: "fixture@example.invalid",
  };
  const git = (...args) => execFileSync("git", args, {
    cwd, env, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"],
  }).trim();
  const write = (path, content) => writeFileSync(join(cwd, path), content);
  const commit = (subject) => {
    git("add", ".");
    git("-c", "commit.gpgsign=false", "commit", "-m", subject);
  };
  git("init");
  mkdirSync(join(cwd, "src"));
  write("src/shared.ts", "export const shared = 0;\n");
  commit("baseline");
  const base = git("rev-parse", "HEAD");
  git("checkout", "-b", "upstream");
  write("src/shared.ts", "export const shared = 1;\n");
  write("src/upstream.ts", "export const upstream = 1;\n");
  commit("upstream changes");
  git("checkout", "-b", "fork", base);
  write("src/shared.ts", "export const shared = 2;\n");
  write("src/fork.ts", "export const fork = 1;\n");
  commit("fork changes");
  const head = git("rev-parse", "HEAD");

  const impact = upstreamImpact("upstream", "HEAD", cwd);
  assert.equal(impact.base, base);
  assert.equal(impact.scope.frontend, true);
  assert.deepEqual(impact.upstreamPaths, ["src/shared.ts", "src/upstream.ts"]);
  assert.deepEqual(impact.overlappingPaths, ["src/shared.ts"]);
  assert.equal(git("rev-parse", "HEAD"), head);
});
