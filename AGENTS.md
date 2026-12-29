# Guidance for coding agents

This repository builds one Wasm component that lets a Dekopon agent read and manage an OpenRouter account. Core's [boundaries](https://github.com/dekopon-agents/dekopon/blob/main/AGENTS.md#boundaries-that-must-survive), [Rust guidelines](https://github.com/dekopon-agents/dekopon/blob/main/AGENTS.md#rust-guidelines) and [comments](https://github.com/dekopon-agents/dekopon/blob/main/AGENTS.md#comments) apply.

- The guest never holds a key. The broker adds it to the request after checking it.
- Every OpenRouter operation has its own action, so a policy can allow reads and refuse writes by name. An operation nobody has classified counts as a write.
- Tests use made-up accounts, names and answers, and never call OpenRouter.

The shared [provider-workflows](https://github.com/dekopon-agents/provider-workflows) job is `ci / validate`. Clone it as a sibling and run its `build.sh`. No `CHANGELOG.md` change in a feature pull request: the commit has one `Changelog:` trailer for each entry a user would notice. Pull requests never push to main.
