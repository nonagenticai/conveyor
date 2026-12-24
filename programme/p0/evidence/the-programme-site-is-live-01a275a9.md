---
document_id: "01a275a9-ae73-7786-82ff-b68251c1d13e"
version: 1
title: "The programme site is live"
project: "P0"
unit: ""
category: "evidence"
published_at: "2026-12-14T17:49:57.688067+00:00"
---

# The programme site is live

## Claim

The programme site is live. This output is the first published through the app itself: it was
composed on P0 through the operator CLI, stored in Postgres, and marked publishable by the run that
created it, so the claim rests on the application's own publish path rather than on a hand-placed
file.

## Evidence

The evidence is the published output and the live design site that serves it. The design site now
reads the programme and its published outputs from the database: `snapshot.js`, `outputs.js` and
every output page are live routes, not files copied by a publish.

## Verification

The output was composed on P0 through the operator CLI, stored in Postgres, and marked publishable
by the run that created it. On the design site, `snapshot.js`, `outputs.js` and every output page
are read from the database as live routes, which confirms that the site is driven by the published
record rather than by files copied at publish time.

## Links

The live routes named by this record are `snapshot.js`, `outputs.js` and the output page published
on the design site; these are the surfaces that read the programme and its published outputs from
the database.

## Gap

No gap is recorded in this body. The record states that the design site reads the programme and
its published outputs from the database, with `snapshot.js`, `outputs.js` and every output page
served as live routes; nothing in the live text names a missing surface or an unpublished output.
