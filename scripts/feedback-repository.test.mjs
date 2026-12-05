import test from "node:test";
import assert from "node:assert/strict";
import { resolveFeedbackRepository } from "./feedback-repository.mjs";

test("explicit targets override CI and local origin; empty disables feedback", () => {
  const origin = () => "git@github.com:example/fork.git";
  assert.equal(resolveFeedbackRepository({
    VITE_FEEDBACK_REPOSITORY: "example/source",
    GITHUB_REPOSITORY: "example/ci",
  }, origin), "example/source");
  assert.equal(resolveFeedbackRepository({
    VITE_FEEDBACK_REPOSITORY: "",
    GITHUB_REPOSITORY: "example/ci",
  }, origin), null);
  assert.equal(resolveFeedbackRepository({ GITHUB_REPOSITORY: "example/ci" }, origin), "example/ci");
});

test("GitHub clones use origin while archives and unrelated hosts omit the link", () => {
  for (const origin of ["git@github.com:example/source.git", "https://github.com/example/source.git/"]) {
    assert.equal(resolveFeedbackRepository({}, () => origin), "example/source");
  }
  assert.equal(resolveFeedbackRepository({}, () => "https://elsewhere.invalid/example/source"), null);
  assert.equal(resolveFeedbackRepository({}, () => { throw Error("No git checkout"); }), null);
  assert.equal(resolveFeedbackRepository({}, () => "https://private@github.com/example/source.git"), null);
});

test("malformed explicit destinations fail rather than silently routing feedback elsewhere", () => {
  for (const value of ["https://github.com/example/source", "../source", "example/..", "example/source/issues", "example/source?query"]) {
    assert.throws(() => resolveFeedbackRepository({ VITE_FEEDBACK_REPOSITORY: value }));
  }
});
