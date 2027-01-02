# inference-router: catalog hot reload and capability scheduling

`apps/inference-router` polls its providers file (`INFERENCE_ROUTER_PROVIDERS_CONFIG_PATH`, the
whole-directory ConfigMap mount) every `INFERENCE_ROUTER_CATALOG_RELOAD_SECONDS` (default 10;
`0` disables reload). A changed file that parses and validates becomes the next generation; an
invalid file, missing credential or unbuildable provider is rejected and the active generation is
kept. In-flight requests finish on the snapshot they started with. The admin catalogue response
carries the active `routing` block: generation, provider capacity/health, capabilities, breaker
states and the last reload rejection.

## Capabilities and routing aliases

A provider may declare optional `capabilities` (`context_window`, `max_output_tokens`,
`input_modalities`, `output_modalities`, `supports_tools`, `family`, `quality_tier`, `speed_tps`,
`quantization`, `accelerator`, `vram_gb`, `loaded_adapters`). Absent capabilities mean unknown and
never exclude a provider, so an existing catalog keeps its behaviour. Malformed capability blocks
or unknown keys reject the reload.

Implicit-chain requests (`default_chain`) are filtered only when a declared capability contradicts
the request (tools, context/output budget, input/output modality). Candidates are ordered by
scheduler breaker state, free slots, quality preference and declared speed, with `default_chain`
order as the final tiebreak. Pinned `X-Provider`, provider-alias auto-pin and tenant-policy hops
are unchanged.

A catalog-level `routing_aliases` map defines logical names (for example `auto`) resolved through
the scheduler over all enabled providers instead of auto-pinning:
`quality_tier`, `requires_tools`, `input_modalities`, `output_modalities`, `min_context`.

## Admission semantics

`max_concurrent` is a per-process semaphore. With N replicas the fleet ceiling is N x
`max_concurrent`; the scheduler's free-slot read is a per-pod snapshot, not a global reservation.
Size `max_concurrent` against the backend's real concurrency limit divided by replica count.
There is no cross-replica limiter.

## Breakers and thresholds

- `INFERENCE_ROUTER_SCHEDULER_BREAKER_THRESHOLD` (default 3, `0` disables) and
  `INFERENCE_ROUTER_SCHEDULER_BREAKER_COOLDOWN_SECONDS` (default 30) control the scheduling
  breaker. Only scheduler-routed chain attempts update it.
- `INFERENCE_ROUTER_BUDGET_GATE_BREAKER_THRESHOLD` (default 5, `0` disables) and
  `INFERENCE_ROUTER_BUDGET_GATE_BREAKER_COOLDOWN_SECONDS` (default 30) skip the billing reserve
  (`circuit_open`, allowed) after consecutive infrastructure failures. Explicit billing verdicts
  never open the breaker.
- A priced provider that no paid tier names is commercial. It serves only a request that names it
  (`X-Provider`, its model or alias, or a platform policy hop) from a licence with a paid
  entitlement, else 403 `provider_requires_paid_entitlement`. The default chain and routing-alias
  pools skip it for every caller, entitled or not, so listing it in `default_chain` has no effect.
  With `INFERENCE_ROUTER_PAID_ADDON_REQUIRED` it spends the paid-only add-on like a paid tier. A
  provider with a key but no price is not commercial.
