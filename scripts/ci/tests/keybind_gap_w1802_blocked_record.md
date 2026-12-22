<!--
Offline fixture for scripts/ci/tests/keybind_gap_content-estate.sh (W1802.P3.3).

Excerpt of the closed GitHub issue #1802 body, captured 2026-12-22 with
`gh issue view 1802 --json body`. The quoted lines are verbatim from the issue's Definition of
done, Change record and Deployment prerequisite sections.
-->

| W1802.P3.3 | `youtube_publish::a_missing_channel_is_a_typed_refusal` (422 `youtube_not_configured`, nothing enqueued); the live leg remains **blocked** — no owner channel/OAuth client consented | `crates/actions/tests/youtube_publish.rs::a_missing_channel_is_a_typed_refusal` |

- **Why:** the live YouTube leg (P3.3) was recorded blocked for want of a consented channel. The
  owner directed the grant to be recovered from the w2v estate: the platform-channel OAuth trio
  (`YOUTUBE_OAUTH_CLIENT_ID` / `CLIENT_SECRET` / `REFRESH_TOKEN`) is alive in the current SOPS
  secret mounted by `media-discovery`. `youtube.connect` accepts only a fresh consent `code`, so
  the grant cannot be moved through the existing actions.

- The live YouTube leg needs the owner's channel and an OAuth client consented with the upload
  scope; without it, P3.3 records the exact blocked state.

| W1802.P3.3 | `youtube_publish::a_missing_channel_is_a_typed_refusal` | ok; live leg blocked (no channel) | `7e686cf332` |
