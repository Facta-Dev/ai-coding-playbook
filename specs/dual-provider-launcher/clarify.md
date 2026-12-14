# Clarify — dual-provider launcher

Date: 2026-12-10

The request and the prior analysis already fixed the mechanism; the choices
below were defaulted rather than asked, because each has an obvious safe
answer and was shown in the proposal the user approved.

| # | Question | Decision | Reason |
|---|---|---|---|
| 1 | What does a bare `claude` do after `--provider=both`? | Anthropic: the global settings stay neutral, so the subscription is the default. | The user asked for a command that opens "claude"; Ollama-only users keep `--provider=ollama` for the old default. |
| 2 | Where do the wrappers live? | `<dest>/bin/` (kit-owned, hashed) plus symlinks in `~/.local/bin` (`--bin-dir`). | The installer only versions files under `<dest>`; symlinks stay stable across updates and `~/.local/bin` is a standard PATH entry. |
| 3 | Should the Anthropic overlay neutralize `ANTHROPIC_API_KEY`? | No. | An API key is a deliberate user credential; the overlay documents that it outranks the subscription instead of silently overriding it. |
| 4 | How is the legacy provider env removed? | Only keys whose value equals the shipped Ollama overlay value. | A user-modified gateway URL or token must survive the migration; the exact-value check removes what the installer wrote and nothing else. |
| 5 | Is `ollama launch claude` still supported? | It stays documented as a fallback and is marked superseded by `claude-ollama`. | It still works on a neutral machine, but it flattens the three tiers to one model. |
| 6 | What does `configure-repo.sh --provider=both` write? | A `<!-- model-routing:both -->` block describing overlay resolution. | The repo block is documentation; a dual machine must not claim one provider. |
| 7 | Does the Anthropic overlay override `ANTHROPIC_BASE_URL`/`AUTH_TOKEN`? | No; only the Ollama-specific model keys are neutralized, and the migration removes the exact Ollama endpoint/token from the user settings. | Overriding them would break a hand-configured corporate gateway, which the kit explicitly supports. |

Clarity gate:

- No `[NEEDS CLARIFICATION]` item remains.
- Every FR- has at least one AC-.
- Non-goals are explicit in the spec.
