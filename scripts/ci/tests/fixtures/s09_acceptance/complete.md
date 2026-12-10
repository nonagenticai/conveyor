# S09 acceptance receipt — conveyor-e2e against acceptance/programme/S09.toml (fixture, complete)

## Revision

Revision: 4a429c6c51d0e9b7a3f2c8d1e0b6a5f4c3d2e1b0

## Properties

| property | evidence | result |
|---|---|---|
| a | 1 MiB round-trip whose sha256 equals content_hash; object key gone after delete | PASS |
| b | 10 MiB upload refused 413 | PASS |
| c | secrets never returning plaintext | PASS |
| d | workers page rendering live rows | PASS |
| e | every report number equal to its SQL count | PASS |
| f | timeout_ms on every external | PASS |
| g | billing with no write action and no metering event | PASS |

## MinIO

Endpoint: minio.example.com:9000 (deployed)
Credentials: bucket user and secret provisioned from SOPS secret `conveyor-minio`; no plaintext recorded
Bucket policy: private read/write for the conveyor service account only; anonymous access denied

## Linked issues

The nine linked closed issues, re-verified:

| issue | result |
|---|---|
| #1801 | re-verified |
| #1802 | re-verified |
| #1803 | re-verified |
| #1804 | re-verified |
| #1805 | re-verified |
| #1806 | re-verified |
| #1807 | re-verified |
| #1808 | re-verified |
| #1809 | re-verified |
