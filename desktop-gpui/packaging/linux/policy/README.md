# linux/policy/ — the managed-policy sample and the policy install paths.
#
# `policy.json` is the sample an administrator installs. The install path
# is per OS:
#
# | OS | Path | Format |
# |----|------|--------|
# | macOS | `/Library/Managed Preferences/<bundle-id>.plist` | plist |
# | macOS | `/Library/Application Support/<App>/policy.json` | JSON |
# | Windows | `%PROGRAMDATA%\<App>\policy.json` | JSON |
# | Windows | `HKLM\SOFTWARE\Policies\<Vendor>\<App>` | registry |
# | Linux | `/etc/<app>/policy.json` | JSON |
# | Linux | `/etc/<app>/policy.d/*.json` | JSON, one per file |
#
# The Linux paths are the two the `policy.json` sample is installed to.
# The `<app>` token is the product token; the release job substitutes it
# when it renders the sample.
#
# The key names are the ones `crates/contracts/src/policy.rs` parses, and
# the schema is `contracts/v1/policy.schema.json`. A key the parser does
# not know is ignored — which is why an operator locks a key by NAME in
# `locked_keys`: the lock applies even when the value comes from a weaker
# layer.
#
# The precedence is strongest first:
#
# ```text
# managed policy (locks keys) > environment > user > defaults
# ```
#
# The reader is defensive: a malformed policy must not crash the app, and
# an unreadable key must not silently unlock a locked setting.
