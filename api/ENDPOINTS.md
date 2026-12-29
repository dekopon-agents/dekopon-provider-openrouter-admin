# Every OpenRouter operation

Made by `operations.py` from `https://openrouter.ai/openapi.json`, SHA-256 `1e8e3e7172cf1167acc2dc989d3a7576961197b376c5d4b07d2f77c47171c4f6`, with `guides.json` and `review.tsv`. Don't edit it by hand.

**260 operations**: 216 in the description and 44 only in OpenRouter's guides. 131 read and 129 write. 20 spend money, 3 return a new secret, 10 can be sent one, 14 return a link that opens without a key, 20 can return prompt, answer or file text, and 47 return personal data.

- **Command**: after `openrouter`. Capitals are typed in place, in that order. The action is `openrouter-admin.` and the same words joined by dots. "Also" is another name for it.
- **Flags**: `*` is required. {} takes JSON. `+` is sent once for each value. Every command also takes `--json`, `--param NAME=VALUE` and `--header NAME=VALUE` for what the table doesn't know yet, `--body JSON`, and the headers that credit an app: `--http-referer`, `--x-openrouter-title`, `--x-openrouter-categories` and `--x-openrouter-app-visibility`. A list in pages takes `--all`.
- **Key**: `management` needs a management key. `either` takes that or an ordinary one. `ordinary` is for the key's own workspace. OpenRouter documents a management key on one of those, speech jobs, for their status only; nobody has tried the rest. `none` needs no key. `browser` needs a person signed in on the website.
- **Returns**: `[]` is a list of items with these fields.

## Named in the guides, with no command

`search.py` reads the whole of `https://openrouter.ai/docs/llms-full.txt` for anything that looks like a path, and prints what isn't here or explained in `guides.json`.

| Path | Why |
|---|---|
| `/api/alpha/realtime` | a live voice line (WebSocket), which a command that ends can't hold |
| `/api/v1/videos/media/{}` | a signed link; it opens without a key, so the provider hides it |
| `/api/v1/audio/speech/media/{}` | a signed link; it opens without a key, so the provider hides it |
| `/api/v1/provisioning/oauth/token` | called by the payment service when linking an account |
| `/api/v1/cursor` | a base address for an editor; it takes chat completions |
| `/api/v1/interns` | removed from the API, with everything under it |
| `GET /api/v1/videos` | the guide names it only to say that it doesn't exist |
| `/api/v1/provisioning` | the group used by the payment service |

## activity

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `GET /api/v1/activity` | `activity list` | `--date` `--api-key-hash` `--user-id` `--group-by` `--workspace-id` | [] byok_usage_inference, cached_tokens, completion_tokens, date, endpoint_id, model, model_permaslug, prompt_tokens, provider_name, reasoning_tokens, requests, usage, workspace_id | management | **read** | – |

## alpha

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `GET /api/alpha/3d/{id}/content` | `alpha 3d content ID` | – | application/octet-stream | ordinary | **read** | the file is on another host; in the guides, not in the description |
| `POST /api/alpha/3d` | `alpha 3d create` | `--model`* `--prompt` `--image-url` `--images{}` `--output-format` `--enable-pbr` `--face-count` `--seed` `--provider{}` | id, generation_id, polling_url | ordinary | **write** | in the guides, not in the description; spends money |
| `GET /api/alpha/3d/{id}` | `alpha 3d get ID` | – | id, status, status_detail, model, expires_at, usage, unsigned_urls, error | ordinary | **read** | in the guides, not in the description |
| `GET /api/alpha/3d` | `alpha 3d guide` | – | text/markdown | none | **read** | in the guides, not in the description |
| `GET /api/alpha/3d/models` | `alpha 3d models list` | – | [] id, name, input_modalities, output_modalities, max_prompt_characters, pricing, supported_parameters, allowed_passthrough_parameters | ordinary | **read** | in the guides, not in the description |
| `GET /api/alpha/3d/setup` | `alpha 3d setup` | – | text/markdown | none | **read** | in the guides, not in the description |
| `POST /api/alpha/decisions` | `alpha decisions create` | `--assets{}` `--model`* `--provider{}` `--questions{}`* `--session-id` `--state{}`* `--trace{}` `--user` | annotations, answers, id, model, provider, usage | ordinary | **write** | spends money |
| `POST /api/alpha/extractions` | `alpha extractions create` | `--assets{}` `--fields{}`* `--model`* `--provider{}` `--reference-date` `--session-id` `--state` `--trace{}` `--user` | answers, id, model, provider, state_text, truncated, usage | ordinary | **write** | spends money |
| `GET /api/alpha/realtime/models/{author}/{slug}` | `alpha realtime models get AUTHOR SLUG` | – | – | ordinary | **read** | in the guides, not in the description |
| `GET /api/alpha/realtime/models` | `alpha realtime models list` | – | [] id, name, input_modalities, output_modalities, pricing | ordinary | **read** | in the guides, not in the description |

## analytics

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `GET /api/v1/analytics/meta` | `analytics meta` | – | dimensions, granularities, metrics, operators | management | **read** | – |
| `POST /api/v1/analytics/query` | `analytics query` Also `usage`, `spend` | `--api-key-tag-key` `--classifier-dimensions{}` `--classifier-filters{}` `--dimensions` `--filters{}` `--granularity` `--group-limit` `--limit` `--metrics`* `--order-by{}` `--time-range{}` | cachedAt, data, metadata, warnings | management | **read** | personal data |

## api-key-tags

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `POST /api/v1/api-key-tags` | `api-key-tags create` | `--allowed-values` `--is-values-locked` `--key`* | allowed_values, is_values_locked, key | management | **write** | – |
| `DELETE /api/v1/api-key-tags/{key}` | `api-key-tags delete KEY` | – | deleted, removed_from_key_count | management | **write** | – |
| `GET /api/v1/api-key-tags/{key}` | `api-key-tags get KEY` | – | allowed_values, is_values_locked, key | management | **read** | – |
| `GET /api/v1/api-key-tags` | `api-key-tags list` | – | [] allowed_values, is_values_locked, key | management | **read** | – |
| `PATCH /api/v1/api-key-tags/{key}` | `api-key-tags update KEY` | `--allowed-values` `--is-values-locked` | allowed_values, is_values_locked, key | management | **write** | – |

