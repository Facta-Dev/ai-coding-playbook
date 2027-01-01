# Permissions register

The permission catalog and the server-vs-UX responsibility matrix.

**The server authorizes. The client hides.** The desktop app may disable or
hide a control based on the cached permissions and the user's role, so the
interface does not offer an action that will be refused. It never grants:
the authoritative check is server-side on every protected action.

The catalog itself is `contracts/v1/permissions.json`. The codes are
`module.resource.action`, for example `projects.project.read`.

## The matrix

| Permission | The client may | The client must not | The server enforces |
|------------|----------------|---------------------|---------------------|
| `<module>.<resource>.read` | show the data, cache it, hide the surface when absent | decide that the data is absent | authorize the read on every request |
| `<module>.<resource>.write` | enable the control, validate the input locally | treat a local validation as the authorisation | authorize the write |
| `<module>.<resource>.delete` | confirm the destructive action | perform it optimistically | authorize and audit the delete |
| `<module>.<resource>.admin` | show the admin shell | widen the user's own permissions | enforce the role, server-side |

## The role and the shell

The `userType` (`app`, `admin`, `partner`) selects the **UX and the
routing**. It is never an authorisation: a user with the `admin` shell but
without the permission sees the shell and is refused the action, exactly as
a user without the shell is.

## The state, not the flag

A missing permission is a **state**, not an error: the surface renders
`Forbidden`, which is distinct from `Error` and from `PolicyBlocked`. The
client hides the control when it can; when the action is attempted anyway,
the forbidden state is what the user sees.

## The policy lock is not a permission

A managed-policy lock and a missing permission produce different UI:
`PolicyBlocked` says the administrator set it, `Forbidden` says you are not
allowed. The client must not blur them — the user needs to know whether to
ask the administrator or to ask for access.

## Adding a permission

A new permission is a contract change: it lands in
`contracts/v1/permissions.json` with its version bump, the server enforces
it, the client's UI reacts to it, and the entry in this table is updated in
the same change.
