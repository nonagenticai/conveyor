---
document_id: "01a27594-cd31-72d0-a74e-a21c8ebe43e3"
version: 1
title: "Inspect and Adapt — PLATFORM (retrospective, 2026-11-26)"
project: "PLATFORM"
unit: ""
category: "inspect-adapt"
published_at: "2026-12-14T17:45:02.171340+00:00"
---

# Inspect and Adapt — PLATFORM

## What went well

The platform's paths held through the rework: the hosted preflight gave a compile verdict at
every pushed head, the registry served the images, the Postgres primary and its standby answered,
and the record's own artifacts could be authored from the live rows. The rework's factory resumed
across four blocked attempts without duplicating a single row.

## What did not

Three defects surfaced only by running: the governed-asset vocabulary lagged the database CHECK
by ten kinds and made the first list a 500; the plan's work packages predated the card
requirement and their update was refused; and two pre-existing change rows carried no approved
gate, so the WBS guard refused them. Each is now a fix with a test or a constraint behind it.

## Lessons

The durable lesson is that the record's vocabulary and its database must be one list, and that a
guard which reads an approval link needs the action that creates it to write that link. Both are
recorded as programme lessons and one is a kata candidate; the kata is the mechanism that keeps a
future session from rediscovering them.

## Actions

The three defects are fixed on the lane, each with its own evidence. The platform's remaining
actions are the restore drill, the standby promotion and the shared-workflow consumption, all
recorded in the gap matrix and the register with owners and review dates.

## Kata candidates

`L-PLATFORM-1` is the kata candidate: keep the domain enum identical to the database CHECK, and
make a list action that parses every stored row the test that proves it. The signature is
`enum-mirrors-check`; the lesson is evidenced by the #526 issue, the PLATFORM receipt and the
factory's change.
