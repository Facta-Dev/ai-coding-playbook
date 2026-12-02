---
name: release-prep
description: "Cut an <app> release: version tag + CHANGELOG + release PR (no image publish)."
division: core
---

# /release-prep

## Delegate

Delegate to the **release-prep** skill. Activate when the request is to cut a release for <app> — determine the version bump from conventional commits, prepend the `CHANGELOG.md` section, and open the release PR (Node projects version by tag; there is no version field to bump in `package.json` for a library-style deployment). Publishing the container image to GHCR is a separate, `workflow_dispatch`-only `cd.yml` step this command never triggers.
