// <app> - Vite build config for the deployable SPA.
//
// The build produces ONE artifact for every environment: no env vars are
// inlined, the runtime config is fetched from /config.json at boot. The
// output is content-hashed into assets/ so it can be served immutable;
// index.html stays the mutable entrypoint.
//
// Source maps are generated (sourcemap: true) but they are PRIVATE: the
// seal step keeps them out of the published artifact and uploads them to
// the error tracker instead (PLAYBOOK_DEVOPS_FRONTEND 3.2).
import { defineConfig } from "vite";

export default defineConfig({
  build: {
    outDir: "dist",
    assetsDir: "assets",
    sourcemap: true,
    // Deterministic, content-hashed file names. The hash is part of the
    // name, so a changed file always gets a new name and the old one can
    // be served immutable.
    rollupOptions: {
      output: {
        entryFileNames: "assets/[name]-[hash].js",
        chunkFileNames: "assets/[name]-[hash].js",
        assetFileNames: "assets/[name]-[hash][extname]",
      },
    },
  },
});
