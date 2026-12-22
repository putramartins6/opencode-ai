<h1 align="center">Opencode AI - Terminal AI Coding Agent for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-ff8c00?style=flat" alt="Release 2026"></p>

<p align="center"><i>Opencode AI - terminal coding agent, multi-model routing, repo-aware edits, task automation</i></p>

<p align="center"><img src="./assets/cover.png" alt="Opencode AI on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">🖱️ Download for Windows 10/11</h2>

<p align="center">
  <a href="https://putramartins6.github.io/opencode-ai/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## The user
​
A DevOps engineer running a small platform team has used Opencode AI daily for about a year. Most of the work is CI pipeline glue, PowerShell and Python scripts, and the occasional Go service that holds the deploy tooling together.

## Opening question

> Q: What does a normal day with Opencode AI actually look like?

Most mornings start with the agent already open in a terminal tab. The engineer points it at the platform repo and asks for a read of whatever broke overnight in CI. Prefixed calls like `oc "why is the Windows build job red"` pull in the relevant workflow files, and the fix proposal shows up as a diff before anything touches disk.

## On the workflow

> Q: How do you kick off work on a new project or repo?

First step is always a repo index. Running `oc index` once on a fresh clone gives the agent context on file layout and build scripts. Then a first prompt like "summarize the deploy path from commit to production" is a quick sanity check on whether the context landed where it should.

> Q: What happens in the middle of a long working session?

The middle is where multi-model routing earns its keep. Quick lint-style questions go to the cheap local model, and the harder refactor requests get the stronger one. The engineer usually keeps two terminals open, one for the agent and one for test runs, so the diff can be re-checked while it is still in review.

> Q: How do you wrap up and deliver changes?

Sessions end with `oc diff --staged` to read the agent's full output before committing. The engineer then asks the agent to draft a commit message from the diff and pastes it after trimming. Handoff to CI is unchanged: push, watch the pipeline, and the agent's notes go into the PR description.
​
## Hot takes

| Topic | Hot take |
|---|---|
| Auto approval | best kept off by default |
| Model routing | worth learning early |
| Context size | bigger is not better |
| Prompt history | overrated in daily use |
| Config files | check them into the repo |


## Closing question

> Q: What would you tell someone starting with Opencode AI today?

Turn on per-command approval from day one. It is slower for the first week and then it is just the normal rhythm. The engineer also suggests keeping the routing config in the repo, so a bad default does not silently follow you across branches.

## Notes

Opencode AI is a product of its respective vendor. Windows is a trademark of Microsoft Corporation. Feature names and behaviors described here reflect the engineer's own use and may differ across releases.

<!-- m:e8c3410353 -->

