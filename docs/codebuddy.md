# CodeBuddy CLI

Craft Anything can drive the installed CodeBuddy CLI for a deep build through the Agent Client
Protocol (ACP). The adapter exists because `--acp` is CodeBuddy's documented way to work from
another program, and that mode hands permission requests back to us.

## Setup

1. Install the CodeBuddy CLI so `codebuddy` is on `PATH` (or pick the program with **Choose...**).
2. Sign in. Either set `CODEBUDDY_API_KEY` in this computer's environment, or sign in with the CLI
   itself in a terminal. The China build also needs `CODEBUDDY_INTERNET_ENVIRONMENT=internal` for a
   key to authenticate; the overseas build leaves it unset, and the iOA build uses `ioa`. Craft
   Anything reads neither value and never sees the sign-in.
3. In Settings → AI, detect and add **CodeBuddy**, then choose it for **Build with this**. A chat
   and a question also work, running in plan mode with their writing and command tools denied
   outright.

The equivalent backend entry in `config.toml` is:

```toml
[[ai.backends]]
name = "CodeBuddy"
kind = "agent_cli"
model = "codebuddy"
enabled = true
```

`model` names the agent. ACP is on for this agent, on this computer. Do not set
`acp = false`: it is refused rather than starting a run with no approval channel. Extra `args` are
refused too: the documented command line is a single `--acp` flag, and an unknown flag could turn
off the CLI's own permission asks.

## What runs

A deep build starts:

```sh
codebuddy --acp --permission-mode default
```

A deep chat and a question use `--permission-mode plan` instead, with the writing and command
tools denied outright (`--disallowedTools Write Edit MultiEdit NotebookEdit Bash`, one argument per
tool). CodeBuddy's `plan` delegates to the pre-plan mode, so without the deny rules an `allow` rule
in your own settings could settle a write or a command. There is no subcommand, no trailing word,
and no model flag on the command line.

## On another computer

Not yet. Detect offers CodeBuddy on this computer only, and a backend with an `ssh_host` set is
refused with "CodeBuddy requires a local ACP connection". The reason is the check, not the session:
nothing can yet see what a build on a host wrote, so a working remote build would stop as unchanged
(the open roadmap line below).

## Model and thinking

Use the shared model picker (Settings → AI → **Change...**), or set `cli_model` on the same backend
entry. The list comes from the session's advertised models; the model itself is applied with
`session/set_config_option` (config `model`) before the session is ready, because `--acp` takes no
model flag. Thinking choices come from the session's `thought_level` options, and a level it does
not list is refused.

```toml
cli_model = "claude-sonnet-4"
cli_thinking = "high"
```

The session also advertised `thought_level`, `sandbox` and `multitask`. Thinking uses
`thought_level` (`minimal`, `low`, `medium`, `high`, `xhigh` and `max` on 2.191.1; 2.191.3 listed
`high` and `enabled`, and the non-effort `disabled` and `enabled` values are dropped), and the model
is sent first because changing it can reset the depth. Nothing here advertised a `context_window`,
so the context control stays off.

## Tools, MCP and Clean room

Builds attach Craft Anything's MCP server on `session/new` as a stdio server named
`craft-anything`, with no `"type"` field (only Grok Build requires one). CodeBuddy also keeps the
MCP servers from your own configuration.

A deep build runs with `--permission-mode default`. A tool call that none of CodeBuddy's own `allow`
rules resolves first comes to `session/request_permission`, and the approval policy decides that
call only: `permissions.allow` entries from your settings or the project, and reads inside trusted
directories, run without a request. A deep chat and a question run with `--permission-mode plan`
and their writing and command tools denied outright (`--disallowedTools`), because `plan` delegates
to the pre-plan mode and an `allow` rule could otherwise settle such a call before any baseline
applies. Clean room is refused before CodeBuddy starts: the adapter declares no file or terminal
capability, so the CLI reads files on its own in every mode, and `plan` does not stop a read.

This client answers a permission request with a one-time option, found by its `kind` rather than
the CLI's own id (`allow`): `allow_once` for a grant, so a grant never becomes `allow_always` (a
request that offers only an always-grant is cancelled), and `reject_once` for a refusal, whatever
order the options come in (an agent's persistent refusal is taken only when it offers no one-time
one).

CodeBuddy reaches every MCP tool through one wrapper, `DeferExecuteTool`, naming the real tool in
its input (`mcp__craft-anything__build_file_write`). The approval policy unwraps it and translates
a Craft tool to the action it is — `build_file_write` is judged as the `Write` of its path,
`build_command_run` as a shell command — so a write inside app/ goes ahead as the agent's own edit
would, and the tool enforces its containment and approval again when it runs. A Craft tool with no
action of its own keeps its name, and another server's tool keeps the wrapper: both stay asked
about.