- `INFERENCE_ROUTER_PAID_ADDON_REQUIRED` (default `false`) makes `large` and `extra-large` need the
  licence's active paid-only add-on. Turn it on only after billing knows the `paid_only` budget
  scope and licences report `addons`. It grants nothing: a licence without the tier's entitlement
  is refused in both states. Any value but `true` or `false` (in any case), also an empty one,
  stops the boot.
  - `false`: a paid call spends the shared budget.
  - `true`: a paid call reserves with `scope: paid_only` and its `license_id`, and its cost event
    carries `budget_scope: paid_only`. There is no fallback to the shared budget. Only an allowed
    reservation lets the call through, in every gate mode. Anything else is a 429 whose `reason`
    says why: `no_active_budget` (also when billing does not confirm the scope), `over_budget`,
    `tenant_archived`, or a billing fault such as `timeout`, `bad_status` or `circuit_open`. With
    `INFERENCE_ROUTER_BUDGET_GATE_MODE=off` nothing is reserved, so every paid call is refused
    (`disabled`). A 4xx on a paid reserve does not count towards the breaker. The add-on belongs to
    the licence's own tenant: a paid call whose `X-Effective-Tenant-Id` names anyone else, vouched
    or not, is a `no_active_budget`. A paid attempt whose provider had the request and reported no usage
    is settled at an estimate (four characters a token: the prompt plus what was generated) with
    `usage_extra.estimated: 1`. That covers a caller that left, an answer without figures, a
    timeout, an unreadable or empty answer, a 5xx (a gateway can send one after the model worked),
    an HTTP 408, and a connection that broke, before the first chunk of a stream or after it. A paid
    call books at most one estimate: the first chargeable attempt with no reported usage books it,
    and later attempts of the same call book 0 tokens with the same reservation. A served attempt
    still books its actual usage on top of an already-booked estimate. Zero is booked only when it
    is certain that nothing ran: any
    other 4xx, a refused connection, a call that never left the queue for a provider slot, and an
    overloaded provider.
  - A provider is overloaded when its protocol says so: status 529, the error type
    `overloaded_error` (Anthropic) or the error code `server_is_overloaded` (OpenAI), as an answer
    or as an error event in a stream that has produced no output yet. Such an attempt is booked at
    0 tokens with its reservation, and the ledger row of the paid call says status 529 only when
    nothing of the call was charged; a fallback that already booked an estimate keeps the caller's
    status. A bare 502 or 503 is not such a signal, also when its message says "overloaded": it
    stays at the estimate. DeepSeek documents only a bare 503 for an overload, so its overloads
    are charged at the estimate. After output, what is known is booked; an Anthropic
    `content_block_start` — also for a thinking or empty text block — already counts as begun, so
    the prompt estimate is booked, never less.
  - A licence has at most 16 paid calls open on a replica. The next one is refused with a 429
    `too_many_paid_calls` and a `Retry-After` of at most 60 seconds, before billing or a provider is
    asked; `/v1/messages` keeps both headers. The metrics count it as `paid_limit`, not as `budget`.
    Up to 16 in-flight calls per licence per replica may together pass the add-on limit, because a
    reserve holds the prompt only (accepted as is).
  - A paid non-streaming call runs on after its caller left, to book the provider's figures, and
    keeps its place until then. It makes no further attempt.
  - All provider attempts of a paid call together end 580 seconds after its reserve, whatever the
    provider's own timeout is, and a later hop gets only what is left. The caller gets a 504
    `paid_call_out_of_time` or an error frame. An attempt that this limit ends does not count
    towards the provider's breaker. As a last resort the call itself is cut short at 590
    seconds. What is known by then is booked: the prompt, every attempt that had ended, and the
    part of a stream that arrived. A call cut by that limit before any answer books the prompt
    only (accepted: it stays as is). Nothing of an unfinished non-streaming answer is known.
  - A paid call that ends before its answer has one ledger row: status 499 when its caller left, 503
    when the router stopped and 504 when it ran out of time. An attempt that was cut short counts
    as `aborted`, one that reached its own time limit as `error`. Once a stream's head went out its
    row says `client_disconnect` when the router cut it.
  - A paid reserve asks billing for a 600 second hold, the longest billing accepts, whatever
    `INFERENCE_ROUTER_BUDGET_GATE_RESERVE_TTL_SECONDS` says. No paid call outlives it. A call
    that ends before any provider is tried sends one event of 0 tokens that names its reservation,
    so that a billing service that releases on it frees the hold at once; another lets it lapse.
    `usage_extra.hold_release: 1` marks it: it is not a request. Billing stores the mark but does
    not read it yet. A call that the router stopped before a
    provider was tried has a ledger row and keeps counting as a request.
    When billing's own answer never arrived, the router knows no reservation and the hold lapses.
  - At shutdown, paid calls whose caller left are ended and booked when the last connection closes.
    Paid calls with a waiting caller get `INFERENCE_ROUTER_PAID_SHUTDOWN_DRAIN_SECONDS` (default
    840), then they are ended and booked and the caller gets a 503 or an error frame. The router does
    not start with 0 or with more than 840: that is the deployment's `terminationGracePeriodSeconds`
    of 900 less a minute to book the calls. Keep the grace period at least 60 seconds above the
    setting: a process that is killed earlier books nothing.
- `INFERENCE_ROUTER_LAYA_MIN_TOP_PROBABILITY` and `INFERENCE_ROUTER_LAYA_MIN_MARGIN` (default 0)
  make the shadow classifier record an abstain (metric plus `abstain_*` in the shadow row's error
  field) instead of a level. Routing never reads Laya.
