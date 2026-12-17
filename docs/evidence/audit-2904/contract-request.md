# T4 delivery contract — re-issue request (issue #2904)

`architecture.reviews_record` refuses a second compliance review on the same
(project_id, contract_id) (`409 the compliance review: this delivery contract already records its
one level`), so the live delivery contract's Phase-G review cannot be edited in place. The
governed repair is to supersede the live retrospective delivery contract
`01a23ac8-acc3-794f-b18a-bc34fc57e874` with a re-issued one and record its Phase-G review under
the published re-authored standing delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`.

This act (`architecture.contracts_request`) requests the re-issued `delivery_contract` for T4,
phase `f`, superseding `01a23ac8-acc3-794f-b18a-bc34fc57e874`, requested as `georgiedekker`
(`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`). It enacts `architecture.reviews_record`.