## audio

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `POST /api/v1/audio/speech` | `audio speech create` | `--input{}`* `--input-references{}` `--instructions` `--model`* `--output-delivery` `--provider{}` `--response-format` `--separate-tracks` `--session-id` `--speed` `--stream-format` `--timestamp-granularities` `--trace{}` `--user` `--voice` | audio/* | ordinary | **write** | spends money; returns a link that opens without a key; we hide it |
| `POST /api/v1/audio/speech/jobs` | `audio speech jobs create` | `--idempotency-key` `--input{}`* `--input-references{}` `--instructions` `--model`* `--output-delivery` `--provider{}` `--response-format` `--separate-tracks` `--session-id` `--speed` `--stream-format` `--timestamp-granularities` `--trace{}` `--user` `--voice` | error, expires_at, generation_id, id, media_type, polling_url, status, url, usage | ordinary | **write** | spends money; returns a link that opens without a key; we hide it |
| `GET /api/v1/audio/speech/jobs/{jobId}` | `audio speech jobs get JOB-ID` | – | error, expires_at, generation_id, id, media_type, polling_url, status, url, usage | ordinary | **read** | returns a link that opens without a key; we hide it; prompt, answer or file text |
| `GET /api/v1/audio/speech/models/{author}/{slug}` | `audio speech models get AUTHOR SLUG` | – | created, description, endpoints, id, input_modalities, name, output_modalities | none | **read** | – |
| `GET /api/v1/audio/speech/models` | `audio speech models list` | – | [] created, description, endpoints, id, input_modalities, name, output_modalities | none | **read** | – |
| `POST /api/v1/audio/transcriptions` | `audio transcriptions create` | `--diarize` `--input-audio{}` `--keyterms` `--language` `--model` `--prompt` `--provider{}` `--response-format` `--session-id` `--temperature` `--timestamp-granularities` `--trace{}` `--user` `--file` `--source-url` | confidence, duration, entities, language, language_confidence, segments, task, text, usage, words | ordinary | **write** | spends money |
| `GET /api/v1/audio/transcriptions/models/{author}/{slug}` | `audio transcriptions models get AUTHOR SLUG` | – | created, description, endpoints, id, input_modalities, name, output_modalities | none | **read** | – |
| `GET /api/v1/audio/transcriptions/models` | `audio transcriptions models list` | – | [] created, description, endpoints, id, input_modalities, name, output_modalities | none | **read** | – |

## auth

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `POST /api/v1/auth/keys/code` | `auth keys code` | `--callback-url`* `--code-challenge` `--code-challenge-method` `--expires-at` `--key-label` `--limit` `--usage-limit-type` `--workspace-id` | app_id, created_at, id | browser | **write** | a step of a person's sign-in; the command says why it refuses |
| `POST /api/v1/auth/keys` | `auth keys exchange` | `--code`* `--code-challenge-method` `--code-verifier` | key, user_id | none | **write** | returns a secret (`key`); we hide it; personal data; a step of a person's sign-in; the command says why it refuses |

## batches

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `POST /api/v1/batches/{id}/cancel` | `batches cancel ID` | – | completion_window, created_at, endpoint, error, expires_at, finalized_at, id, model, object, output, provider, request_counts, results, status, usage | ordinary | **write** | may show part of a secret; we hide it; returns a link that opens without a key; we hide it; personal data; prompt, answer or file text |
| `POST /api/v1/batches` | `batches create` | `--callback-url` `--completion-window` `--endpoint`* `--input{}` `--model`* `--provider{}` `--requests{}` | completion_window, created_at, endpoint, error, expires_at, finalized_at, id, model, object, output, provider, request_counts, results, status, usage | ordinary | **write** | may show part of a secret; we hide it; spends money; returns a link that opens without a key; we hide it; personal data |
| `DELETE /api/v1/batches/{id}` | `batches delete ID` | – | deletion, id, object | ordinary | **write** | – |
| `GET /api/v1/batches/{id}` | `batches get ID` | – | completion_window, created_at, endpoint, error, expires_at, finalized_at, id, model, object, output, provider, request_counts, results, status, usage | ordinary | **read** | may show part of a secret; we hide it; returns a link that opens without a key; we hide it; personal data; prompt, answer or file text |
| `GET /api/v1/batches` | `batches list` | `--limit` `--after` `--status`+ `--created-after` `--created-before` | [] completion_window, created_at, endpoint, error, expires_at, finalized_at, id, model, object, output, provider, request_counts, results, status, usage | ordinary | **read** | – |
| `GET /api/v1/batches/{id}/results` | `batches results ID` | `--limit` `--cursor` | [] custom_id, error, id, response | ordinary | **read** | may show part of a secret; we hide it; returns a link that opens without a key; we hide it; personal data; prompt, answer or file text |

## benchmarks

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `GET /api/v1/benchmarks` | `benchmarks list` | `--source` `--task-type` `--benchmark-type` `--include-run-config` `--search-engine` `--search-surface` `--arena` `--category` `--max-results` | [] agentic_index, coding_agent_index, coding_agent_name, coding_index, cyber_index, decision_index, display_name, economics_index, engineering_index, finance_and_accounting_index, healthcare_and_medical_index, intelligence_index, legal_index, model_permaslug, multilingual_index, openness_index and 21 more | either | **read** | – |

## byok

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `POST /api/v1/byok` | `byok create` | `--allowed-api-key-hashes` `--allowed-models` `--allowed-user-ids` `--declared-region` `--declared-zdr` `--disabled` `--is-byok-only` `--is-exclusive` `--is-fallback` `--is-required` `--key`* `--name` `--provider`* `--workspace-id` | allowed_api_key_hashes, allowed_models, allowed_user_ids, created_at, declared_region, declared_zdr, disabled, id, is_byok_only, is_exclusive, is_fallback, is_required, label, name, provider, sort_order and 1 more | management | **write** | personal data; `key` is a secret, so the command refuses it |
| `DELETE /api/v1/byok/{id}` | `byok delete ID` | – | deleted | management | **write** | – |
| `GET /api/v1/byok/{id}` | `byok get ID` | – | allowed_api_key_hashes, allowed_models, allowed_user_ids, created_at, declared_region, declared_zdr, disabled, id, is_byok_only, is_exclusive, is_fallback, is_required, label, name, provider, sort_order and 1 more | management | **read** | personal data |
| `GET /api/v1/byok` | `byok list` | `--offset` `--limit` `--workspace-id` `--provider` | [] allowed_api_key_hashes, allowed_models, allowed_user_ids, created_at, declared_region, declared_zdr, disabled, id, is_byok_only, is_exclusive, is_fallback, is_required, label, name, provider, sort_order and 1 more | management | **read** | personal data |
| `PATCH /api/v1/byok/{id}` | `byok update ID` | `--allowed-api-key-hashes` `--allowed-models` `--allowed-user-ids` `--declared-region` `--declared-zdr` `--disabled` `--is-byok-only` `--is-exclusive` `--is-fallback` `--is-required` `--key` `--name` | allowed_api_key_hashes, allowed_models, allowed_user_ids, created_at, declared_region, declared_zdr, disabled, id, is_byok_only, is_exclusive, is_fallback, is_required, label, name, provider, sort_order and 1 more | management | **write** | personal data; `key` is a secret, so the command refuses it |

## chat

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `POST /api/v1/chat/completions` | `chat completions create` | `--x-openrouter-metadata` `--x-openrouter-cache` `--x-openrouter-cache-ttl` `--x-openrouter-cache-clear` `--x-openrouter-trace{}` `--x-anthropic-beta` `--cache-control{}` `--debug{}` `--deferred-tools{}` `--frequency-penalty` `--image-config{}` `--logit-bias{}` `--logprobs` `--max-completion-tokens` `--max-tokens` `--messages{}`* `--metadata{}` `--min-p` `--modalities` `--model` `--models` `--parallel-tool-calls` `--plugins{}` `--prediction{}` `--presence-penalty` `--prompt-cache-key` `--prompt-cache-options{}` `--provider{}` `--reasoning{}` `--reasoning-effort` `--repetition-penalty` `--response-format{}` `--route` `--seed` `--service-tier` `--session-id` `--stop{}` `--stop-server-tools-when{}` `--stream` `--stream-options{}` `--temperature` `--tool-choice{}` `--tools{}` `--top-a` `--top-k` `--top-logprobs` `--top-p` `--trace{}` `--user` | alignment, choices, created, id, model, object, openrouter_metadata, safeguard_results, service_tier, system_fingerprint, usage or text/event-stream | ordinary | **write** | spends money |

## classifications

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `GET /api/v1/classifications/task` | `classifications task` | `--window` | as_of, classifications, macro_categories, window_days | either | **read** | – |

## completions

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `POST /api/v1/completions` | `completions create` | `--x-openrouter-metadata` `--prompt`* `--cache-control{}` `--debug{}` `--deferred-tools{}` `--frequency-penalty` `--image-config{}` `--logit-bias{}` `--logprobs` `--max-completion-tokens` `--max-tokens` `--metadata{}` `--min-p` `--modalities` `--model` `--models` `--parallel-tool-calls` `--plugins{}` `--prediction{}` `--presence-penalty` `--prompt-cache-key` `--prompt-cache-options{}` `--provider{}` `--reasoning{}` `--reasoning-effort` `--repetition-penalty` `--response-format{}` `--route` `--seed` `--service-tier` `--session-id` `--stop{}` `--stop-server-tools-when{}` `--stream` `--stream-options{}` `--temperature` `--tool-choice{}` `--tools{}` `--top-a` `--top-k` `--top-logprobs` `--top-p` `--trace{}` `--user` | – | ordinary | **write** | in the guides, not in the description; spends money |

## containers

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `GET /api/v1/containers/{container_id}/files/{file_id}/content` | `containers files content CONTAINER-ID FILE-ID` | – | application/octet-stream | ordinary | **read** | prompt, answer or file text |
| `GET /api/v1/containers/{container_id}/files/{file_id}` | `containers files get CONTAINER-ID FILE-ID` | – | bytes, container_id, created_at, id, object, path, source | ordinary | **read** | – |
| `GET /api/v1/containers/{container_id}/files` | `containers files list CONTAINER-ID` | `--limit` `--after` | [] bytes, container_id, created_at, id, object, path, source | ordinary | **read** | – |
| `POST /api/v1/containers/{container_id}/files/{file_id}/promote` | `containers files promote CONTAINER-ID FILE-ID` | – | _shape, created_at, downloadable, filename, id, mime_type, size_bytes, type, bytes, object, purpose, status | ordinary | **write** | – |

## credits

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `POST /api/v1/credits/coinbase` | `credits coinbase` | – | – | none | **write** | retired: always answers 410 |
| `GET /api/v1/credits` | `credits get` Also `credits`, `balance` | – | grant_credits, grant_usage, total_credits, total_usage | either | **read** | – |
| `POST /api/v1/credits/purchases` | `credits purchases create` | `--idempotency-key`* `--credit-amount-usd`* | created_at, credit_amount_usd, failure_reason, id, network, platform_fee_usd, protocol, status, total_charged_usd | management | **write** | spends money; answers with a request for payment |
| `GET /api/v1/credits/purchases/{id}` | `credits purchases get ID` | – | created_at, credit_amount_usd, failure_reason, id, network, platform_fee_usd, protocol, status, total_charged_usd | either | **read** | – |
| `GET /api/v1/credits/purchases` | `credits purchases guide` | – | text/markdown | none | **read** | – |
| `GET /api/v1/credits/purchases/setup` | `credits purchases setup` | – | text/markdown | none | **read** | – |
| `GET /api/v1/credits/purchases/SKILL.md` | `credits purchases skill` | – | text/markdown | none | **read** | – |

## datasets

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `GET /api/v1/datasets/app-rankings` | `datasets app-rankings` | `--category` `--subcategory` `--sort` `--start-date` `--end-date` `--limit` `--offset` | [] app_id, app_name, rank, total_requests, total_tokens | either | **read** | – |
| `GET /api/v1/datasets/rankings-daily` | `datasets rankings-daily` | `--start-date` `--end-date` `--period` `--modality` `--context-bucket` `--category` `--language-type` | [] date, model_permaslug, total_tokens | either | **read** | – |
| `GET /api/v1/datasets/session-cost` | `datasets session-cost` | `--app-slug` `--model` `--turn-range` `--limit` `--offset` | [] app_name, app_slug, median_session_cost_usd, model_permaslug, turn_range | either | **read** | – |

## decisions

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `POST /api/v1/decisions` | `decisions create` | `--assets{}` `--model`* `--provider{}` `--questions{}`* `--reference-date` `--session-id` `--state{}` `--trace{}` `--user` | annotations, answers, id, model, provider, state_text, truncated, usage | ordinary | **write** | spends money |

## embeddings

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `POST /api/v1/embeddings` | `embeddings create` | `--x-openrouter-cache` `--x-openrouter-cache-ttl` `--x-openrouter-cache-clear` `--dimensions` `--encoding-format` `--input{}`* `--input-type` `--model`* `--provider{}` `--session-id` `--trace{}` `--user` | [] document_index, embedding, index, object or text/event-stream | ordinary | **write** | spends money |
| `GET /api/v1/embeddings/models` | `embeddings models list` | `--offset` `--limit` | [] alias_target, architecture, benchmarks, canonical_slug, context_length, created, default_parameters, description, endpoints, expiration_date, hugging_face_id, id, is_open_weight, knowledge_cutoff, links, name and 7 more | none | **read** | – |

## endpoints

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `GET /api/v1/endpoints/zdr` | `endpoints zdr` | – | [] allowed_passthrough_parameters, context_length, latency_last_30m, max_completion_tokens, max_prompt_tokens, model_id, model_name, name, native_tools, perf_last_30m_by_workload, pricing, pricing_entries, provider_name, quantization, service_tier, status and 13 more | none | **read** | – |

## external-users

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `POST /api/v1/external-users` | `external-users create` | `--user`* | created_at, is_active, updated_at, user | management | **write** | personal data |
| `DELETE /api/v1/external-users/{user}` | `external-users delete USER` | – | – | management | **write** | – |
| `GET /api/v1/external-users/{user}` | `external-users get USER` | – | created_at, is_active, updated_at, user | management | **read** | personal data |
| `GET /api/v1/external-users` | `external-users list` | `--offset` `--limit` `--user` `--include-inactive` | [] created_at, is_active, updated_at, user | management | **read** | personal data |
| `PATCH /api/v1/external-users/{user}` | `external-users update USER` | `--is-active`* | created_at, is_active, updated_at, user | management | **write** | personal data |

## feedback

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `POST /api/v1/feedback` | `feedback create` | `--actual` `--details`* `--expected` `--impact`* `--other-type` `--source` `--submission-id` `--summary`* `--task` `--tool` `--topic` `--type`* `--user-consented` | feedback_item_id, review_required, success | none | **write** | – |

## files

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `GET /api/v1/files/{file_id}/content` | `files content FILE-ID` | `--workspace-id` `--provider` | application/octet-stream | ordinary | **read** | prompt, answer or file text |
| `POST /api/v1/files` | `files create` | `--workspace-id` `--provider` `--file`* | _shape, created_at, downloadable, filename, id, mime_type, size_bytes, type, bytes, object, purpose, status | ordinary | **write** | – |
| `DELETE /api/v1/files/{file_id}` | `files delete FILE-ID` | `--workspace-id` `--provider` | _shape, id, type, deleted, object | ordinary | **write** | – |
| `GET /api/v1/files/{file_id}` | `files get FILE-ID` | `--workspace-id` `--provider` | _shape, created_at, downloadable, filename, id, mime_type, size_bytes, type, bytes, object, purpose, status | ordinary | **read** | – |
| `GET /api/v1/files` | `files list` | `--limit` `--cursor` `--workspace-id` `--provider` `--after` `--after-id` `--before-id` `--order` `--anthropic-version` | [] _shape, created_at, downloadable, filename, id, mime_type, size_bytes, type | ordinary | **read** | – |
| `GET /api/v1/files/usage` | `files usage` | `--workspace-id` | limit_bytes, used_bytes, workspace | ordinary | **read** | – |

## generation

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `GET /api/v1/generation/content` | `generation content` | `--id`* | error, input, output | either | **read** | prompt, answer or file text |
| `POST /api/v1/generation/feedback` | `generation feedback` | `--category`* `--comment` `--generation-id`* | success | management | **write** | – |
| `GET /api/v1/generation` | `generation get` Also `generation` | `--id`* | api_type, app_id, billed_duration_ms, cache_discount, cancelled, created_at, data_region, external_user, finish_reason, generation_time, http_referer, id, is_byok, latency, metadata, model and 34 more | either | **read** | personal data |

## guardrails

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `GET /api/v1/guardrails/assignments/keys` | `guardrails assignments keys` Also `keys guardrails` | `--offset` `--limit` `--workspace-id` | [] assigned_by, created_at, guardrail_id, id, key_hash, key_label, key_name | management | **read** | personal data |
| `GET /api/v1/guardrails/assignments/members` | `guardrails assignments members` | `--offset` `--limit` `--workspace-id` | [] assigned_by, created_at, guardrail_id, id, organization_id, user_id | management | **read** | personal data |
| `POST /api/v1/guardrails` | `guardrails create` | `--allow-provisional-providers` `--allow-safety-retention-google` `--allow-safety-retention-openai` `--allow-safety-retention-other` `--allowed-data-regions` `--allowed-models` `--allowed-providers` `--content-filter-builtins{}` `--content-filters{}` `--description` `--enable-free-model-publication` `--enable-free-model-training` `--enable-paid-model-training` `--enforce-first-party-harness-models` `--enforce-verified-zdr` `--enforce-zdr` `--enforce-zdr-anthropic` `--enforce-zdr-google` `--enforce-zdr-openai` `--enforce-zdr-other` `--enforce-zdr-xai` `--ignored-models` `--ignored-providers` `--include-byok-in-budgets` `--limit-usd` `--name`* `--reset-interval` `--workspace-id` | allow_provisional_providers, allow_safety_retention_google, allow_safety_retention_openai, allow_safety_retention_other, allowed_data_regions, allowed_models, allowed_providers, content_filter_builtins, content_filters, created_at, description, enable_free_model_publication, enable_free_model_training, enable_paid_model_training, enforce_first_party_harness_models, enforce_verified_zdr and 15 more | management | **write** | – |
| `DELETE /api/v1/guardrails/{id}` | `guardrails delete ID` | – | deleted | management | **write** | – |
| `GET /api/v1/guardrails/{id}` | `guardrails get ID` | – | allow_provisional_providers, allow_safety_retention_google, allow_safety_retention_openai, allow_safety_retention_other, allowed_data_regions, allowed_models, allowed_providers, content_filter_builtins, content_filters, created_at, description, enable_free_model_publication, enable_free_model_training, enable_paid_model_training, enforce_first_party_harness_models, enforce_verified_zdr and 15 more | management | **read** | – |
| `POST /api/v1/guardrails/{id}/assignments/keys` | `guardrails keys assign ID` | `--key-hashes`* | assigned_count | management | **write** | – |
| `GET /api/v1/guardrails/{id}/assignments/keys` | `guardrails keys list ID` | `--offset` `--limit` | [] assigned_by, created_at, guardrail_id, id, key_hash, key_label, key_name | management | **read** | personal data |
| `POST /api/v1/guardrails/{id}/assignments/keys/remove` | `guardrails keys unassign ID` | `--key-hashes`* | unassigned_count | management | **write** | – |
| `GET /api/v1/guardrails` | `guardrails list` | `--offset` `--limit` `--workspace-id` | [] allow_provisional_providers, allow_safety_retention_google, allow_safety_retention_openai, allow_safety_retention_other, allowed_data_regions, allowed_models, allowed_providers, content_filter_builtins, content_filters, created_at, description, enable_free_model_publication, enable_free_model_training, enable_paid_model_training, enforce_first_party_harness_models, enforce_verified_zdr and 15 more | management | **read** | – |
| `POST /api/v1/guardrails/{id}/assignments/members` | `guardrails members assign ID` | `--member-user-ids`* | assigned_count | management | **write** | – |
| `GET /api/v1/guardrails/{id}/assignments/members` | `guardrails members list ID` | `--offset` `--limit` | [] assigned_by, created_at, guardrail_id, id, organization_id, user_id | management | **read** | personal data |
| `POST /api/v1/guardrails/{id}/assignments/members/remove` | `guardrails members unassign ID` | `--member-user-ids`* | unassigned_count | management | **write** | – |
| `POST /api/v1/guardrails/policies/account` | `guardrails policies account create` | `--config{}`* `--floor-reassignment{}` `--is-default` `--keep-previous-default-workspaces` `--name`* `--opted-out-workspace-ids` `--policy-type`* `--released-floor-workspace-ids` `--workspace-ids` | config, created_at, id, is_default, is_synced, is_workspace_default_synced, name, opted_out_workspace_ids, policy_type, updated_at, workspace_count, workspace_ids | management | **write** | – |
| `DELETE /api/v1/guardrails/policies/account/{id}` | `guardrails policies account delete ID` | – | – | management | **write** | – |
| `GET /api/v1/guardrails/policies/account` | `guardrails policies account list` | `--offset` `--limit` | [] config, created_at, id, is_default, is_synced, is_workspace_default_synced, name, opted_out_workspace_ids, policy_type, updated_at, workspace_count, workspace_ids | management | **read** | – |
| `PUT /api/v1/guardrails/policies/account/{id}` | `guardrails policies account set ID` | `--config{}`* `--floor-reassignment{}` `--is-default` `--keep-previous-default-workspaces` `--name`* `--opted-out-workspace-ids` `--policy-type`* `--released-floor-workspace-ids` `--workspace-ids` | config, created_at, id, is_default, is_synced, is_workspace_default_synced, name, opted_out_workspace_ids, policy_type, updated_at, workspace_count, workspace_ids | management | **write** | – |
| `GET /api/v1/guardrails/policies/assignments/api-keys/{hash}` | `guardrails policies assignments api-keys get HASH` | `--workspace-id` `--policy-type`* | opted_out, policy_ids, workspace_default_policy_ids | management | **write** | a GET that creates what it reads |
| `PUT /api/v1/guardrails/policies/assignments/api-keys/{hash}` | `guardrails policies assignments api-keys set HASH` | `--assigned`* `--expected-assignment{}`* `--policy-id`* `--policy-type`* `--workspace-id` | – | management | **write** | – |
| `GET /api/v1/guardrails/policies/assignments/members/{member_id}` | `guardrails policies assignments members get MEMBER-ID` | `--workspace-id` `--policy-type`* | opted_out, policy_ids, workspace_default_policy_ids | management | **write** | a GET that creates what it reads |
| `PUT /api/v1/guardrails/policies/assignments/members/{member_id}` | `guardrails policies assignments members set MEMBER-ID` | `--assigned`* `--expected-assignment{}`* `--policy-id`* `--policy-type`* `--workspace-id` | – | management | **write** | – |
| `GET /api/v1/guardrails/policies/assignments/scim-groups/{mapping_id}` | `guardrails policies assignments scim-groups get MAPPING-ID` | – | budget, model_availability, moderation, rate_limit, scim_group_id, scim_group_mapping_id, workspace_id | management | **read** | – |
| `GET /api/v1/guardrails/policies/assignments/scim-groups` | `guardrails policies assignments scim-groups list` | – | [] budget, model_availability, moderation, rate_limit, scim_group_id, scim_group_mapping_id, workspace_id | management | **read** | – |
| `GET /api/v1/guardrails/policies/assignments/scim-groups/{mapping_id}/opt-outs` | `guardrails policies assignments scim-groups opt-outs list MAPPING-ID` | – | [] policy_type, user_id | management | **read** | personal data |
| `DELETE /api/v1/guardrails/policies/assignments/scim-groups/{mapping_id}/opt-outs` | `guardrails policies assignments scim-groups opt-outs restore MAPPING-ID` | `--user-id`* `--policy-type`* | deleted | management | **write** | – |
| `PATCH /api/v1/guardrails/policies/assignments/scim-groups/{mapping_id}` | `guardrails policies assignments scim-groups update MAPPING-ID` | `--budget` `--model-availability` `--moderation` `--rate-limit` | budget, model_availability, moderation, rate_limit, scim_group_id, scim_group_mapping_id, workspace_id | management | **write** | – |
| `POST /api/v1/guardrails/policies/budget` | `guardrails policies budget create` | `--api-key-hashes` `--config{}`* `--is-workspace-default` `--member-ids` `--move-existing-assignments` `--name`* `--opted-out-api-key-hashes` `--opted-out-member-ids` `--policy-type`* `--workspace-id` | config, id, name, policy_type | management | **write** | – |
| `DELETE /api/v1/guardrails/policies/budget/{id}` | `guardrails policies budget delete ID` | `--workspace-id` | – | management | **write** | – |
| `GET /api/v1/guardrails/policies/budget/{id}` | `guardrails policies budget get ID` | `--workspace-id` | api_key_hashes, config, id, is_workspace_default, member_ids, name, opted_out_api_key_hashes, opted_out_member_ids, overridden_api_key_hashes, overridden_member_ids, policy_type, reference, replaces_legacy_default, updated_at | management | **read** | personal data |
| `GET /api/v1/guardrails/policies/budget` | `guardrails policies budget list` | `--offset` `--limit` `--workspace-id` | [] api_key_count, config, id, is_legacy_mapped, is_workspace_default, legacy_guardrail_ids, member_count, name, policy_type, replaced_legacy_guardrail_ids, updated_at | management | **read** | – |
| `PUT /api/v1/guardrails/policies/budget/{id}` | `guardrails policies budget set ID` | `--api-key-hashes` `--config{}`* `--is-workspace-default` `--member-ids` `--name`* `--opted-out-api-key-hashes` `--opted-out-member-ids` `--workspace-id` | config, id, name, policy_type | management | **write** | – |
| `POST /api/v1/guardrails/policies/capacity` | `guardrails policies capacity create` | `--api-key-hashes` `--config{}`* `--is-workspace-default` `--member-ids` `--move-existing-assignments` `--name`* `--opted-out-api-key-hashes` `--opted-out-member-ids` `--policy-type`* `--workspace-id` | config, id, name, policy_type | management | **write** | – |
| `DELETE /api/v1/guardrails/policies/capacity/{id}` | `guardrails policies capacity delete ID` | `--workspace-id` | – | management | **write** | – |
| `GET /api/v1/guardrails/policies/capacity/{id}` | `guardrails policies capacity get ID` | `--workspace-id` | api_key_hashes, config, id, is_workspace_default, member_ids, name, opted_out_api_key_hashes, opted_out_member_ids, overridden_api_key_hashes, overridden_member_ids, policy_type, reference, updated_at | management | **read** | personal data |
| `GET /api/v1/guardrails/policies/capacity` | `guardrails policies capacity list` | `--offset` `--limit` `--workspace-id` | [] api_key_count, config, id, is_workspace_default, member_count, name, policy_type, updated_at | management | **read** | – |
| `PUT /api/v1/guardrails/policies/capacity/{id}` | `guardrails policies capacity set ID` | `--api-key-hashes` `--config{}`* `--is-workspace-default` `--member-ids` `--name`* `--opted-out-api-key-hashes` `--opted-out-member-ids` `--workspace-id` | config, id, name, policy_type | management | **write** | – |
| `POST /api/v1/guardrails/policies/model-availability` | `guardrails policies model-availability create` | `--api-key-hashes` `--config{}`* `--is-workspace-default` `--member-ids` `--move-existing-assignments` `--name`* `--opted-out-api-key-hashes` `--opted-out-member-ids` `--policy-type`* `--workspace-id` | config, id, name, policy_type | management | **write** | – |
| `DELETE /api/v1/guardrails/policies/model-availability/{id}` | `guardrails policies model-availability delete ID` | `--workspace-id` | – | management | **write** | – |
| `GET /api/v1/guardrails/policies/model-availability/{id}` | `guardrails policies model-availability get ID` | `--workspace-id` | api_key_hashes, config, id, is_workspace_default, member_ids, name, opted_out_api_key_hashes, opted_out_member_ids, overridden_api_key_hashes, overridden_member_ids, policy_type, reference, replaces_legacy_default, updated_at | management | **read** | personal data |
| `GET /api/v1/guardrails/policies/model-availability` | `guardrails policies model-availability list` | `--offset` `--limit` `--workspace-id` | [] api_key_count, config, id, is_legacy_mapped, is_workspace_default, legacy_guardrail_ids, member_count, name, policy_type, replaced_legacy_guardrail_ids, updated_at | management | **read** | – |
| `PUT /api/v1/guardrails/policies/model-availability/{id}` | `guardrails policies model-availability set ID` | `--api-key-hashes` `--config{}`* `--is-workspace-default` `--member-ids` `--name`* `--opted-out-api-key-hashes` `--opted-out-member-ids` `--workspace-id` | config, id, name, policy_type | management | **write** | – |
| `POST /api/v1/guardrails/policies/moderation` | `guardrails policies moderation create` | `--api-key-hashes` `--config{}`* `--is-workspace-default` `--member-ids` `--move-existing-assignments` `--name`* `--opted-out-api-key-hashes` `--opted-out-member-ids` `--policy-type`* `--workspace-id` | config, id, name, policy_type | management | **write** | – |
| `DELETE /api/v1/guardrails/policies/moderation/{id}` | `guardrails policies moderation delete ID` | `--workspace-id` | – | management | **write** | – |
| `GET /api/v1/guardrails/policies/moderation/{id}` | `guardrails policies moderation get ID` | `--workspace-id` | api_key_hashes, config, id, is_account_policy, is_workspace_default, member_ids, name, opted_out_api_key_hashes, opted_out_member_ids, overridden_api_key_hashes, overridden_member_ids, policy_type, reference, replaces_legacy_default, updated_at | management | **read** | personal data |
| `GET /api/v1/guardrails/policies/moderation` | `guardrails policies moderation list` | `--offset` `--limit` `--workspace-id` | [] api_key_count, config, id, is_legacy_mapped, is_workspace_default, legacy_guardrail_ids, member_count, name, policy_type, replaced_legacy_guardrail_ids, updated_at | management | **read** | – |
| `PUT /api/v1/guardrails/policies/moderation/{id}` | `guardrails policies moderation set ID` | `--api-key-hashes` `--config{}`* `--is-workspace-default` `--member-ids` `--name`* `--opted-out-api-key-hashes` `--opted-out-member-ids` `--workspace-id` | config, id, name, policy_type | management | **write** | – |
| `PATCH /api/v1/guardrails/{id}` | `guardrails update ID` | `--allow-provisional-providers` `--allow-safety-retention-google` `--allow-safety-retention-openai` `--allow-safety-retention-other` `--allowed-data-regions` `--allowed-models` `--allowed-providers` `--content-filter-builtins{}` `--content-filters{}` `--description` `--enable-free-model-publication` `--enable-free-model-training` `--enable-paid-model-training` `--enforce-first-party-harness-models` `--enforce-verified-zdr` `--enforce-zdr` `--enforce-zdr-anthropic` `--enforce-zdr-google` `--enforce-zdr-openai` `--enforce-zdr-other` `--enforce-zdr-xai` `--ignored-models` `--ignored-providers` `--include-byok-in-budgets` `--limit-usd` `--name` `--reset-interval` | allow_provisional_providers, allow_safety_retention_google, allow_safety_retention_openai, allow_safety_retention_other, allowed_data_regions, allowed_models, allowed_providers, content_filter_builtins, content_filters, created_at, description, enable_free_model_publication, enable_free_model_training, enable_paid_model_training, enforce_first_party_harness_models, enforce_verified_zdr and 15 more | management | **write** | – |

## images

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `POST /api/v1/images` | `images create` | `--aspect-ratio` `--background` `--frame-count` `--frame-duration-ms` `--image-edit-details{}` `--input-references{}` `--markup{}` `--model`* `--n` `--output-compression` `--output-format` `--prompt` `--provider{}` `--quality` `--resolution` `--response-format` `--seed` `--session-id` `--size` `--stream` `--trace{}` `--user` | [] b64_json, image_edit_details, layer, media_type, url or text/event-stream | ordinary | **write** | spends money; returns a link that opens without a key; we hide it |
| `POST /api/v1/images/generations` | `images generations` | `--aspect-ratio` `--background` `--frame-count` `--frame-duration-ms` `--image-edit-details{}` `--input-references{}` `--markup{}` `--model`* `--n` `--output-compression` `--output-format` `--prompt` `--provider{}` `--quality` `--resolution` `--response-format` `--seed` `--session-id` `--size` `--stream` `--trace{}` `--user` | [] url, b64_json | ordinary | **write** | in the guides, not in the description; spends money; returns a link that opens without a key; we hide it |
| `POST /api/v1/images/jobs` | `images jobs create` | `--idempotency-key` `--aspect-ratio` `--background` `--frame-count` `--frame-duration-ms` `--image-edit-details{}` `--input-references{}` `--markup{}` `--model`* `--n` `--output-compression` `--output-format` `--prompt` `--provider{}` `--quality` `--resolution` `--response-format` `--seed` `--session-id` `--size` `--stream` `--trace{}` `--user` | error, expires_at, generation_id, id, polling_url, status, urls, usage | ordinary | **write** | spends money; returns a link that opens without a key; we hide it |
| `GET /api/v1/images/jobs/{jobId}` | `images jobs get JOB-ID` | – | error, expires_at, generation_id, id, polling_url, status, urls, usage | ordinary | **read** | returns a link that opens without a key; we hide it; prompt, answer or file text |
| `GET /api/v1/images/models/{author}/{slug}/endpoints` | `images models endpoints AUTHOR SLUG` | – | endpoints, id | either | **read** | – |
| `GET /api/v1/images/models` | `images models list` | – | [] architecture, created, description, endpoints, id, input_modalities, name, output_modalities, supported_parameters, supports_streaming | either | **read** | – |

## key

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `GET /api/v1/key` | `key get` | – | allowed_data_regions, budgets, byok_usage, byok_usage_daily, byok_usage_monthly, byok_usage_weekly, creator_user_id, data_policy, effective_budget, expires_at, free_model_daily_requests, include_byok_in_limit, is_free_tier, is_management_key, is_provisioning_key, label and 10 more | either | **read** | personal data |

## keys

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `POST /api/v1/keys` | `keys create` | `--creator-user-id` `--expires-at` `--external{}` `--include-byok-in-limit` `--limit` `--limit-reset` `--name`* `--tags{}` `--workspace-id` | byok_usage, byok_usage_daily, byok_usage_monthly, byok_usage_weekly, created_at, creator_user_id, disabled, expires_at, external_user, hash, include_byok_in_limit, label, last_used_at, limit, limit_remaining, limit_reset and 9 more | management | **write** | returns a secret (`key`); we hide it; personal data |
| `DELETE /api/v1/keys/{hash}` | `keys delete HASH` | – | deleted, propagation_seconds | management | **write** | – |
| `GET /api/v1/keys/{hash}` | `keys get HASH` | – | byok_usage, byok_usage_daily, byok_usage_monthly, byok_usage_weekly, created_at, creator_user_id, disabled, expires_at, external_user, hash, include_byok_in_limit, label, last_used_at, limit, limit_remaining, limit_reset and 8 more | management | **read** | personal data |
| `GET /api/v1/keys` | `keys list` | `--include-disabled` `--include-expired` `--offset` `--workspace-id` `--tag` `--creator-user-id` | [] byok_usage, byok_usage_daily, byok_usage_monthly, byok_usage_weekly, created_at, creator_user_id, disabled, expires_at, external_user, hash, include_byok_in_limit, label, last_used_at, limit, limit_remaining, limit_reset and 8 more | management | **read** | personal data |
| `PATCH /api/v1/keys/{hash}` | `keys update HASH` | `--disabled` `--include-byok-in-limit` `--limit` `--limit-reset` `--name` `--tags{}` `--workspace-id` | byok_usage, byok_usage_daily, byok_usage_monthly, byok_usage_weekly, created_at, creator_user_id, disabled, expires_at, external_user, hash, include_byok_in_limit, label, last_used_at, limit, limit_remaining, limit_reset and 9 more | management | **write** | personal data |

## messages

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `POST /api/v1/messages` | `messages create` | `--x-openrouter-metadata` `--x-openrouter-cache` `--x-openrouter-cache-ttl` `--x-openrouter-cache-clear` `--x-openrouter-trace{}` `--x-anthropic-beta` `--cache-control{}` `--compaction{}` `--context-management{}` `--deferred-tools{}` `--fallbacks{}` `--max-tokens` `--mcp-servers{}` `--messages{}`* `--metadata{}` `--model`* `--models` `--output-config{}` `--plugins{}` `--provider{}` `--route` `--safeguards{}` `--service-tier` `--session-id` `--speed` `--stop-sequences` `--stop-server-tools-when{}` `--stream` `--system{}` `--temperature` `--thinking{}` `--tool-choice{}` `--tools{}` `--top-k` `--top-p` `--trace{}` `--user` | container, content, id, input_transformations, model, role, stop_details, stop_reason, stop_sequence, type, usage, context_management, openrouter_metadata, provider, safeguard_results or text/event-stream | ordinary | **write** | spends money; `mcp_servers.authorization_token` is a secret, so the command refuses it |

## models

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `GET /api/v1/models/count` | `models count` | `--output-modalities` | count | none | **read** | – |
| `GET /api/v1/models/{author}/{slug}/endpoints` | `models endpoints AUTHOR SLUG` Also `models providers`, `models prices` | – | architecture, created, description, endpoints, id, name | either | **read** | – |
| `GET /api/v1/model/{author}/{slug}` | `models get AUTHOR SLUG` | – | alias_target, architecture, benchmarks, canonical_slug, context_length, created, default_parameters, description, endpoints, expiration_date, hugging_face_id, id, is_open_weight, knowledge_cutoff, links, name and 7 more | either | **read** | – |
| `GET /api/v1/models` | `models list` | `--offset` `--limit` `--category` `--supported-parameters` `--output-modalities` `--sort` `--q` `--input-modalities` `--endpoints` `--context` `--min-price` `--max-price` `--arch` `--model-authors` `--providers` `--distillable` `--zdr` `--region` `--min-output-price` `--max-output-price` `--min-age-days` `--max-age-days` `--min-intelligence-index` `--max-intelligence-index` `--min-coding-index` `--max-coding-index` `--min-agentic-index` `--max-agentic-index` `--min-finance-and-accounting-index` `--max-finance-and-accounting-index` `--min-strategy-and-ops-index` `--max-strategy-and-ops-index` `--min-legal-index` `--max-legal-index` `--min-healthcare-and-medical-index` `--max-healthcare-and-medical-index` `--min-engineering-index` `--max-engineering-index` `--min-economics-index` `--max-economics-index` `--min-cyber-index` `--max-cyber-index` `--min-openness-index` `--max-openness-index` `--min-multilingual-index` `--max-multilingual-index` `--min-decision-index` `--max-decision-index` `--min-coding-agent-index` `--max-coding-agent-index` `--min-tool-success-rate` `--max-tool-success-rate` | [] alias_target, architecture, benchmarks, canonical_slug, context_length, created, default_parameters, description, endpoints, expiration_date, hugging_face_id, id, is_open_weight, knowledge_cutoff, links, name and 7 more | none | **read** | – |
| `GET /api/v1/models/user` | `models user` | `--offset` `--limit` `--output-modalities` `--sort` `--client` | [] alias_target, architecture, benchmarks, canonical_slug, context_length, created, default_parameters, description, endpoints, expiration_date, hugging_face_id, id, is_open_weight, knowledge_cutoff, links, name and 7 more | either | **read** | – |

## oauth

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `GET /api/v1/oauth/jwks` | `oauth jwks` | – | keys | none | **read** | – |
| `POST /api/v1/oauth/token` | `oauth token` | `--federation-policy-id` `--grant-type`* `--requested-token-type` `--resource` `--scope` `--subject-token`* `--subject-token-type`* | access_token, expires_in, issued_token_type, scope, token_type | none | **write** | returns a secret (`access_token`); we hide it; a step of a person's sign-in; the command says why it refuses |

## observability

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `POST /api/v1/observability/destinations` | `observability destinations create` | `--api-key-hashes` `--broadcast-generation-cost` `--broadcast-generation-cost-allocation` `--broadcast-generation-identity` `--broadcast-generation-request-context` `--config{}`* `--enabled` `--filter-rules{}` `--name`* `--privacy-mode` `--regions` `--sampling-rate` `--type`* `--workspace-id` | api_key_hashes, broadcast_generation_cost, broadcast_generation_cost_allocation, broadcast_generation_identity, broadcast_generation_request_context, config, created_at, enabled, filter_rules, id, name, privacy_mode, regions, sampling_rate, type, updated_at and 1 more | management | **write** | may show part of a secret; we hide it; `config.accessKeyId` is a secret, so the command refuses it; `config.apiKey` is a secret, so the command refuses it; `config.dsn` is a secret, so the command refuses it; `config.headers` is a secret, so the command refuses it; `config.licenseKey` is a secret, so the command refuses it; `config.password` is a secret, so the command refuses it; `config.secretAccessKey` is a secret, so the command refuses it; `config.secretKey` is a secret, so the command refuses it; `config.sessionToken` is a secret, so the command refuses it; `config.spaceKey` is a secret, so the command refuses it; `config.token` is a secret, so the command refuses it |
| `DELETE /api/v1/observability/destinations/{id}` | `observability destinations delete ID` | – | deleted | management | **write** | – |
| `GET /api/v1/observability/destinations/{id}` | `observability destinations get ID` | – | api_key_hashes, broadcast_generation_cost, broadcast_generation_cost_allocation, broadcast_generation_identity, broadcast_generation_request_context, config, created_at, enabled, filter_rules, id, name, privacy_mode, regions, sampling_rate, type, updated_at and 1 more | management | **read** | may show part of a secret; we hide it |
| `GET /api/v1/observability/destinations` | `observability destinations list` | `--offset` `--limit` `--workspace-id` | [] api_key_hashes, broadcast_generation_cost, broadcast_generation_cost_allocation, broadcast_generation_identity, broadcast_generation_request_context, config, created_at, enabled, filter_rules, id, name, privacy_mode, regions, sampling_rate, type, updated_at and 1 more | management | **read** | may show part of a secret; we hide it |
| `PATCH /api/v1/observability/destinations/{id}` | `observability destinations update ID` | `--api-key-hashes` `--broadcast-generation-cost` `--broadcast-generation-cost-allocation` `--broadcast-generation-identity` `--broadcast-generation-request-context` `--config{}` `--enabled` `--filter-rules{}` `--name` `--privacy-mode` `--regions` `--sampling-rate` | api_key_hashes, broadcast_generation_cost, broadcast_generation_cost_allocation, broadcast_generation_identity, broadcast_generation_request_context, config, created_at, enabled, filter_rules, id, name, privacy_mode, regions, sampling_rate, type, updated_at and 1 more | management | **write** | may show part of a secret; we hide it; `config.accessKeyId` is a secret, so the command refuses it; `config.apiKey` is a secret, so the command refuses it; `config.dsn` is a secret, so the command refuses it; `config.headers` is a secret, so the command refuses it; `config.licenseKey` is a secret, so the command refuses it; `config.password` is a secret, so the command refuses it; `config.secretAccessKey` is a secret, so the command refuses it; `config.secretKey` is a secret, so the command refuses it; `config.sessionToken` is a secret, so the command refuses it; `config.spaceKey` is a secret, so the command refuses it; `config.token` is a secret, so the command refuses it |

## organization

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `GET /api/v1/organization/members` | `organization members list` Also `org members`, `members` | `--offset` `--limit` | [] email, external_id, first_name, id, last_name, role | management | **read** | personal data |
| `GET /api/v1/organization/settings` | `organization settings get` | – | api_key_tag_policy, id, is_filtered_model_catalog_enabled | management | **read** | – |
| `PATCH /api/v1/organization/settings` | `organization settings update` | `--api-key-tag-policy{}` `--is-filtered-model-catalog-enabled` | api_key_tag_policy, id, is_filtered_model_catalog_enabled | management | **write** | – |

## presets

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `POST /api/v1/presets/{slug}/chat/completions` | `presets create-from-chat SLUG` | `--workspace-id` `--cache-control{}` `--debug{}` `--deferred-tools{}` `--frequency-penalty` `--image-config{}` `--logit-bias{}` `--logprobs` `--max-completion-tokens` `--max-tokens` `--messages{}`* `--metadata{}` `--min-p` `--modalities` `--model` `--models` `--parallel-tool-calls` `--plugins{}` `--prediction{}` `--presence-penalty` `--prompt-cache-key` `--prompt-cache-options{}` `--provider{}` `--reasoning{}` `--reasoning-effort` `--repetition-penalty` `--response-format{}` `--route` `--seed` `--service-tier` `--session-id` `--stop{}` `--stop-server-tools-when{}` `--stream` `--stream-options{}` `--temperature` `--tool-choice{}` `--tools{}` `--top-a` `--top-k` `--top-logprobs` `--top-p` `--trace{}` `--user` | created_at, creator_user_id, description, designated_version_id, id, name, slug, status, status_updated_at, updated_at, workspace_id, designated_version | management | **write** | personal data |
| `POST /api/v1/presets/{slug}/messages` | `presets create-from-messages SLUG` | `--workspace-id` `--cache-control{}` `--compaction{}` `--context-management{}` `--deferred-tools{}` `--fallbacks{}` `--max-tokens` `--mcp-servers{}` `--messages{}`* `--metadata{}` `--model`* `--models` `--output-config{}` `--plugins{}` `--provider{}` `--route` `--safeguards{}` `--service-tier` `--session-id` `--speed` `--stop-sequences` `--stop-server-tools-when{}` `--stream` `--system{}` `--temperature` `--thinking{}` `--tool-choice{}` `--tools{}` `--top-k` `--top-p` `--trace{}` `--user` | created_at, creator_user_id, description, designated_version_id, id, name, slug, status, status_updated_at, updated_at, workspace_id, designated_version | management | **write** | personal data; `mcp_servers.authorization_token` is a secret, so the command refuses it |
| `POST /api/v1/presets/{slug}/responses` | `presets create-from-responses SLUG` | `--workspace-id` `--access-programs{}` `--background` `--cache-control{}` `--context-management{}` `--debug{}` `--deferred-tools{}` `--frequency-penalty` `--image-config{}` `--include` `--input{}` `--instructions` `--max-output-tokens` `--max-tool-calls` `--metadata{}` `--modalities` `--model` `--models` `--parallel-tool-calls` `--plugins{}` `--presence-penalty` `--previous-response-id{}` `--prompt{}` `--prompt-cache-key` `--prompt-cache-options{}` `--provider{}` `--reasoning{}` `--route` `--safety-identifier` `--service-tier` `--session-id` `--stop{}` `--stop-server-tools-when{}` `--store` `--stream` `--temperature` `--text{}` `--tool-choice{}` `--tools{}` `--top-k` `--top-logprobs` `--top-p` `--trace{}` `--truncation` `--user` | created_at, creator_user_id, description, designated_version_id, id, name, slug, status, status_updated_at, updated_at, workspace_id, designated_version | management | **write** | personal data; `tools.authorization` is a secret, so the command refuses it; `tools.headers` is a secret, so the command refuses it; `tools.parameters.authorization` is a secret, so the command refuses it; `tools.parameters.headers` is a secret, so the command refuses it |
| `DELETE /api/v1/presets/{slug}` | `presets delete SLUG` | `--workspace-id` | created_at, creator_user_id, description, designated_version_id, id, name, slug, status, status_updated_at, updated_at, workspace_id, designated_version | management | **write** | personal data |
| `GET /api/v1/presets/{slug}` | `presets get SLUG` | `--workspace-id` | created_at, creator_user_id, description, designated_version_id, id, name, slug, status, status_updated_at, updated_at, workspace_id, designated_version | either | **read** | personal data; prompt, answer or file text |
| `GET /api/v1/presets` | `presets list` | `--offset` `--limit` `--workspace-id` | [] created_at, creator_user_id, description, designated_version_id, id, name, slug, status, status_updated_at, updated_at, workspace_id | either | **read** | personal data; prompt, answer or file text |
| `POST /api/v1/presets/{slug}/restore` | `presets restore SLUG` | `--workspace-id` | created_at, creator_user_id, description, designated_version_id, id, name, slug, status, status_updated_at, updated_at, workspace_id, designated_version | management | **write** | personal data |
| `GET /api/v1/presets/{slug}/versions/{version}` | `presets versions get SLUG VERSION` | `--workspace-id` | config, created_at, creator_id, id, preset_id, system_prompt, updated_at, version | either | **read** | prompt, answer or file text |
| `GET /api/v1/presets/{slug}/versions` | `presets versions list SLUG` | `--offset` `--limit` `--workspace-id` | [] config, created_at, creator_id, id, preset_id, system_prompt, updated_at, version | either | **read** | prompt, answer or file text |

## private-endpoints

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `POST /api/v1/private-endpoints/{id}/activate` | `private-endpoints activate ID` | – | created_at, id, model_name, model_permaslug, model_slug, provider_name, status, declared_region, declared_zdr, max_completion_tokens | management | **write** | – |
| `POST /api/v1/private-endpoints` | `private-endpoints create` | `--idempotency-key` `--activate{}` `--base-url` `--declared-parameters` `--declared-region` `--declared-zdr` `--model-permaslug`* `--pricing{}` `--provider-slug`* `--settings{}` `--upstream-model-id`* | created_at, id, model_name, model_permaslug, model_slug, provider_name, status, declared_region, declared_zdr, max_completion_tokens | management | **write** | can send a live test request to your endpoint |
| `DELETE /api/v1/private-endpoints/{id}` | `private-endpoints delete ID` | `--draft-only` | id | management | **write** | – |
| `POST /api/v1/private-endpoints/{id}/disable` | `private-endpoints disable ID` | – | created_at, id, model_name, model_permaslug, model_slug, provider_name, status, declared_region, declared_zdr, max_completion_tokens | management | **write** | – |
| `POST /api/v1/private-endpoints/{id}/enable` | `private-endpoints enable ID` | – | created_at, id, model_name, model_permaslug, model_slug, provider_name, status, declared_region, declared_zdr, max_completion_tokens | management | **write** | – |
| `GET /api/v1/private-endpoints/{id}` | `private-endpoints get ID` | – | base_url, declared_parameters, declared_region, declared_zdr, id, max_completion_tokens, model_name, model_permaslug, model_slug, pricing, provider_name, provider_slug, settings, status, tested_parameters, upstream_model_id | management | **read** | – |
| `GET /api/v1/private-endpoints` | `private-endpoints list` | – | [] created_at, id, model_name, model_permaslug, model_slug, provider_name, status, is_owner | management | **read** | – |
| `PATCH /api/v1/private-endpoints/{id}` | `private-endpoints update ID` | `--base-url` `--declared-parameters` `--declared-region` `--declared-zdr` `--pricing{}` `--settings{}` `--upstream-model-id` | base_url, declared_parameters, declared_region, declared_zdr, id, max_completion_tokens, model_name, model_permaslug, model_slug, pricing, provider_name, provider_slug, settings, status, tested_parameters, upstream_model_id | management | **write** | – |
| `POST /api/v1/private-endpoints/{id}/validate` | `private-endpoints validate ID` | `--workspace-id`* | checks, parameters, passed | management | **write** | can send a live test request to your endpoint |

## private-providers

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `POST /api/v1/private-providers` | `private-providers create` | `--base-url` `--display-name` `--name`* `--slug` | base_url, created_at, display_name, name, slug | management | **write** | – |
| `DELETE /api/v1/private-providers/{slug}` | `private-providers delete SLUG` | – | slug | management | **write** | – |
| `GET /api/v1/private-providers/{slug}` | `private-providers get SLUG` | – | base_url, created_at, display_name, name, slug | management | **read** | – |
| `GET /api/v1/private-providers` | `private-providers list` | – | [] base_url, created_at, display_name, name, slug | management | **read** | – |
| `PATCH /api/v1/private-providers/{slug}` | `private-providers update SLUG` | `--base-url` `--display-name` | base_url, created_at, display_name, name, slug | management | **write** | – |

## providers

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `POST /api/v1/providers/{provider_slug}/abuse-reports` | `providers abuse-reports create PROVIDER-SLUG` | `--reports{}`* | results | ordinary | **write** | in the guides, not in the description |
| `GET /api/v1/providers/{provider_slug}/abuse-reports` | `providers abuse-reports list PROVIDER-SLUG` | – | – | ordinary | **read** | in the guides, not in the description |
| `POST /api/v1/providers/{provider_slug}/abuse-reports/validate` | `providers abuse-reports validate PROVIDER-SLUG` | `--reports{}`* | – | ordinary | **read** | in the guides, not in the description |
| `POST /api/v1/providers/{provider_slug}/endpoints/{endpoint_id}/capabilities/disable` | `providers endpoints disable-capabilities PROVIDER-SLUG ENDPOINT-ID` | `--capabilities`* | – | ordinary | **write** | in the guides, not in the description |
| `PATCH /api/v1/providers/{provider_slug}/endpoints/{endpoint_id}/visibility` | `providers endpoints hide PROVIDER-SLUG ENDPOINT-ID` | `--hidden`* | – | ordinary | **write** | in the guides, not in the description |
| `PATCH /api/v1/providers/{provider_slug}/endpoints/{endpoint_id}/limits` | `providers endpoints limits PROVIDER-SLUG ENDPOINT-ID` | `--limit-rpm` `--limit-rpd` `--disable-free-endpoint-limits` | – | ordinary | **write** | in the guides, not in the description |
| `GET /api/v1/providers/{provider_slug}/endpoints/{endpoint_id}/routing` | `providers endpoints routing PROVIDER-SLUG ENDPOINT-ID` | – | – | ordinary | **read** | in the guides, not in the description |
| `PATCH /api/v1/providers/{provider_slug}/endpoints/{endpoint_id}/video-input` | `providers endpoints video-input PROVIDER-SLUG ENDPOINT-ID` | `--supports-video-urls` `--supports-base64-video-input` | – | ordinary | **write** | in the guides, not in the description |
| `DELETE /api/v1/providers/{provider_slug}/invites/{invite_id}` | `providers invites delete PROVIDER-SLUG INVITE-ID` | – | – | ordinary | **write** | in the guides, not in the description |
| `GET /api/v1/providers/{provider_slug}/invites` | `providers invites list PROVIDER-SLUG` | – | [] id, email, invited_at, expires_at | ordinary | **read** | in the guides, not in the description; personal data |
| `GET /api/v1/providers` | `providers list` | – | [] datacenters, headquarters, name, privacy_policy_url, slug, status_page_url, terms_of_service_url | none | **read** | – |
| `POST /api/v1/providers/{provider_slug}/members` | `providers members add PROVIDER-SLUG` | `--email`* | – | ordinary | **write** | in the guides, not in the description |
| `GET /api/v1/providers/{provider_slug}/members` | `providers members list PROVIDER-SLUG` | – | [] id, email, role, organization, is_current_user | ordinary | **read** | in the guides, not in the description; personal data |
| `DELETE /api/v1/providers/{provider_slug}/members/{member_id}` | `providers members remove PROVIDER-SLUG MEMBER-ID` | – | – | ordinary | **write** | in the guides, not in the description |
| `GET /api/v1/providers/{provider_slug}/openapi` | `providers openapi PROVIDER-SLUG` | – | – | ordinary | **read** | in the guides, not in the description |
| `PATCH /api/v1/providers/{provider_slug}` | `providers update PROVIDER-SLUG` | `--terms-of-service-url` `--privacy-policy-url` `--status-page-url` | – | ordinary | **write** | in the guides, not in the description |

## rerank

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `POST /api/v1/rerank` | `rerank create` | `--documents{}`* `--model`* `--provider{}` `--query`* `--session-id` `--top-n` `--trace{}` `--user` | id, model, provider, results, usage or text/event-stream | ordinary | **write** | spends money |
| `GET /api/v1/rerank/models` | `rerank models list` | `--offset` `--limit` | [] alias_target, architecture, benchmarks, canonical_slug, context_length, created, default_parameters, description, endpoints, expiration_date, hugging_face_id, id, is_open_weight, knowledge_cutoff, links, name and 7 more | either | **read** | – |

## responses

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `POST /api/v1/responses` | `responses create` | `--x-openrouter-metadata` `--x-openrouter-cache` `--x-openrouter-cache-ttl` `--x-openrouter-cache-clear` `--x-openrouter-trace{}` `--x-anthropic-beta` `--access-programs{}` `--background` `--cache-control{}` `--context-management{}` `--debug{}` `--deferred-tools{}` `--frequency-penalty` `--image-config{}` `--include` `--input{}` `--instructions` `--max-output-tokens` `--max-tool-calls` `--metadata{}` `--modalities` `--model` `--models` `--parallel-tool-calls` `--plugins{}` `--presence-penalty` `--previous-response-id{}` `--prompt{}` `--prompt-cache-key` `--prompt-cache-options{}` `--provider{}` `--reasoning{}` `--route` `--safety-identifier` `--service-tier` `--session-id` `--stop{}` `--stop-server-tools-when{}` `--store` `--stream` `--temperature` `--text{}` `--tool-choice{}` `--tools{}` `--top-k` `--top-logprobs` `--top-p` `--trace{}` `--truncation` `--user` | background, completed_at, created_at, error, frequency_penalty, id, incomplete_details, instructions, max_output_tokens, max_tool_calls, metadata, model, object, output, output_text, parallel_tool_calls and 26 more or text/event-stream | ordinary | **write** | may show part of a secret; we hide it; spends money; returns a link that opens without a key; we hide it; personal data; `tools.authorization` is a secret, so the command refuses it; `tools.headers` is a secret, so the command refuses it; `tools.parameters.authorization` is a secret, so the command refuses it; `tools.parameters.headers` is a secret, so the command refuses it |

## routing

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `DELETE /api/v1/routing/provider-configs/{workspace_id}` | `routing provider-configs delete WORKSPACE-ID` | `--updated-at` | deleted, id | management | **write** | – |
| `GET /api/v1/routing/provider-configs/{workspace_id}` | `routing provider-configs get WORKSPACE-ID` | – | created_at, default, id, models, request_overrides, updated_at, workspace_id, problems, problems_truncated | management | **read** | – |
| `GET /api/v1/routing/provider-configs` | `routing provider-configs list` | – | [] created_at, default, id, models, request_overrides, updated_at, workspace_id | management | **read** | – |
| `PATCH /api/v1/routing/provider-configs/{workspace_id}` | `routing provider-configs update WORKSPACE-ID` | `--default{}` `--models{}` `--request-overrides{}` `--updated-at` | created_at, default, id, models, request_overrides, updated_at, workspace_id, problems, problems_truncated | management | **write** | – |
| `POST /api/v1/routing/shadow-rules` | `routing shadow-rules create` | `--enabled` `--sample-percent` `--source-model`* `--target-byok-key-id` `--target-endpoint-id` `--target-model` `--workspace-id`* | created_at, enabled, id, sample_percent, source_model, target_byok_key_id, target_endpoint_id, target_model, updated_at, workspace_id | management | **write** | – |
| `DELETE /api/v1/routing/shadow-rules/{id}` | `routing shadow-rules delete ID` | – | deleted | management | **write** | – |
| `GET /api/v1/routing/shadow-rules/{id}` | `routing shadow-rules get ID` | – | created_at, enabled, id, sample_percent, source_model, target_byok_key_id, target_endpoint_id, target_model, updated_at, workspace_id | management | **read** | – |
| `GET /api/v1/routing/shadow-rules` | `routing shadow-rules list` | `--workspace-id`* | [] created_at, enabled, id, sample_percent, source_model, target_byok_key_id, target_endpoint_id, target_model, updated_at, workspace_id | management | **read** | – |
| `GET /api/v1/routing/shadow-rules/targets` | `routing shadow-rules targets` | `--workspace-id`* `--model` | byok_keys, endpoints | management | **read** | – |
| `PATCH /api/v1/routing/shadow-rules/{id}` | `routing shadow-rules update ID` | `--enabled` `--sample-percent` `--source-model` `--target-byok-key-id` `--target-endpoint-id` `--target-model` `--workspace-id` | created_at, enabled, id, sample_percent, source_model, target_byok_key_id, target_endpoint_id, target_model, updated_at, workspace_id | management | **write** | – |

## scim

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `POST /api/v1/scim/group-mappings` | `scim group-mappings create` | `--role`* `--scim-group-id`* `--workspace-id`* | created_at, id, organization_id, role, scim_group_id, updated_at, workspace_id | management | **write** | – |
| `DELETE /api/v1/scim/group-mappings/{id}` | `scim group-mappings delete ID` | `--keep-members{}`* | deleted | management | **write** | – |
| `GET /api/v1/scim/group-mappings/{id}` | `scim group-mappings get ID` | – | created_at, id, organization_id, role, scim_group_id, updated_at, workspace_id | management | **read** | – |
| `GET /api/v1/scim/group-mappings` | `scim group-mappings list` | `--offset` `--limit` | [] created_at, id, organization_id, role, scim_group_id, updated_at, workspace_id | management | **read** | – |
| `PATCH /api/v1/scim/group-mappings/{id}` | `scim group-mappings update ID` | `--role`* | created_at, id, organization_id, role, scim_group_id, updated_at, workspace_id | management | **write** | – |
| `GET /api/v1/scim/groups` | `scim groups list` | `--offset` `--limit` `--display-name` `--external-id` | [] created_at, display_name, external_id, id, organization_id, updated_at | management | **read** | – |
| `POST /api/v1/scim/organization-role-mappings` | `scim organization-role-mappings create` | `--role`* `--scim-group-id`* | created_at, id, precedence, role, scim_group_display_name, scim_group_id, updated_at | management | **write** | – |
| `DELETE /api/v1/scim/organization-role-mappings/{id}` | `scim organization-role-mappings delete ID` | – | deleted | management | **write** | – |
| `GET /api/v1/scim/organization-role-mappings` | `scim organization-role-mappings list` | – | [] created_at, id, precedence, role, scim_group_display_name, scim_group_id, updated_at | management | **read** | – |
| `POST /api/v1/scim/sync-jobs` | `scim sync-jobs create` | – | created_at, deleted_groups, error_message, finished_at, id, started_at, status, synced_groups | management | **write** | – |
| `GET /api/v1/scim/sync-jobs/{id}` | `scim sync-jobs get ID` | – | created_at, deleted_groups, error_message, finished_at, id, started_at, status, synced_groups | management | **read** | – |

## skills

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `GET /api/v1/skills/{id}/bundle` | `skills bundle ID` | – | – | management | **read** | in the guides, not in the description; prompt, answer or file text |
| `POST /api/v1/skills` | `skills create` | – | – | management | **write** | in the guides, not in the description |
| `DELETE /api/v1/skills/{id}` | `skills delete ID` | – | – | management | **write** | in the guides, not in the description |
| `GET /api/v1/skills/{id}/file` | `skills file ID` | – | – | management | **read** | in the guides, not in the description; prompt, answer or file text |
| `POST /api/v1/skills/{id}/files` | `skills files create ID` | – | – | management | **write** | in the guides, not in the description |
| `GET /api/v1/skills/{id}` | `skills get ID` | – | – | management | **read** | in the guides, not in the description |
| `GET /api/v1/skills` | `skills list` | – | – | management | **read** | in the guides, not in the description |
| `GET /api/v1/skills/{id}/skill` | `skills skill ID` | – | – | management | **read** | in the guides, not in the description; prompt, answer or file text |
| `PATCH /api/v1/skills/{id}` | `skills update ID` | – | – | management | **write** | in the guides, not in the description |
| `POST /api/v1/skills/{id}/usage` | `skills usage create ID` | – | – | management | **write** | in the guides, not in the description |
| `GET /api/v1/skills/{id}/usage` | `skills usage list ID` | – | – | management | **read** | in the guides, not in the description |
| `GET /api/v1/skills/{id}/versions/{version}/bundle` | `skills versions bundle ID VERSION` | – | – | management | **read** | in the guides, not in the description; prompt, answer or file text |
| `GET /api/v1/skills/{id}/versions/{from}/diff/{to}` | `skills versions diff ID FROM TO` | – | – | management | **read** | in the guides, not in the description; prompt, answer or file text |
| `GET /api/v1/skills/{id}/versions/{version}/file` | `skills versions file ID VERSION` | – | – | management | **read** | in the guides, not in the description; prompt, answer or file text |
| `POST /api/v1/skills/{id}/versions/{version}/files` | `skills versions files create ID VERSION` | – | – | management | **write** | in the guides, not in the description |
| `GET /api/v1/skills/{id}/versions/{version}` | `skills versions get ID VERSION` | – | – | management | **read** | in the guides, not in the description |
| `GET /api/v1/skills/{id}/versions` | `skills versions list ID` | – | – | management | **read** | in the guides, not in the description |
| `GET /api/v1/skills/{id}/versions/{version}/skill` | `skills versions skill ID VERSION` | – | – | management | **read** | in the guides, not in the description; prompt, answer or file text |
| `POST /api/v1/skills/{id}/versions/{version}/usage` | `skills versions usage create ID VERSION` | – | – | management | **write** | in the guides, not in the description |

## systemone

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `POST /api/v1/systemone` | `systemone create` | `--assets{}` `--model`* `--provider{}` `--questions{}`* `--session-id` `--state{}`* `--trace{}` `--user` | annotations, answers, id, model, provider, usage | ordinary | **write** | spends money |

## tools

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `GET /api/v1/tools/{name}` | `tools get NAME` | – | aliases, default_engine, docs_url, engines, fallback_engine, id, input_schema, name, native_support, output_schema, parameters_schema, status, summary, supported_api_formats, tool_description | either | **read** | – |
| `GET /api/v1/tools` | `tools list` | `--offset` `--limit` `--api-format` | [] aliases, default_engine, docs_url, engines, fallback_engine, id, input_schema, name, native_support, output_schema, parameters_schema, status, summary, supported_api_formats, tool_description | either | **read** | – |

## vault

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `GET /api/v1/vault/interns/{internId}/connections` | `vault interns connections list INTERN-ID` | – | [] key | ordinary | **read** | personal data |
| `GET /api/v1/vault/interns/{internId}/effective-secrets` | `vault interns effective-secrets list INTERN-ID` | `--limit` `--offset` | [] created_at, fingerprint, hosts, name, scope | ordinary | **read** | – |
| `POST /api/v1/vault/interns/{internId}/secrets/copy` | `vault interns secrets copy INTERN-ID` | `--names`* | [] created_at, fingerprint, hosts, name | ordinary | **write** | – |
| `DELETE /api/v1/vault/interns/{internId}/secrets/{name}` | `vault interns secrets delete INTERN-ID NAME` | – | – | ordinary | **write** | – |
| `GET /api/v1/vault/interns/{internId}/secrets` | `vault interns secrets list INTERN-ID` | `--limit` `--offset` | [] created_at, fingerprint, hosts, name | ordinary | **read** | – |
| `PUT /api/v1/vault/interns/{internId}/secrets/{name}` | `vault interns secrets set INTERN-ID NAME` | `--hosts`* `--value`* | created_at, fingerprint, hosts, name | ordinary | **write** | `value` is a secret, so the command refuses it |
| `DELETE /api/v1/vault/secrets/{name}` | `vault secrets delete NAME` | – | – | ordinary | **write** | – |
| `GET /api/v1/vault/secrets` | `vault secrets list` | `--limit` `--offset` | [] created_at, fingerprint, hosts, name | ordinary | **read** | – |
| `PUT /api/v1/vault/secrets/{name}` | `vault secrets set NAME` | `--hosts`* `--value`* | created_at, fingerprint, hosts, name | ordinary | **write** | `value` is a secret, so the command refuses it |

## videos

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `GET /api/v1/videos/{jobId}/content` | `videos content JOB-ID` | `--index` `--range` | video/mp4 | either | **read** | prompt, answer or file text |
| `POST /api/v1/videos` | `videos create` | `--idempotency-key` `--aspect-ratio` `--callback-url` `--creativity` `--duration` `--frame-images{}` `--generate-audio` `--input-references{}` `--model`* `--previous-job-id` `--prompt` `--provider{}` `--quality` `--resolution` `--seed` `--session-id` `--size` `--task` `--trace{}` `--upscale-factor` `--user` | error, expires_at, generation_id, id, polling_url, progress, status, status_detail, unsigned_urls, urls, usage | ordinary | **write** | spends money; returns a link that opens without a key; we hide it |
| `GET /api/v1/videos/{jobId}` | `videos get JOB-ID` | – | error, expires_at, generation_id, id, polling_url, progress, status, status_detail, unsigned_urls, urls, usage | either | **read** | returns a link that opens without a key; we hide it |
| `GET /api/v1/videos/models` | `videos models list` | – | [] allowed_passthrough_parameters, canonical_slug, created, creativity, default_resolution, description, generate_audio, hugging_face_id, id, input_modalities, name, output_modalities, pricing_skus, required_input_modalities, seed, supported_aspect_ratios and 7 more | either | **read** | – |

## workspaces

| Method and path | Command | Flags | Returns | Key | | Notes |
|---|---|---|---|---|---|---|
| `DELETE /api/v1/workspaces/{workspace_ref}/budgets/{interval}` | `workspaces budgets delete WORKSPACE-REF INTERVAL` | – | deleted | management | **write** | – |
| `GET /api/v1/workspaces/{workspace_ref}/budgets/{interval}` | `workspaces budgets get WORKSPACE-REF INTERVAL` | – | created_at, id, limit_usd, reset_interval, updated_at, workspace_id, include_byok_in_budgets | management | **read** | – |
| `GET /api/v1/workspaces/{workspace_ref}/budgets` | `workspaces budgets list WORKSPACE-REF` Also `budgets` | – | [] created_at, id, limit_usd, reset_interval, updated_at, workspace_id | management | **read** | – |
| `PUT /api/v1/workspaces/{workspace_ref}/budgets/{interval}` | `workspaces budgets set WORKSPACE-REF INTERVAL` | `--include-byok-in-budgets` `--limit-usd`* | created_at, id, limit_usd, reset_interval, updated_at, workspace_id, include_byok_in_budgets | management | **write** | – |
| `POST /api/v1/workspaces` | `workspaces create` | `--default-image-model` `--default-provider-sort` `--default-text-model` `--description` `--disabled-server-tools` `--io-logging-api-key-ids{}` `--io-logging-sampling-rate` `--is-data-discount-logging-enabled` `--is-observability-broadcast-enabled` `--is-observability-io-logging-enabled` `--name`* `--slug`* | api_key_tag_policy, created_at, created_by, default_guardrail_id, default_image_model, default_provider_sort, default_text_model, description, disabled_server_tools, id, include_byok_in_budgets, io_logging_api_key_ids, io_logging_sampling_rate, is_data_discount_logging_enabled, is_observability_broadcast_enabled, is_observability_io_logging_enabled and 4 more | management | **write** | personal data |
| `DELETE /api/v1/workspaces/{id}` | `workspaces delete ID` | `--confirm-default-workspace-deletion` | deleted | management | **write** | – |
| `GET /api/v1/workspaces/{id}` | `workspaces get ID` | – | api_key_tag_policy, created_at, created_by, default_guardrail_id, default_image_model, default_provider_sort, default_text_model, description, disabled_server_tools, id, include_byok_in_budgets, io_logging_api_key_ids, io_logging_sampling_rate, is_data_discount_logging_enabled, is_observability_broadcast_enabled, is_observability_io_logging_enabled and 4 more | management | **read** | personal data |
| `GET /api/v1/workspaces` | `workspaces list` | `--offset` `--limit` | [] api_key_tag_policy, created_at, created_by, default_guardrail_id, default_image_model, default_provider_sort, default_text_model, description, disabled_server_tools, id, include_byok_in_budgets, io_logging_api_key_ids, io_logging_sampling_rate, is_data_discount_logging_enabled, is_observability_broadcast_enabled, is_observability_io_logging_enabled and 4 more | management | **read** | personal data |
| `POST /api/v1/workspaces/{id}/members/add` | `workspaces members add ID` | `--user-ids`* | [] created_at, id, role, user_id, workspace_id | management | **write** | personal data |
| `GET /api/v1/workspaces/{id}/members` | `workspaces members list ID` | `--offset` `--limit` | [] created_at, id, role, user_id, workspace_id | management | **read** | personal data |
| `POST /api/v1/workspaces/{id}/members/remove` | `workspaces members remove ID` | `--user-ids`* | removed_count | management | **write** | – |
| `PATCH /api/v1/workspaces/{id}` | `workspaces update ID` | `--api-key-tag-policy{}` `--default-image-model` `--default-provider-sort` `--default-text-model` `--description` `--disabled-server-tools` `--io-logging-api-key-ids{}` `--io-logging-sampling-rate` `--is-data-discount-logging-enabled` `--is-observability-broadcast-enabled` `--is-observability-io-logging-enabled` `--name` `--shadow-api-key-hash` `--slug` | api_key_tag_policy, created_at, created_by, default_guardrail_id, default_image_model, default_provider_sort, default_text_model, description, disabled_server_tools, id, include_byok_in_budgets, io_logging_api_key_ids, io_logging_sampling_rate, is_data_discount_logging_enabled, is_observability_broadcast_enabled, is_observability_io_logging_enabled and 4 more | management | **write** | personal data |
