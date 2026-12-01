# PI documents carry the tranche unit

The tr7 blocker was a PI document composed without `unit`, which renders as `unit: null` and reds
`pi_plan` and `pi_objectives` for the member. This lane measured it directly:

```
compose plan          -> {"id":"01a22320-52ca-7043-a528-2b33434dd03d","category":"pi-plan","unit":"tranche-13"}
compose objectives    -> {"id":"01a22320-5382-7505-a6ef-ccf61929c0be","category":"pi-objectives","unit":"tranche-13"}
```

The fresh snapshot's `docs/outputs.js` carries both rows with `unit: tranche-13` and
`project_key: P0`; the readiness assertion selects them by that pair and prints
`tranche-13 readiness: ok`.
