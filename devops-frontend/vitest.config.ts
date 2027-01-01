// <app> - unit test configuration. Tests run in the node environment (no
// DOM): the artifact-contract, seal, render-config and smoke suites are
// hermetic - they read files and run shell scripts, never a browser.
import { defineConfig } from "vitest/config";

export default defineConfig({
  test: {
    environment: "node",
    include: ["tests/**/*.{test,spec}.ts"],
  },
});
