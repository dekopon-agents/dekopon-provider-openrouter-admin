# dekopon-provider-openrouter-admin

A plugin that lets a [Dekopon](https://github.com/dekopon-agents/dekopon) agent read and manage an [OpenRouter](https://openrouter.ai) account: keys and their limits, credits, usage, models, guardrails, members, workspaces and the rest of its API. The broker adds the key to each request, so the plugin never holds one, and a policy decides which operations an agent may use.

Not built yet. This is the scaffold: the component builds, loads and says that it can't call OpenRouter.

## Local validation

With [provider-workflows](https://github.com/dekopon-agents/provider-workflows) checked out alongside this repository:

```sh
../provider-workflows/build.sh
DEKOPON_PROVIDER_COMPONENT="$PWD/openrouter-admin-provider.wasm" cargo test --locked
```

Licensed under Apache-2.0 or MIT, at your option.
