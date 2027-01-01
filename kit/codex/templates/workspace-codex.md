## 17. Model Routing

Record the approved launcher (`codex-ollama` or `codex-openai`) and project
policy in `AGENTS.md`. Agents inherit that model. Document any explicit,
operator-approved override without embedding credentials.

## 18. Skills to Use During Build

Name each skill, its source and its fallback. Reference installed skills by
`$name`. Keep third-party plugins optional and namespaced.

## 19. Agent Workspace

Place real files under `workspace/` in a bundle and fenced blocks in a
single-file blueprint.

### 19.1 `AGENTS.md`

Give the target commands first, followed by the language, conventions and
gates. Stay within 200 lines. Preserve existing project instructions.

### 19.2 Project roles

Include any required `.codex/agents/<role>-codex.toml` definitions with a name,
description and instructions. Inherit the provider and model.

### 19.3 Permissions review

List each verification command and required resource. Document operator
decisions for access beyond the sandbox. Never grant trust in a bundle.

### 19.4 Project skills

Use `.agents/skills/<name>/SKILL.md` with name and description frontmatter.
Keep required assets beside the skill and link them using relative paths.

### 19.5 Path-specific guidance

Use nested `AGENTS.md` files or explicitly referenced playbook maps to scope
the applicable stack and cross-cutting rules.
