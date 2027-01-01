---
id: REA
version: 1.0.0
status: active
last_reviewed: 2026-11-17
review_cadence_days: 60
owner: security
depends_on: []
---

# PLAYBOOK_REA.md — Reverse-engineering playbook

## Parts

This playbook is split so each file stays navigable. Sections keep
their original numbers; a reference to a section not in this file lives in a
sibling part.

| Part | File | Covers |
|---|---|---|
| 1 | [`PLAYBOOK_REA.md`](PLAYBOOK_REA.md) | What these tools look like … 📱 Mobile app reversing |
| 2 | [`PLAYBOOK_REA_PART2.md`](PLAYBOOK_REA_PART2.md) | 🌐 Web, JS & protocol reversing … Add a repo |

REA: setup in 3 commands
Setup registers REA with every agent it finds on your machine (Claude Code, Codex, Cursor, Gemini CLI) and installs a matching REA skill. Restart Claude Code afterwards.
python
npx --yes rea-agents@latest setup


## 1. register the MCP + skill with your agents (Node 22.19+ or 24.11+)

# 2. check what works on this machine
npx -y rea-agents@latest doctor --json

# 3. see which analysis providers are available
npx -y rea-agents@latest providers --json

# optional: global CLI, so you can type `rea` directly
npm install --global rea-agents

# optional, Linux x64: Ghidra 12.1.4 + JDK 21 as a provider
export GHIDRA_INSTALL_DIR=/absolute/path/to/ghidra_12.1.4_PUBLIC
export JAVA_HOME=/absolute/path/to/jdk-21
rea doctor --json
python
{
  "mcpServers": {
    "rea": {
      "command": "npx",
      "args": ["-y", "rea-agents@latest", "mcp"]
    }
  }
}

REA: which tools Claude calls, by target
You never type these names. You describe the job and Opus 5.5 picks the tool. Knowing them helps you write prompts that point at the right one.

REA: the CLI, for when you want to look yourself
python
# what is this file?
rea inspect-artifact ./Target.dmg --json

# an Electron / JS app: map processes, IPC, modules
rea analyze-javascript-application ./Target.app --json

# a native binary through Ghidra, saved as a reusable snapshot
rea analyze ./target-bin --provider ghidra --snapshot /abs/path/analysis/program.json --json
rea search    ./target-bin "Export failed" --provider ghidra --json
rea function  ./target-bin exportReport --provider ghidra --json
rea decompile ./target-bin 0x1000 --provider ghidra --json
rea xrefs     ./target-bin 0x1000 --provider ghidra --json
rea trace     ./target-bin "search" --provider ghidra --json

# two builds side by side, then keep the evidence
rea compare ./v1.2/App ./v1.3/App
rea evidence-export ./evidence ./research/evidence-bundle
Output is TOON by default and JSON with --json. Every result carries an evidence_id, so MAP.md can cite the exact finding behind each line. 
Results from the target are marked untrusted_content: true, and REA tells the agent never to follow instructions found inside them.

REA prompts for Claude: 
Trace one feature. The prompt from REA's own README, written out properly: one feature, with evidence, then a spec for your version.
python
Use REA. Target: [/Applications/App.app], an app I own a licence for.
Feature: [pairing two devices and sending a file].

1. Inspect the artifact first and tell me what kind of app it is.
2. If it ships JavaScript, analyse it as a JavaScript application, then trace the feature end to end:
   UI action → handler → IPC channel → native module or network call.
3. Write research/FEATURE.md: each step, the file or function it lives in, and its evidence_id.
4. Anything you could not prove: record it as an unknown. Do not guess.
5. Finish with a spec for OUR version: same behaviour, our own code, our own protocol names.
Do not copy code, strings, icons or brand names from the target.
Fork audit. Before you fork an open-source app, check that the binary people download is really built from the repo you're forking.
python
Use REA. I am forking [REPO] (licence: [GPL-3.0]).
Source: ./upstream. Release I downloaded: ./release/[App].

1. Compare the source to the shipped bundle. List modules that exist in one but not the other.
2. Compare the export shapes of the main modules.
3. Write research/FORK.md: what matches, what differs, and which differences would break us.
4. List every file that must keep its licence header in our fork.
Every row cites an evidence_id.
Release diff. Point it at two builds of your own app before a release. It catches t he change you forgot to put in the changelog.
python
Use REA. Compare ./builds/[v1.2] with ./builds/[v1.3] of my own app.

1. List added, removed and changed functions and modules.
2. For each change, tell me which user-facing feature it touches.
3. Flag anything that touches file deletion, permissions or network calls. Those need a manual test.
4. Draft the changelog from the evidence, not from my commit messages.
Export the evidence bundle to ./research/release-[v1.3].
Native function. For a compiled app you're licensed to inspect. Start from a string you can see in the UI and walk back to the code.
python
Use REA with the [ghidra] provider. Binary: [./target-bin], licensed to me for analysis.

