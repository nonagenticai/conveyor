import { execFileSync } from "node:child_process";

import type { APIRequestContext } from "./fixture";
import { authFor, isDevAuth } from "./helpers";

/** The e2e database CI publishes; override for a differently-ported dev stack. */
const PG_URL =
  process.env.E2E_PG_URL ?? "postgres://postgres:postgres@127.0.0.1:55432/conveyor_e2e";

/** The external provider double `e2e/model-stub.mjs` (its default loopback port). */
export const MODEL_STUB_URL = process.env.E2E_MODEL_STUB_URL ?? "http://127.0.0.1:8940";

/** The external Laya provider double `e2e/laya-stub.mjs` (its default loopback port). */
export const LAYA_STUB_URL = process.env.E2E_LAYA_STUB_URL ?? "http://127.0.0.1:8941";

/** One canonical v2 service registration and its sealed token to seed in the e2e database. */
export type ServiceEndpointFixture = {
  service: string;
  destinationUrl: string;
  provider: string;
  apiFormat: string;
  model: string;
  token: string;
};

/** The model-stub `llm_medium` row the copilot and eval specs resolve through the registry. */
export const LLM_MEDIUM_FIXTURE: ServiceEndpointFixture = {
  service: "llm_medium",
  destinationUrl: MODEL_STUB_URL,
  provider: "inference_router",
  apiFormat: "inference_router",
  // The provider double's answer names this model, and the eval fixtures declare it.
  model: "stub-model",
  token: "e2e-inference-token",
};

/** The laya-stub `decision_model` row the work-package close chain resolves through the registry. */
export const DECISION_MODEL_FIXTURE: ServiceEndpointFixture = {
  service: "decision_model",
  destinationUrl: LAYA_STUB_URL,
  provider: "systemone",
  apiFormat: "systemone_jev",
  model: "jev-latest",
  token: "e2e-laya-token",
};

const seeded = new Set<string>();

function psql(sql: string): string {
  return execFileSync("psql", [PG_URL, "-q", "-v", "ON_ERROR_STOP=1", "-tAc", sql], {
    encoding: "utf8",
    stdio: "pipe",
  }).trim();
}

function safeToken(value: string, what: string): string {
  if (!/^[A-Za-z0-9._/-]+$/.test(value)) {
    throw new Error(`seedServiceEndpoint: bad ${what} ${JSON.stringify(value)}`);
  }
  return value;
}

/**
 * Seed one canonical `tenant_service_endpoint` row and its sealed `<service>.token` into the
 * disposable e2e database for the named tenants, so the suite's model calls resolve through the
 * BYO service registry instead of a deployment environment default.
 *
 * The production `service_endpoint.set` write guard refuses an HTTP/loopback destination, while
 * the provider doubles speak HTTP on loopback; this fixture seam writes the same ordinary row
 * directly, and the server admits the loopback stub only under the web suite's
 * CONVEYOR_PROBE_ALLOW_LOOPBACK=1 hatch in the debug build. The token is sealed through the real
 * `secrets.create` action. Idempotent: a re-seed updates the row and skips an existing token.
 */
export async function seedServiceEndpoint(
  request: APIRequestContext,
  login: string,
  tenantSlugs: string[],
  fixture: ServiceEndpointFixture,
): Promise<void> {
  if (!isDevAuth()) return;
  if (!/^https?:\/\/[A-Za-z0-9._:-]+$/.test(fixture.destinationUrl)) {
    throw new Error(`seedServiceEndpoint: bad destination URL ${fixture.destinationUrl}`);
  }
  const service = safeToken(fixture.service, "service");
  const provider = safeToken(fixture.provider, "provider");
  const apiFormat = safeToken(fixture.apiFormat, "api_format");
  const model = safeToken(fixture.model, "model");
  for (const slug of tenantSlugs) {
    const cacheKey = `${slug}:${service}`;
    if (seeded.has(cacheKey)) continue;
    safeToken(slug, "tenant slug");
    const tenantId = psql(`SELECT id FROM tenant WHERE slug = '${slug}'`);
    if (!/^[0-9a-f-]{36}$/.test(tenantId)) {
      throw new Error(`seedServiceEndpoint: tenant ${slug} not found (got ${tenantId})`);
    }
    const sql = `
      INSERT INTO tenant_service_endpoint
        (tenant_id, service, destination_url, provider, api_format, model, settings)
      VALUES ('${tenantId}', '${service}', '${fixture.destinationUrl}',
              '${provider}', '${apiFormat}', '${model}', '{}'::jsonb)
      ON CONFLICT (tenant_id, service) DO UPDATE
        SET destination_url = EXCLUDED.destination_url,
            provider = EXCLUDED.provider,
            api_format = EXCLUDED.api_format,
            model = EXCLUDED.model,
            settings = EXCLUDED.settings,
            updated_at = now()`;
    psql(sql);
    const headers = { ...authFor(login), "x-active-tenant": tenantId };
    const invoke = async <T>(name: string, input: unknown): Promise<T> => {
      const response = await request.post(`/api/actions/${name}/invocations`, {
        headers,
        data: { input },
      });
      if (!response.ok()) {
        throw new Error(
          `${name} (tenant ${slug}): ${response.status()} ${await response.text()}`,
        );
      }
      return ((await response.json()) as { output: T }).output;
    };
    const view = await invoke<{ token_present: boolean }>("service_endpoint.get", { service });
    if (!view.token_present) {
      await invoke("secrets.create", { name: `${service}.token`, value: fixture.token });
    }
    seeded.add(cacheKey);
  }
}
