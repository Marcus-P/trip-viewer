import { execFileSync } from "node:child_process";

const REPOSITORY = /^[A-Za-z0-9][A-Za-z0-9-]*\/[A-Za-z0-9_.-]+$/;

export function resolveFeedbackRepository(env = process.env, readOrigin = () =>
  execFileSync("git", ["remote", "get-url", "origin"], {
    encoding: "utf8",
    stdio: ["ignore", "pipe", "ignore"],
  }).trim(),
) {
  // An explicit empty setting disables feedback links, including in CI.
  const configured = env.VITE_FEEDBACK_REPOSITORY ?? env.GITHUB_REPOSITORY;
  if (configured !== undefined) {
    const repository = configured.trim();
    if (repository === "") return null;
    if (!REPOSITORY.test(repository) || repository.endsWith("/.") || repository.endsWith("/..")) {
      throw new Error("Feedback repository must be owner/repository, or empty to disable it.");
    }
    return repository;
  }

  // Source archives need an explicit setting; never guess another fork's owner.
  try {
    const match = /^(?:https:\/\/github\.com\/|git@github\.com:)([^\s]+?)\/?$/.exec(readOrigin());
    const repository = match?.[1].replace(/\.git$/, "");
    return repository && REPOSITORY.test(repository) &&
      !repository.endsWith("/.") && !repository.endsWith("/..")
      ? repository
      : null;
  } catch {
    return null;
  }
}