1. Open the binary. Search for the string "[Scan complete]".
2. Find the function that uses it, decompile it, and get its callers and callees.
3. Trace the call path from the UI entry point to that function.
4. Explain in plain English what the function does, with inputs, outputs and side effects.
5. Close the binary when done.
Output research/FUNC-[name].md with evidence_ids. Pseudocode stays in research/, never in src/.
Unknows ledger. The step that stops Claude from building on a guess. REA keeps a list of open questions that each have a status.
python
Use REA. Read research/MAP.md and research/FEATURE*.md.

1. For every claim without an evidence_id, record an unknown.
2. List all unknowns, grouped by feature.
3. For each one: can we resolve it with another REA tool? If yes, run it and update the unknown.
4. Whatever is still unknown: mark it "design our own" in MATRIX.md.
We start the build only when the list is empty or every item is "design our own".

Craft Anything: the 4-step loop
Craft Anything doesn't stop at a report. You give it a target (a URL, an app, a game, or - for nothing) and a sentence. It runs Claude Code through four steps:
Study - capture the target
Build - write your version
Check - compare to original
Ready - or refine again

Set-up Craft Anything:
python
git clone https://github.com/storytold/craft-anything && cd craft-anything

# the desktop app
cargo run --release -p craft-anything

# the CLI
cargo install --path apps/craft-anything-cli
craft-anything-cli doctor        # checks install, coding agents, engines

# it drives YOUR Claude Code, so sign in first
claude auth status || claude auth login

# Debian/Ubuntu desktop libraries
sudo apt-get install libxkbcommon-dev libwayland-dev libx11-dev libxrandr-dev libxi-dev libgl1-mesa-dev libgtk-3-dev

Craft Anything: rebuild commands:
The first four are the README's own examples. The last three are how I'd write them for projects like mine.
python
# from the README
craft-anything-cli rebuild https://example.com "Recreate this website"
craft-anything-cli rebuild - "A snake game in Rust" --rounds 1
craft-anything-cli rebuild https://example.com "Make the header blue" --continue-in "<project folder>"
craft-anything-cli rebuild - "Add a contact form" --project-folder "<your folder>" --existing edit

# a Motion Atlas entry: rebuild the feel of a site, clean room
craft-anything-cli rebuild https://reference-site.com \
  "Recreate the scroll animation and layout rhythm with my own copy, fonts and images. No logos, no text from the site." \
  --clean-room --rounds 3

# a Roadster City-style game from published specs only, no target
craft-anything-cli rebuild - \
  "A browser driving game: 0-100 km/h in [spec] s, top speed [spec], open city map, original car model" --rounds 2

# refine what it built
craft-anything-cli rebuild https://reference-site.com "Match the hero easing on mobile width" \
  --continue-in "~/Documents/Craft Anything/<project>"

Craft Anything: 298 tools, by toolset
The engine ships 298 tools in 17 toolsets (the README rounds it to 320 with the AI and setup layers). craft-anything-cli commands lists them all. craft-anything-cli mcp serves them to any MCP client, including a normal Claude Code session.
The ones worth naming in a prompt: 
python
core_target_triage (what is this?), core_feature_find,
web_site_capture, web_walkthrough_record, web_pixels_compare, 
js_app_map, js_electron_walkthrough_record, android_package_show, 
native_function_pseudocode, app_ledger_build and 
app_rebuild_claim_check, which checks every claim your rebuild makes 
against the evidence.

