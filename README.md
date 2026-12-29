# dekopon-provider-openrouter-admin

A plugin that lets a [Dekopon](https://github.com/dekopon-agents/dekopon) agent read and manage an [OpenRouter](https://openrouter.ai) account: keys and their limits, credits, usage, models, guardrails, members, workspaces and the rest of its API. The broker adds the key to each request, so the plugin never holds one, and a policy decides which operations an agent may use.

Not built yet. This is the scaffold: the component builds, loads and says that it can't call OpenRouter.

## Updating the [operation table](api/ENDPOINTS.md)

Run `python3 -I api/check.py` to compare the table with OpenRouter, or pass a folder containing `openapi.json` and `llms-full.txt`. The same check runs weekly and on demand.

Add a row to `api/review.tsv` for each new operation. Unreviewed operations count as writes. Check the operator's settings for any changes to `hide`. Run the printed `api/operations.py` command, rerun the check and commit the reviewed inputs and both generated files.

For the 44 operations described only in the guides, the check can find new paths and methods but can't compare fields in prose or tables. Read the relevant pages whenever you change one and update `api/guides.json` by hand.

## Local validation

With [provider-workflows](https://github.com/dekopon-agents/provider-workflows) checked out alongside this repository:

```sh
../provider-workflows/build.sh
DEKOPON_PROVIDER_COMPONENT="$PWD/openrouter-admin-provider.wasm" cargo test --locked
```

Licensed under Apache-2.0 or MIT, at your option.
