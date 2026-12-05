// Resolved at build time from explicit configuration, CI, or a GitHub origin.
// Installed applications have no source checkout to inspect at runtime.
const repository = import.meta.env.VITE_FEEDBACK_REPOSITORY;

export const FEEDBACK_URL = repository
  ? `https://github.com/${repository}/issues/new`
  : null;