Craft Anything from inside Claude Code:
python
claude mcp add craft-anything -- craft-anything-cli mcp
claude mcp list
python
Use the craft-anything tools. Clean room only: do not read page source, scripts or files.
Target: [https://reference-site.com].

1. Triage the target and open it.
2. Capture the site and record a walkthrough of [the hero → pricing → footer].
3. Capture the page states at three widths: 390, 834, 1440.
4. Write a brief: layout grid, type scale, colour roles, every animation with duration and easing.
5. Build our version in ./app with our own copy and images.
6. Compare pixels against the capture at all three widths. Fix the biggest differences. Repeat twice.
7. Run the rebuild claim check and save the report.
Ask me in the inbox before installing any npm or cargo package.

Using both: map with REA, build with Craft Anything
They overlap, but they're strongest at different ends. REA's evidence and unknowns make the best MAP.md. Craft Anything's study, build and check loop makes the best first version. 
This is the order I'd run for a Cleanly-type desktop app.
python
Target: [APP], which I'm licensed to inspect. Goal: our own version, published as open source.

PHASE 1 · REA (understand)
- Inspect the artifact, analyse it, trace the [3] core features.
- Write research/MAP.md. Every line cites an evidence_id.
- Record an unknown for every gap. Resolve what you can. The rest becomes "design our own".
- Export the evidence bundle to research/evidence.

PHASE 2 · Craft Anything (build)
- Run: craft-anything-cli rebuild - "[one-sentence product], spec in research/MAP.md" --clean-room --rounds 3
- The build only reads MAP.md and my screenshots. It never reads the target's code.

PHASE 3 · Check
- Read checks/ and inbox/. Fix every failing check. Answer what you can, ask me the rest.
- Run python tools/nocopy.py against the target's strings. Zero hits or we don't ship.

Report: features matched, features designed our own, open questions.
# Awesome AI Reverse Engineering


Open-source **AI reverse engineering tools** for Claude Code, Codex and other agents: Ghidra MCP and IDA Pro MCP servers, jadx and Frida for mobile apps, reverse engineering skills, REA, and programs rebuilt with it. 117 repos, each one read and security-graded by [Agent Skills Hub (agentskillshub.top)](https://agentskillshub.top).

Live page with filters: **[https://agentskillshub.top/best/ai-reverse-engineering/](https://agentskillshub.top/best/ai-reverse-engineering/)** · refreshed every 8 hours

## What these tools look like

<table>
<tr>
<td align="center" valign="top" width="33%"><b>🔬 Disassembler & decompiler MCP</b><br><sub>74 repos</sub><br><br><sub>Servers and plugins that let an agent drive Ghidra, IDA Pro, Binary Ninja, radare2 or x64dbg.</sub><br><a href="#type-mcp"><b>View the list →</b></a></td>
<td align="center" valign="top" width="33%"><b>📱 Mobile app reversing</b><br><sub>17 repos</sub><br><br><sub>jadx, apktool and Frida connected to an agent, for Android, iOS and HarmonyOS apps.</sub><br><a href="#type-mobile"><b>View the list →</b></a></td>
<td align="center" valign="top" width="33%"><b>🌐 Web, JS & protocol reversing</b><br><sub>4 repos</sub><br><br><sub>Obfuscated JavaScript, request signing and traffic analysis.</sub><br><a href="#type-web"><b>View the list →</b></a></td>
</tr>
<tr>
<td align="center" valign="top" width="33%"><b>🧩 Reverse engineering skills</b><br><sub>18 repos</sub><br><br><sub>Skills and workflows that teach an agent how to reverse engineer.</sub><br><a href="#type-skill"><b>View the list →</b></a></td>
<td align="center" valign="top" width="33%"><b>🕹 Reverse-engineered with AI</b><br><sub>4 repos</sub><br><br><sub>Programs rebuilt or analysed with REA; the README of each says so.</sub><br><a href="#type-case"><b>View the list →</b></a></td>
</tr>
</table>

## Contents

- [🔬 Disassembler & decompiler MCP](#type-mcp) (74)
- [📱 Mobile app reversing](#type-mobile) (17)
- [🌐 Web, JS & protocol reversing](#type-web) (4)
- [🧩 Reverse engineering skills](#type-skill) (18)
- [🕹 Reverse-engineered with AI](#type-case) (4)

## How a repo gets on the list

1. Reverse engineering with an AI agent is its main purpose. A general security scanner, a list of links, a copy of another repository, or a tool sold on game cheating or cracking does not count.
2. It is software someone can install or run, not a list of links or a placeholder.
3. It has a README. Without one it cannot be graded.
4. At 50 stars or more it is listed on topic alone. Under 50 it must also clear a README quality bar (shows it working, one-command start, a concrete outcome, complete docs), and have 5 stars.

The questions are answered by a decision model reading each README, not by hand. A repo near a cut-off can land on either side; open an issue if one is misfiled.

<a id="type-mcp"></a>
## 🔬 Disassembler & decompiler MCP

[Open this type on the live page, sorted by stars →](https://agentskillshub.top/best/ai-reverse-engineering/#type-mcp)

| Repo | Stars | What it does | Security |
|---|---:|---|---|
| [morluto/rea](https://github.com/morluto/rea) | 433.6k | Reverse engineer anything with agents, from app behavior down to native binaries. | [SAFE](https://agentskillshub.top/skill/morluto/rea/) |
| [mrexodia/ida-pro-mcp](https://github.com/mrexodia/ida-pro-mcp) | 13.4k | AI-powered reverse engineering assistant that bridges IDA Pro with language models through MCP. | [SAFE](https://agentskillshub.top/skill/mrexodia/ida-pro-mcp/) |
| [LaurieWired/GhidraMCP](https://github.com/LaurieWired/GhidraMCP) | 11.8k | MCP Server for Ghidra | [SAFE](https://agentskillshub.top/skill/LaurieWired/GhidraMCP/) |
| [bethington/ghidra-mcp](https://github.com/bethington/ghidra-mcp) | 6.1k | Ghidra MCP Server — 200+ MCP tools for AI-powered reverse engineering. GUI plugin + headless server, lazy tool loading, convention enforcement, batch… | [SAFE](https://agentskillshub.top/skill/bethington/ghidra-mcp/) |
| [duty1g/x64dbg-mcp-server](https://github.com/duty1g/x64dbg-mcp-server) | 2.8k | x64dbg-MCP Server is a native MCP (Model Context Protocol) plugin for x64dbg that exposes the debugger's full functionality over HTTP. Connect any MC… | [SAFE](https://agentskillshub.top/skill/duty1g/x64dbg-mcp-server/) |
| [P4nda0s/IDA-NO-MCP](https://github.com/P4nda0s/IDA-NO-MCP) | 2.1k | Say goodbye to the complex, verbose, and laggy interaction mode of IDA Pro MCP | [SAFE](https://agentskillshub.top/skill/P4nda0s/IDA-NO-MCP/) |
| [angusdevgo/Seep-Reverse-Lab](https://github.com/angusdevgo/Seep-Reverse-Lab) | 2.1k | Agent-Native multi-platform reverse engineering and CWE-602 client-side authorization audit workbench. | [SAFE](https://agentskillshub.top/skill/angusdevgo/Seep-Reverse-Lab/) |
| [HexRaysSA/ida-mcp](https://github.com/HexRaysSA/ida-mcp) | 1.5k | Official Hex-Rays IDA MCP Server. | [SAFE](https://agentskillshub.top/skill/HexRaysSA/ida-mcp/) |
| [LING71671/open-reverselab](https://github.com/LING71671/open-reverselab) | 1.3k | Open-source AI reverse-engineering agent platform and MCP server for Ghidra, Frida, x64dbg and Rizin — automated PE/APK/binary analysis, CTF and malw… | [SAFE](https://agentskillshub.top/skill/LING71671/open-reverselab/) |
| [mrphrazer/reverser_ai](https://github.com/mrphrazer/reverser_ai) | 1.2k | Provides automated reverse engineering assistance through the use of local large language models (LLMs) on consumer hardware. | [SAFE](https://agentskillshub.top/skill/mrphrazer/reverser_ai/) |
| [cyberkaida/reverse-engineering-assistant](https://github.com/cyberkaida/reverse-engineering-assistant) | 943 | MCP server for reverse engineering tasks in Ghidra 👩‍💻 | [SAFE](https://agentskillshub.top/skill/cyberkaida/reverse-engineering-assistant/) |
| [symgraph/IDAssist](https://github.com/symgraph/IDAssist) | 905 | AI-Powered Reverse Engineering Plugin for IDA Pro | [SAFE](https://agentskillshub.top/skill/symgraph/IDAssist/) |
| [blacktop/ida-mcp-rs](https://github.com/blacktop/ida-mcp-rs) | 898 | Headless IDA Pro MCP Server | [SAFE](https://agentskillshub.top/skill/blacktop/ida-mcp-rs/) |
| [weirdmachine64/GhidraGPT](https://github.com/weirdmachine64/GhidraGPT) | 839 | Integrate LLM models directly into Ghidra for AI-enhanced reverse engineering. | [SAFE](https://agentskillshub.top/skill/weirdmachine64/GhidraGPT/) |
| [symgraph/GhidrAssistMCP](https://github.com/symgraph/GhidrAssistMCP) | 807 | An native MCP server extension for Ghidra | [SAFE](https://agentskillshub.top/skill/symgraph/GhidrAssistMCP/) |
| [AgentSmithers/x64DbgMCPServer](https://github.com/AgentSmithers/x64DbgMCPServer) | 746 | x64DbgMCPServer made from c# with Claude, Windsurf and Cursor support | [SAFE](https://agentskillshub.top/skill/AgentSmithers/x64DbgMCPServer/) |
| [buzzer-re/Rikugan](https://github.com/buzzer-re/Rikugan) | 706 | A reverse-engineering agent for IDA Pro and Binary Ninja | [SAFE](https://agentskillshub.top/skill/buzzer-re/Rikugan/) |
| [Wasdubya/x64dbgMCP](https://github.com/Wasdubya/x64dbgMCP) | 610 | Model Context Protocol for x64dbg & x32dbg | [SAFE](https://agentskillshub.top/skill/Wasdubya/x64dbgMCP/) |
| [SetsunaYukiOvO/x64dbg-mcp](https://github.com/SetsunaYukiOvO/x64dbg-mcp) | 553 | MCP server plugin for x64dbg debugger - enables AI agents and external tools to control debugging via JSON-RPC 2.0 over HTTP/SSE | [SAFE](https://agentskillshub.top/skill/SetsunaYukiOvO/x64dbg-mcp/) |
| [MxIris-Reverse-Engineering/ida-mcp-server](https://github.com/MxIris-Reverse-Engineering/ida-mcp-server) | 549 | A Model Context Protocol server for IDA | [SAFE](https://agentskillshub.top/skill/MxIris-Reverse-Engineering/ida-mcp-server/) |
| [MeroZemory/ida-multi-mcp](https://github.com/MeroZemory/ida-multi-mcp) | 469 | Multi-instance IDA Pro MCP server — analyze multiple binaries simultaneously through a single MCP endpoint. | [SAFE](https://agentskillshub.top/skill/MeroZemory/ida-multi-mcp/) |
| [llnl/OGhidra](https://github.com/llnl/OGhidra) | 465 | OGhidra bridges Large Language Models (LLMs) via Ollama with the Ghidra reverse engineering platform, enabling AI-driven binary analysis through natu… | [SAFE](https://agentskillshub.top/skill/llnl/OGhidra/) |
| [clearbluejar/pyghidra-mcp](https://github.com/clearbluejar/pyghidra-mcp) | 460 | Python Command-Line Ghidra MCP | [SAFE](https://agentskillshub.top/skill/clearbluejar/pyghidra-mcp/) |
| [fosdickio/binary_ninja_mcp](https://github.com/fosdickio/binary_ninja_mcp) | 455 | A Binary Ninja plugin containing an MCP server that enables seamless integration with your favorite LLM/MCP client. | [SAFE](https://agentskillshub.top/skill/fosdickio/binary_ninja_mcp/) |
| [cellebrite-labs/ghidra-rpc](https://github.com/cellebrite-labs/ghidra-rpc) | 395 | A Ghidra agentic reverse engineering skill. | [SAFE](https://agentskillshub.top/skill/cellebrite-labs/ghidra-rpc/) |
| [radareorg/radare2-mcp](https://github.com/radareorg/radare2-mcp) | 352 | MCP stdio server for radare2 | [SAFE](https://agentskillshub.top/skill/radareorg/radare2-mcp/) |
| [mrphrazer/agentic-malware-analysis](https://github.com/mrphrazer/agentic-malware-analysis) | 330 | Agentic malware analysis environment with MCP-connected disassemblers, RE tooling, and structured workflows for Claude Code and Codex CLI. | [SAFE](https://agentskillshub.top/skill/mrphrazer/agentic-malware-analysis/) |
| [Recurse-Labs/recurse](https://github.com/Recurse-Labs/recurse) | 297 | AI Native IDE for reverse engineering | [SAFE](https://agentskillshub.top/skill/Recurse-Labs/recurse/) |
| [namename333/idapromcp_333](https://github.com/namename333/idapromcp_333) | 287 | Fork of mrexodia/ida-pro-mcp with lighter features: lower memory use and token cost on large reverse-engineering projects. | [SAFE](https://agentskillshub.top/skill/namename333/idapromcp_333/) |
| [saileaxh/iida-mcp](https://github.com/saileaxh/iida-mcp) | 282 | Faster, with excellent architecture, stronger performance, and kernel access support — an ida-mcp tool | [SAFE](https://agentskillshub.top/skill/saileaxh/iida-mcp/) |
| [akiselev/ghidra-cli](https://github.com/akiselev/ghidra-cli) | 266 | Automate Ghidra reverse engineering from the command line — headless analysis, decompilation, and structured JSON output for AI agents like Claude Co… | [SAFE](https://agentskillshub.top/skill/akiselev/ghidra-cli/) |
| [mrphrazer/binary-ninja-headless-mcp](https://github.com/mrphrazer/binary-ninja-headless-mcp) | 263 | Headless Binary Ninja MCP server — giving AI agents deep reverse-engineering capabilities via 180 tools. | [SAFE](https://agentskillshub.top/skill/mrphrazer/binary-ninja-headless-mcp/) |
| [JameZUK/Arkana](https://github.com/JameZUK/Arkana) | 257 | Arkana - Your entire malware analysis lab, behind one AI prompt. 250+ MCP tools for binary analysis with Claude Code or other MCP | [SAFE](https://agentskillshub.top/skill/JameZUK/Arkana/) |
| [Captain-AI-Hub/IDA-MCP](https://github.com/Captain-AI-Hub/IDA-MCP) | 253 | IDA MCP | [SAFE](https://agentskillshub.top/skill/Captain-AI-Hub/IDA-MCP/) |
| [index-login/MobileRE-Skill](https://github.com/index-login/MobileRE-Skill) | 241 | AI-agent-driven mobile reverse-engineering skill set: Frida hooks, one-click unpacking, anti-detection bypass, in-memory DEX dump, Ghidra MCP symbol/structure recovery. | [SAFE](https://agentskillshub.top/skill/index-login/MobileRE-Skill/) |
| [OwenPawl/cerberus-re-skill](https://github.com/OwenPawl/cerberus-re-skill) | 221 | cerberus-re is a local Apple-focused reverse-engineering workbench for building a repeatable three-headed static/dynamic/instrumentation loop around… | [SAFE](https://agentskillshub.top/skill/OwenPawl/cerberus-re-skill/) |
| [banteg/bn](https://github.com/banteg/bn) | 220 | binary ninja cli for coding agents | [SAFE](https://agentskillshub.top/skill/banteg/bn/) |
| [bilieebiliee1-design/SOMCP](https://github.com/bilieebiliee1-design/SOMCP) | 218 | Local SO reverse-engineering MCP server running on an Android phone. Exposes MCP tools over Streamable HTTP so clients can perform ELF structural analysis, Rizin disassembly/analysis, LIEF ELF repair/rewrite, patch sessions, build export and Cloudflare Tunnel on the device. | [SAFE](https://agentskillshub.top/skill/bilieebiliee1-design/SOMCP/) |
| [sjkim1127/Reversecore_MCP](https://github.com/sjkim1127/Reversecore_MCP) | 217 | A security-first MCP server that empowers AI agents to perform automated reverse engineering, malware analysis, forensics, vulnerability research, an… | [SAFE](https://agentskillshub.top/skill/sjkim1127/Reversecore_MCP/) |
| [biniamf/ai-reverse-engineering](https://github.com/biniamf/ai-reverse-engineering) | 213 | AI-Assisted Reverse Engineering with Ghidra | [SAFE](https://agentskillshub.top/skill/biniamf/ai-reverse-engineering/) |
| [dariushoule/x64dbg-skills](https://github.com/dariushoule/x64dbg-skills) | 210 | Claude Code plugin providing skills for x64dbg debugger automation | [SAFE](https://agentskillshub.top/skill/dariushoule/x64dbg-skills/) |
| [mrphrazer/ghidra-headless-mcp](https://github.com/mrphrazer/ghidra-headless-mcp) | 196 | Headless Ghidra MCP server — giving AI agents deep reverse-engineering capabilities. | [SAFE](https://agentskillshub.top/skill/mrphrazer/ghidra-headless-mcp/) |
| [taida957789/ida-mcp-server-plugin](https://github.com/taida957789/ida-mcp-server-plugin) | 191 | IDA Pro Plugin for serving MCP SSE server for cursor / claude | [SAFE](https://agentskillshub.top/skill/taida957789/ida-mcp-server-plugin/) |
| [jtsylve/re-mcp](https://github.com/jtsylve/re-mcp) | 178 | A headless MCP server for IDA Pro and Ghidra | [SAFE](https://agentskillshub.top/skill/jtsylve/re-mcp/) |
| [Fausto-404/ai-mobile-reverse-skills](https://github.com/Fausto-404/ai-mobile-reverse-skills) | 177 | Six-phase controller skill for mobile security analysis: orchestrates APK static recon, traffic/code alignment, deep SO/JNI analysis, crypto and vulnerability analysis, validation design and report delivery. Supports JADX MCP, Burp/Yakit MCP and IDA/Ghidra MCP. | [SAFE](https://agentskillshub.top/skill/Fausto-404/ai-mobile-reverse-skills/) |
| [axelmierczuk/tenrec](https://github.com/axelmierczuk/tenrec) | 176 | A headless, extendable, multi-session, IDA Pro MCP framework. | [SAFE](https://agentskillshub.top/skill/axelmierczuk/tenrec/) |
| [Claude-Reverser/IDA-instances-MCP](https://github.com/Claude-Reverser/IDA-instances-MCP) | 172 | Custom build of ida-pro-mcp - stability-hardened MCP server for hosting headless IDA Pro instances | [SAFE](https://agentskillshub.top/skill/Claude-Reverser/IDA-instances-MCP/) |
| [13bm/GhidraMCP](https://github.com/13bm/GhidraMCP) | 150 | Active Socket based MCP Server for Ghidra | [SAFE](https://agentskillshub.top/skill/13bm/GhidraMCP/) |
| [philsajdak/decyx](https://github.com/philsajdak/decyx) | 140 | Decyx: AI-powered Ghidra extension for enhanced reverse engineering and binary analysis. | [SAFE](https://agentskillshub.top/skill/philsajdak/decyx/) |
| [bromoket/x64dbg_mcp](https://github.com/bromoket/x64dbg_mcp) | 138 | Drive x64dbg with your AI. MCP server: 23 mega-tools / 153 endpoints for breakpoints, memory, disasm, tracing, anti-debug & PE dumping. Claude/Cursor… | [SAFE](https://agentskillshub.top/skill/bromoket/x64dbg_mcp/) |
| [TsingShui/ida-agent-bridge](https://github.com/TsingShui/ida-agent-bridge) | 109 | A CLI-first, headless, AI-native IDA Pro bridge built on Unix philosophy. | [SAFE](https://agentskillshub.top/skill/TsingShui/ida-agent-bridge/) |
| [WPeace-HcH/WPeGPT-Analyzer](https://github.com/WPeace-HcH/WPeGPT-Analyzer) | 109 | Portable reverse-engineering SKILL driving the IDA + WPeGPT plugin through three automated analysis modes for PE/ELF (light/full/vulnerability) and producing an analysis report. Loadable by any AI agent that supports the SKILL mechanism. | [SAFE](https://agentskillshub.top/skill/WPeace-HcH/WPeGPT-Analyzer/) |
| [fdrechsler/mcp-server-idapro](https://github.com/fdrechsler/mcp-server-idapro) | 103 | A Model Context Protocol (MCP) server that enables AI assistants to interact with IDA Pro for reverse engineering and binary analysis tasks. | [SAFE](https://agentskillshub.top/skill/fdrechsler/mcp-server-idapro/) |
| [themixednuts/GhidraMCP](https://github.com/themixednuts/GhidraMCP) | 93 |  | [SAFE](https://agentskillshub.top/skill/themixednuts/GhidraMCP/) |
| [sgInnora/sentinel-reverse](https://github.com/sgInnora/sentinel-reverse) | 85 | AI-Powered Autonomous Binary Reverse Engineering CLI — the native reverse engine from Innora-Sentinel. Local LLM inference (MLX), MPS GPU acceleratio… | [SAFE](https://agentskillshub.top/skill/sgInnora/sentinel-reverse/) |
| [president-xd/revula](https://github.com/president-xd/revula) | 84 | A fully functional and production-grade reverse engineering MCP Server | [SAFE](https://agentskillshub.top/skill/president-xd/revula/) |
| [r0ysue/r0idamcp](https://github.com/r0ysue/r0idamcp) | 82 | r0idamcp is a SSE protocal MCP server IDA pro plugin designed for automatic reverse engineering with LLM assistant | [SAFE](https://agentskillshub.top/skill/r0ysue/r0idamcp/) |
| [icloudza/algokiller-plugin](https://github.com/icloudza/algokiller-plugin) | 80 | ARM64 trace evidence analysis & cipher algorithm recovery — Claude Desktop plugin with skills + local MCP server driving the native ak_search engine… | [SAFE](https://agentskillshub.top/skill/icloudza/algokiller-plugin/) |
| [elliottophellia/Ryuumonbuchi](https://github.com/elliottophellia/Ryuumonbuchi) | 79 | Maybe the headless Ghidra MCP you are looking for. | [SAFE](https://agentskillshub.top/skill/elliottophellia/Ryuumonbuchi/) |
| [CSIT-SG/AETHER](https://github.com/CSIT-SG/AETHER) | 76 | An AI-powered reverse-engineering copilot for assisting tedious malware analysis in IDA Pro. | [SAFE](https://agentskillshub.top/skill/CSIT-SG/AETHER/) |
| [HLND2T/CS2_VibeSignatures](https://github.com/HLND2T/CS2_VibeSignatures) | 67 | Generate CS2 signatures via Agent SKILLS with ida-pro-mcp | [SAFE](https://agentskillshub.top/skill/HLND2T/CS2_VibeSignatures/) |
| [Invoke-RE/binja-lattice-mcp](https://github.com/Invoke-RE/binja-lattice-mcp) | 67 | Plugin interface for remote communications with Binary Ninja database and MCP server for interfacing with LLMs. | [SAFE](https://agentskillshub.top/skill/Invoke-RE/binja-lattice-mcp/) |
| [pandaadir05/re-architect](https://github.com/pandaadir05/re-architect) | 66 | Advanced reverse engineering platform combining traditional static analysis with AI-powered insights. Supports multiple decompilers (Ghidra, IDA Pro,… | [SAFE](https://agentskillshub.top/skill/pandaadir05/re-architect/) |
| [PhoenixHairpin/mcp-termux](https://github.com/PhoenixHairpin/mcp-termux) | 63 | MCP RE v7.0 - all-in-one Android reverse-engineering MCP server | 73 tools | stackplz eBPF + paradise memory + radare2 static analysis | ARM64 root. | [SAFE](https://agentskillshub.top/skill/PhoenixHairpin/mcp-termux/) |
| [dariushoule/x64dbg-rippy](https://github.com/dariushoule/x64dbg-rippy) | 62 | AI reverse engineering assistant for x64dbg. Embeds a chat panel directly in the debugger with tool-use capabilities. | [SAFE](https://agentskillshub.top/skill/dariushoule/x64dbg-rippy/) |
| [trailofbits/idac](https://github.com/trailofbits/idac) | 60 | idac - IDA Pro command line tool for agents and humans | [SAFE](https://agentskillshub.top/skill/trailofbits/idac/) |
| [SuZiXunYue/ida-script-mcp](https://github.com/SuZiXunYue/ida-script-mcp) | 55 |  | [SAFE](https://agentskillshub.top/skill/SuZiXunYue/ida-script-mcp/) |
| [xxipv6/IDA-PRO-MCP-multiple](https://github.com/xxipv6/IDA-PRO-MCP-multiple) | 53 | Supports IDA headless multi-file analysis. | [CAUTION](https://agentskillshub.top/skill/xxipv6/IDA-PRO-MCP-multiple/) |
| [MCPPhalanx/binaryninja-mcp](https://github.com/MCPPhalanx/binaryninja-mcp) | 52 | Another™ MCP Server for Binary Ninja with superpower 🥵 | [SAFE](https://agentskillshub.top/skill/MCPPhalanx/binaryninja-mcp/) |
| [symgraph/BinAssistMCP](https://github.com/symgraph/BinAssistMCP) | 50 | Binary Ninja plugin to provide MCP functionality. | [SAFE](https://agentskillshub.top/skill/symgraph/BinAssistMCP/) |
| [symgraph/IDAssistMCP](https://github.com/symgraph/IDAssistMCP) | 50 | Standalone MCP server plugin for IDA Pro. | [SAFE](https://agentskillshub.top/skill/symgraph/IDAssistMCP/) |
| [cycloarcane/ghidra-mcp-setup](https://github.com/cycloarcane/ghidra-mcp-setup) | 6 | Turnkey installer + tutorial for hooking Ghidra to Claude, gemini-cli, or Ollama via the Model Context Protocol. | [CAUTION](https://agentskillshub.top/skill/cycloarcane/ghidra-mcp-setup/) |
| [fantay0312/ida-pro-mcp-plus](https://github.com/fantay0312/ida-pro-mcp-plus) | 6 | Enhanced IDA Pro MCP Server - multi-instance broker + bulk export for AI analysis | [SAFE](https://agentskillshub.top/skill/fantay0312/ida-pro-mcp-plus/) |
| [zboralski/ida-headless-mcp](https://github.com/zboralski/ida-headless-mcp) | 6 | Headless IDA Pro binary analysis via Model Context Protocol | [SAFE](https://agentskillshub.top/skill/zboralski/ida-headless-mcp/) |

<a id="type-mobile"></a>
## 📱 Mobile app reversing

[Open this type on the live page, sorted by stars →](https://agentskillshub.top/best/ai-reverse-engineering/#type-mobile)

| Repo | Stars | What it does | Security |
|---|---:|---|---|
| [zinja-coder/jadx-ai-mcp](https://github.com/zinja-coder/jadx-ai-mcp) | 3.0k | Plugin for JADX to integrate MCP server | [SAFE](https://agentskillshub.top/skill/zinja-coder/jadx-ai-mcp/) |
| [lkimuk/ReArk](https://github.com/lkimuk/ReArk) | 932 | An intelligent reverse engineering and AI-assisted analysis tool for HarmonyOS NEXT (HAP/APP/ABC), Android (APK/AAB), iOS (IPA), and native PE/ELF/Ma… | [SAFE](https://agentskillshub.top/skill/lkimuk/ReArk/) |
| [zinja-coder/jadx-mcp-server](https://github.com/zinja-coder/jadx-mcp-server) | 834 | MCP server for JADX-AI Plugin | [SAFE](https://agentskillshub.top/skill/zinja-coder/jadx-mcp-server/) |
| [zinja-coder/apktool-mcp-server](https://github.com/zinja-coder/apktool-mcp-server) | 707 | A MCP Server for APK Tool (Part of Android Reverse Engineering MCP Suites) | [SAFE](https://agentskillshub.top/skill/zinja-coder/apktool-mcp-server/) |
| [dnakov/frida-mcp](https://github.com/dnakov/frida-mcp) | 464 | MCP stdio server for frida | [SAFE](https://agentskillshub.top/skill/dnakov/frida-mcp/) |
| [flankerhqd/jebmcp](https://github.com/flankerhqd/jebmcp) | 262 |  | [SAFE](https://agentskillshub.top/skill/flankerhqd/jebmcp/) |
| [kggzs/ApkMCP-Auto](https://github.com/kggzs/ApkMCP-Auto) | 233 | Android reverse-engineering tool collection that connects AI assistants (such as Claude) to professional Android decompilers through MCP (Model Context Protocol) for intelligent APK analysis and modification. | [SAFE](https://agentskillshub.top/skill/kggzs/ApkMCP-Auto/) |
| [ZSA233/frida-analykit](https://github.com/ZSA233/frida-analykit) | 156 | Frida toolkit focused on Android reverse engineering: manages Frida environment versions and wraps common low-level agent helpers; supports MCP. Currently developed and maintained mainly by AI. | [SAFE](https://agentskillshub.top/skill/ZSA233/frida-analykit/) |
| [1013503897/jadx-headless-mcp](https://github.com/1013503897/jadx-headless-mcp) | 155 | Headless MCP server for Android APK static analysis, built directly on jadx-core. No JADX GUI required. | [SAFE](https://agentskillshub.top/skill/1013503897/jadx-headless-mcp/) |
| [FuzzySecurity/kahlo-mcp](https://github.com/FuzzySecurity/kahlo-mcp) | 139 | A Frida MCP server to enable autonomous AI assistance for Android instrumentation | [SAFE](https://agentskillshub.top/skill/FuzzySecurity/kahlo-mcp/) |
| [asLody/dexdec](https://github.com/asLody/dexdec) | 126 | Fast, accurate Android decompilation for humans and AI agents. | [SAFE](https://agentskillshub.top/skill/asLody/dexdec/) |
| [zhizhuodemao/frida-mcp](https://github.com/zhizhuodemao/frida-mcp) | 123 | An MCP tool for Frida dynamic debugging with custom Frida path and name/port, and automatic Frida management. | [SAFE](https://agentskillshub.top/skill/zhizhuodemao/frida-mcp/) |
| [mobilehackinglab/jadx-mcp-plugin](https://github.com/mobilehackinglab/jadx-mcp-plugin) | 105 |  | [SAFE](https://agentskillshub.top/skill/mobilehackinglab/jadx-mcp-plugin/) |
| [TheQmaks/areclaw](https://github.com/TheQmaks/areclaw) | 73 | Android Reverse Engineering Command-Line Automation Workspace. AI-driven security analysis with Claude Code. | [SAFE](https://agentskillshub.top/skill/TheQmaks/areclaw/) |
| [samanL33T/jadx-xvision-plugin](https://github.com/samanL33T/jadx-xvision-plugin) | 72 | xVision is a plugin for the JadX decompiler that aims to integrate with Large Language Models (LLMs) to provide code analysis directly in the JAdX. | [SAFE](https://agentskillshub.top/skill/samanL33T/jadx-xvision-plugin/) |
| [s4dp4nd4/frida-c2-mcp](https://github.com/s4dp4nd4/frida-c2-mcp) | 70 | Agentic C2-style MCP server for Frida instrumentation on rooted Android and jailbroken iOS. | [SAFE](https://agentskillshub.top/skill/s4dp4nd4/frida-c2-mcp/) |
| [crissyfield/super-trouper](https://github.com/crissyfield/super-trouper) | 62 | MCP server for Frida. | [SAFE](https://agentskillshub.top/skill/crissyfield/super-trouper/) |

<a id="type-web"></a>

---

> Continues in [`PLAYBOOK_REA_PART2.md`](PLAYBOOK_REA_PART2.md).
