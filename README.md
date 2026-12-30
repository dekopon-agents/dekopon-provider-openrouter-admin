# dekopon-provider-openrouter-admin

A [Dekopon](https://github.com/dekopon-agents/dekopon) agent can use `openrouter` to check credit, compare model prices, trace spending and manage an [OpenRouter](https://openrouter.ai) account. Each [operation](api/ENDPOINTS.md) has its own command and policy action. Start with `openrouter --help` or `openrouter keys list --help`.

## Try it offline

With [provider-workflows](https://github.com/dekopon-agents/provider-workflows) checked out alongside this repository, install the versions of Rust and wasm-tools specified by the toolchain and shared CI. With dependencies cached, run the following to build the component, print command help and exercise it against made-up responses. The tests need jq and never contact OpenRouter.

```sh
../provider-workflows/build.sh
export DEKOPON_PROVIDER_COMPONENT="$PWD/openrouter-admin-provider.wasm"
cargo test --locked --test openrouter sizes -- --nocapture
cargo test --locked
```

## Grant only reads

Start with a group that may check the balance on one agent. This Cedar policy assumes the group and agent already exist.

```cedar
permit(principal in Dekopon::Group::"readers",
       action in [Dekopon::Action::"openrouter-admin.credits.get"],
       resource == Dekopon::Provider::"openrouter-admin")
when { context has agent && context.agent == "assistant"
    && context has via && context.via == "dekopon-gatewayd" };
```

For all reviewed reads, replace the bracketed list with the output of this command from the version you deploy.

```sh
jq -sr 'map(select(.access == "read" and (.marks | index("unreviewed") | not)) | "Dekopon::Action::\"openrouter-admin.\(.command | gsub(" "; "."))\"") | "[" + join(",\n") + "]"' api/operations.jsonl
```

Review other permits too. This example grants no writes, and does not override broader grants. Some reads use POST and some GETs change state. `openrouter api METHOD PATH` uses the listed action when known. Other paths require `openrouter-admin.unlisted`, a write. Leave it ungranted.

The broker adds the login after authorization. Scope its HTTP permissions and credential mapping to the same actions, methods and paths. The [operation table](api/ENDPOINTS.md) and command help identify each login. Use a management key for account administration, an ordinary key for its workspace, either for operations marked `either`, and no login for `none`. A browser session can't be supplied by an API key. Commands refuse login headers.

## What stays in the chat

The broker's login stays with the broker. Command arguments and whole answers stay in the chat, including secrets and links that open files without a login. Review the command help before granting access. Even reads such as `videos get` can expose these links.

Takes a secret — `auth keys exchange`, `byok create`, `byok update`, `messages create`, `oauth token`, `observability destinations create`, `observability destinations update`, `presets create-from-messages`, `presets create-from-responses`, `responses create`, `vault secrets set`, `vault interns secrets set`.

Returns a secret — `keys create`, `auth keys code`, `auth keys exchange`, `oauth token`.

## Limits

Both `files create` and `audio transcriptions create` accept `--file chat-asset:3` or piped bytes with `--file sample.txt`. A numbered file keeps its media type. Use `--file-name NAME` to override the generated name.

`openrouter endpoints zdr --save` attaches the exact reply and prints a JSON receipt. Save one page at a time. Without `--save`, pipe the displayed answer or use `--json` for one line. Binary `--json` attaches a file. Speech events produce one recording with timings on stdout. The broker spools the response before the command reads it. Both the HTTP and file limits apply to saves. An incomplete stream leaves no attachment.

Read the notes after a list for omitted workspaces, filters and further pages.

Live voice, paying for credit (which needs a wallet), IDs that require path escaping and website-only features are unavailable. `auth keys code` sends the request, but OpenRouter answers only for a person signed in on its website. `alpha 3d content` prints a redirect address. The host strips its signature, so the 3D file can't be opened here.

## Updating the [operation table](api/ENDPOINTS.md)

Run `python3 -I api/check.py` to compare the table with OpenRouter, or pass a folder containing `openapi.json` and `llms-full.txt`. The same check runs weekly and on demand.

Add a row to `api/review.tsv` for each new operation. Unreviewed operations count as writes. Run the printed `api/operations.py` command, rerun the check and commit the reviewed inputs and both generated files.

For operations described only in the guides, the check finds new paths and methods. It can't detect removals or compare fields in prose or tables. Read the relevant pages whenever you change one and update `api/guides.json` by hand.

Licensed under Apache-2.0 or MIT, at your option.