## What was checked

Against CodeBuddy CLI 2.191.1 on macOS, signed in:

- `initialize` answered `protocolVersion: 1` and `loadSession: true`.
- `session/new` answered with five config options: `mode` (permission mode), `model`,
  `thought_level`, `sandbox` and `multitask`. The `model` and `thought_level` ids are the ones this
  adapter uses; `session/set_config_option` changed the model to a listed one and the depth to
  `high`, and both were echoed back.
- `--permission-mode plan` alone did not stop a write or command: with project `permissions.allow`
  entries for `Write` and `Bash`, both ran. Adding `--permission-mode plan --disallowedTools Write
  Edit MultiEdit NotebookEdit Bash` denied both tools (the agent made no tool call and wrote
  nothing). Passing the tools as one comma-joined argument denied nothing and let both run, which
  is why the adapter passes one argument per tool.
- `--permission-mode default` really asks: a `Bash` call produced `session/request_permission` with
  `allow_always`, `allow_once` (id `allow`) and `reject_once` (id `reject`); answering `allow_once`
  ran the command.
- Our MCP server was attached on the session and its tools appeared: with `--all-tools` the agent
  listed all of them, including `build_file_write`.

Against CodeBuddy CLI 2.191.3 in a Linux Docker container (`node:22-bookworm`, arm64), signed in
through a browser to the China site (`CODEBUDDY_INTERNET_ENVIRONMENT=internal`):

- `initialize` answered `protocolVersion: 1` and `loadSession: true`.
- `session/new` answered with five config options (`mode`, `model`, `thought_level`, `sandbox`,
  `multitask`); `model` listed 17 models and `thought_level` listed `high` and `enabled` (only
  `high` is an effort level this adapter keeps). `session/set_config_option` changed the model to
  a listed one and the depth to `high`, and both were echoed back.
- `--permission-mode default` produced `session/request_permission` for `Bash` with `allow_always`,
  `allow_once` (id `allow`) and `reject_once` (id `reject`); answering `allow_once` ran the command.
- With project `permissions.allow` rules for `Write` and `Bash` in `default` mode, a comma-joined
  `--disallowedTools` argument let both tools run, while `--disallowedTools Write Edit MultiEdit
  NotebookEdit Bash` (one argument per tool) denied both: the agent reported neither tool was
  available and wrote nothing. With `--permission-mode plan --disallowedTools Write Edit MultiEdit
  NotebookEdit Bash` and the same allow rules, it made no tool call and wrote nothing.
- A test MCP server attached on the session and its tools appeared, including `build_file_write`.

Against CodeBuddy CLI 2.191.3 on Windows (Scoop native build, signed in), over ACP:

- `initialize` answered `protocolVersion: 1` and `loadSession: true`.
- `session/new` answered with the same five config options; `model` listed 21 models and
  `thought_level` listed `high` and `enabled`. `session/set_config_option` changed the model and
  set the depth to `high`, and both were echoed back.
- `--permission-mode default` produced `session/request_permission` for `Bash` with `allow_always`,
  `allow_once` (id `allow`) and `reject_once` (id `reject`); answering `allow_once` ran the command.
- With project `permissions.allow` rules for `Write` and `Bash` in `default` mode, a comma-joined
  `--disallowedTools` argument let both tools run, while `--disallowedTools Write Edit MultiEdit
  NotebookEdit Bash` (one argument per tool) denied both: the agent reported `Bash` and `Write`
  unavailable and wrote nothing. With `--permission-mode plan --disallowedTools Write Edit
  MultiEdit NotebookEdit Bash` and the same allow rules, it made no tool call and wrote nothing.
- A test MCP server attached on the session and its tools appeared, including `build_file_write`.

On the Windows host, the SSH session could not traverse Scoop's `current` junction, so the checks
ran the versioned `codebuddy.exe` and pointed `CODEBUDDY_CODE_GIT_BASH_PATH` at the versioned
`git-with-openssh` `bash.exe` (the default pointed at `current` and CodeBuddy failed to start).

The 2.191.1 checks ran on macOS, and the 2.191.3 checks in a Linux container and on Windows. Craft
Anything's own detection and first turn on Windows are still open in the roadmap.

Unit tests cover the argument refusal, the access modes (including the outright denial of writes
and commands in the read-only ones), the session config queue, the model catalogue and its
fallback, the wrapper unwrapping and translation, and the grants table.
