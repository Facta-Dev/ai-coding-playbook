# 09 — Managed Enterprise Policy

How an organisation governs the CLI on a fleet it does not control.

## The model

The administrator's policy sits **above** every user-controlled layer and
**locks** the keys it governs. A user can set a value; the policy can
overrule it and the CLI reports the value as locked.

```text
managed policy  >  CLI flags  >  env  >  project local  >  project  >  user  >  defaults
   (locks keys)
```

A locked key is not merely overridden — it is *reported* as overridden, so
`cli config list` and `cli status` show the user that the value is not
theirs to change.

## The policy keys

```json
{
  "apiBaseUrl": "https://api.enterprise.example.com",
  "idp": { "issuer": "https://auth.enterprise.example.com/", "clientId": "myapp-enterprise-cli" },
  "updates": {
    "channel": "stable",
    "disabled": false,
    "pinnedVersion": null,
    "mirrorUrl": "https://artifacts.enterprise.example.com/myapp"
  },
  "telemetry": "errors",
  "permissions": { "deny": ["Shell(curl * | sh*)", "Shell(rm -rf /)", "Read(./.env)"] },
  "disableBypassPermissionsMode": true,
  "allowManagedHooksOnly": true,
  "proxy": "https://proxy.enterprise.example.com",
  "killSwitch": false,
  "featureFlags": { "betaTools": false },
  "retentionDays": 7,
  "supportContact": "support@example.com"
}
```

## The delivery locations

| Platform | Location |
| --- | --- |
| Linux | `/etc/<tool>/managed-settings.json` |
| macOS | `/Library/Application Support/<Tool>/managed-settings.json`, or an MDM configuration profile |
| Windows | `%PROGRAMDATA%\<Tool>\managed-settings.json`, or the Registry |

`crates/cli/src/adapters/paths.rs::managed_policy_locations()` lists the
platform's candidate locations.

## The state of this slice

**The policy reader is not wired.** The precedence resolver *is* — it takes
a `managed_policy` map and applies it last with `locked_by_policy = true`,
and the unit test asserts that a policy key overrides every other layer and
locks only the keys it governs.

What is missing is the *reader*: the code that finds the OS-policy file and
parses it. It is deliberately not faked. `cli config list` prints a note
that the managed-policy reader is not wired, so the CLI never implies a
policy it is not actually reading — a CLI that silently ignores an
enterprise policy is worse than one that says it cannot read it yet.

Wiring it is a small, well-scoped change: read the candidate path, parse it
as JSON, and hand the map to the resolver.

## The immutable rules

- a managed `permissions.deny` entry can never be relaxed by the user;
- `disableBypassPermissionsMode` removes the bypass mode entirely;
- `allowManagedHooksOnly` means only hooks delivered by the policy run;
- `killSwitch` disables the tool outright — a support lever, used carefully.
