// <app> - ESLint 9 flat config.
//
// Two layers of rules:
//   - type-aware TypeScript rules over the sources, the build configs and
//     the tests;
//   - the host-portability wall of PLAYBOOK_DEVOPS_FRONTEND rule 9: src/
//     never imports a host SDK (no wrangler, no next, no aws-sdk) and no
//     absolute host URL. Host features live in deploy/, never in
//     application code, so the same bundle ships to every host.
//
// Every rule is scoped by directory, never by file name, so a new file can
// be added without touching this config.
import js from "@eslint/js";
import globals from "globals";
import tseslint from "typescript-eslint";

// Host SDKs and host-only globals: forbidden in src/ so the artifact stays
// portable across Cloudflare, AWS, Nginx and every other host.
const HOST_SDKS = [
  "wrangler",
  "@cloudflare/workers-types",
  "next",
  "@vercel/node",
  "@netlify/functions",
  "firebase",
  "firebase-admin",
  "@aws-sdk/client-s3",
  "@aws-sdk/client-cloudfront",
  "@azure/static-web-apps-cli",
  "googleapis",
];

export default tseslint.config(
  {
    ignores: [
      "dist/**",
      "node_modules/**",
      "coverage/**",
      ".claude/**",
      "evals/fixtures/**",
      "deploy/**",
    ],
  },
  js.configs.recommended,
  {
    // TypeScript files outside the type-aware set still need the TS parser.
    files: ["**/*.{ts,tsx}"],
    languageOptions: { parser: tseslint.parser },
  },
  {
    // Type-aware rules: sources, build configs and tests.
    files: ["src/**/*.ts", "tests/**/*.ts", "vite.config.ts", "vitest.config.ts"],
    extends: [tseslint.configs.recommendedTypeChecked],
    languageOptions: {
      parserOptions: {
        project: ["./tsconfig.json", "./tsconfig.test.json"],
        tsconfigRootDir: import.meta.dirname,
      },
      globals: { ...globals.browser },
    },
    rules: {
      "@typescript-eslint/no-unused-vars": [
        "error",
        { argsIgnorePattern: "^_", varsIgnorePattern: "^_" },
      ],
      "@typescript-eslint/no-explicit-any": "error",
    },
  },
  {
    // Node-side files: build configs, tests and the evals.
    files: [
      "vite.config.ts",
      "vitest.config.ts",
      "**/*.config.mjs",
      "tests/**/*.ts",
      "evals/**/*.{ts,mjs}",
      "scripts/**/*.{ts,mjs}",
    ],
    languageOptions: { globals: { ...globals.node } },
  },
  {
    // The host-portability wall (PLAYBOOK_DEVOPS_FRONTEND rule 9): the
    // application code never imports a host SDK. The host recipe lives in
    // deploy/ and is applied by the host, not by the bundle.
    files: ["src/**/*.ts"],
    rules: {
      "no-restricted-imports": [
        "error",
        {
          paths: HOST_SDKS.map((name) => ({
            name,
            message:
              "src/ must stay host-portable: host SDKs live in deploy/, never in the bundle " +
              "(PLAYBOOK_DEVOPS_FRONTEND rule 9).",
          })),
        },
      ],
    },
  },
);
