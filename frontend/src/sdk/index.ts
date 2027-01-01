// <app> - SDK: the typed API client (PLAYBOOK_FRONTEND §3).
//
// The SDK is the only thing that talks to the backend. Its namespace mirrors
// the URL playbook: sdk.app.funnels.leads maps 1:1 to
// /api/v1/app/funnels/leads, and sdk.auth.login maps to /api/v1/auth/login.
// It receives its platform ports (transport, token store) at construction, so
// it imports core only and never React.
//
// Every call returns Result<T, SdkError> rather than throwing; the error half
// is the typed envelope of PLAYBOOK_FRONTEND §3.4. Every 2xx body is validated
// by a hand-rolled parser and a malformed shape surfaces as `{ kind: "contract" }`
// instead of a blind `as T` cast.

import { type TokenStore, type Transport, type TransportInit, type TransportResponse } from "../core/ports";
import { err, ok, type Result } from "../core/result";
import {
  asLeadId,
  type Lead,
  type LeadId,
  type LeadSummary,
  type SdkError,
  type Stage,
} from "../core/types";

export interface SdkConfig {
  readonly baseUrl: string;
  readonly transport: Transport;
  readonly tokenStore: TokenStore;
}

/** A page of results plus the metadata the pagination bar renders. */
export interface PaginatedResult<T> {
  readonly items: T[];
  readonly page: number;
  readonly pageSize: number;
  readonly totalItems: number | null;
  readonly nextCursor: string | null;
  readonly hasMore: boolean;
}

export interface ListLeadsQuery {
  readonly page?: number;
  readonly pageSize?: number;
  readonly q?: string;
  readonly stage?: Stage | null;
}

export interface LoginInput {
  readonly email: string;
  readonly password: string;
}

export interface LoginResult {
  readonly accessToken: string;
}

export interface AppSdk {
  readonly auth: {
    login(input: LoginInput): Promise<Result<LoginResult, SdkError>>;
  };
  readonly app: {
    readonly funnels: {
      readonly leads: {
        list(query?: ListLeadsQuery): Promise<Result<PaginatedResult<LeadSummary>, SdkError>>;
        get(id: LeadId, opts?: { readonly signal?: AbortSignal }): Promise<Result<Lead, SdkError>>;
        update(
          id: LeadId,
          input: { readonly stage: Stage },
          opts?: { readonly signal?: AbortSignal },
        ): Promise<Result<Lead, SdkError>>;
      };
    };
  };
}

// ── hand-rolled response parsers ────────────────────────────────────────────
// Each returns null on a malformed shape; the request wrapper maps null to
// `{ kind: "contract" }`. No Zod here: three small guards give the same
// guarantee without a dependency.

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function isString(value: unknown): value is string {
  return typeof value === "string";
}

function isStage(value: unknown): value is Stage {
  return (
    value === "new" ||
    value === "contacted" ||
    value === "qualified" ||
    value === "won" ||
    value === "lost"
  );
}

function parseLeadSummary(body: unknown): LeadSummary | null {
  if (!isRecord(body)) return null;
  const { id, name, email, stage } = body;
  if (!isString(id) || !isString(name) || !isString(email) || !isStage(stage)) return null;
  return { id: asLeadId(id), name, email, stage };
}

function parseLead(body: unknown): Lead | null {
  if (!isRecord(body)) return null;
  const { id, name, email, stage, campaignId, createdAt } = body;
  if (
    !isString(id) ||
    !isString(name) ||
    !isString(email) ||
    !isStage(stage) ||
    !isString(campaignId) ||
    !isString(createdAt)
  ) {
    return null;
  }
  return { id: asLeadId(id), name, email, stage, campaignId, createdAt };
}

function parsePaginatedResult(body: unknown): PaginatedResult<LeadSummary> | null {
  if (!isRecord(body)) return null;
  const { items, page, pageSize, totalItems, hasMore } = body;
  if (!Array.isArray(items)) return null;
  if (typeof page !== "number" || typeof pageSize !== "number") return null;
  if (totalItems !== null && typeof totalItems !== "number") return null;
  if (typeof hasMore !== "boolean") return null;

  const parsed: LeadSummary[] = [];
  for (const item of items) {
    const summary = parseLeadSummary(item);
    if (summary === null) return null;
    parsed.push(summary);
  }
  const nextCursor = isString(body.nextCursor) ? body.nextCursor : null;
  return { items: parsed, page, pageSize, totalItems: totalItems ?? null, nextCursor, hasMore };
}

function parseLoginResult(body: unknown): LoginResult | null {
  if (!isRecord(body)) return null;
  const { accessToken } = body;
  if (!isString(accessToken)) return null;
  return { accessToken };
}

/** The canonical envelope is `{error:{...}}`; tolerate a flat body for
 *  older backends while the fleet migrates. */
function errorPayload(body: unknown): Record<string, unknown> | undefined {
  if (typeof body !== "object" || body === null) return undefined;
  const record = body as Record<string, unknown>;
  const nested = record["error"];
  return typeof nested === "object" && nested !== null
    ? (nested as Record<string, unknown>)
    : record;
}

function readString(body: unknown, key: string): string | undefined {
  const value = errorPayload(body)?.[key];
  if (typeof value === "string") return value;
  return undefined;
}

function readFields(body: unknown): Record<string, string> {
  const fields = errorPayload(body)?.["fields"];
  if (typeof fields !== "object" || fields === null) return {};
  const entries: [string, string][] = [];
  for (const [key, value] of Object.entries(fields as Record<string, unknown>)) {
    if (typeof value === "string") entries.push([key, value]);
  }
  return Object.fromEntries(entries);
}

/** Maps the backend status + error envelope into the typed SdkError. */
function toSdkError(status: number, body: unknown): SdkError {
  switch (status) {
    case 400:
    case 422:
      return { kind: "validation", fields: readFields(body) };
    case 401:
      return { kind: "unauthenticated" };
    case 403: {
      const requiredPermission = readString(body, "requiredPermission");
      return requiredPermission === undefined
        ? { kind: "forbidden" }
        : { kind: "forbidden", requiredPermission };
    }
    case 404:
      return { kind: "not-found" };
    case 409:
      return { kind: "conflict" };
    case 429:
      return { kind: "rate-limited" };
  }
  return { kind: "server" };
}

export function createSdk(config: SdkConfig): AppSdk {
  async function request<T>(
    path: string,
    parse: (body: unknown) => T | null,
    init?: { method?: string; body?: unknown; signal?: AbortSignal },
  ): Promise<Result<T, SdkError>> {
    const token = await config.tokenStore.getAccessToken();
    const headers: Record<string, string> = {};
    if (token !== null) headers["authorization"] = `Bearer ${token}`;

    const transportInit: TransportInit = {
      ...(init?.method !== undefined ? { method: init.method } : {}),
      ...(init?.body !== undefined ? { body: init.body } : {}),
      ...(init?.signal !== undefined ? { signal: init.signal } : {}),
      headers,
    };

    let response: TransportResponse;
    try {
      response = await config.transport.request(`${config.baseUrl}${path}`, transportInit);
    } catch {
      return err<T, SdkError>({ kind: "network" });
    }

    if (response.status >= 200 && response.status < 300) {
      const parsed = parse(response.body);
      return parsed === null ? err<T, SdkError>({ kind: "contract" }) : ok<T, SdkError>(parsed);
    }
    return err<T, SdkError>(toSdkError(response.status, response.body));
  }

  const leadsPath = (id: LeadId): string =>
    `/api/v1/app/funnels/leads/${encodeURIComponent(id)}`;

  const login = (input: LoginInput): Promise<Result<LoginResult, SdkError>> =>
    request<LoginResult>("/api/v1/auth/login", parseLoginResult, { method: "POST", body: input });

  const list = (query?: ListLeadsQuery): Promise<Result<PaginatedResult<LeadSummary>, SdkError>> => {
    const params = new URLSearchParams();
    if (query?.page !== undefined) params.set("page", String(query.page));
    if (query?.pageSize !== undefined) params.set("pageSize", String(query.pageSize));
    if (query?.q) params.set("q", query.q);
    if (query?.stage) params.set("stage", query.stage);
    const qs = params.toString();
    return request<PaginatedResult<LeadSummary>>(
      `/api/v1/app/funnels/leads${qs ? `?${qs}` : ""}`,
      parsePaginatedResult,
    );
  };

  const get = (id: LeadId, opts?: { readonly signal?: AbortSignal }): Promise<Result<Lead, SdkError>> =>
    request<Lead>(leadsPath(id), parseLead, opts);

  const update = (
    id: LeadId,
    input: { readonly stage: Stage },
    opts?: { readonly signal?: AbortSignal },
  ): Promise<Result<Lead, SdkError>> =>
    request<Lead>(leadsPath(id), parseLead, {
      method: "PATCH",
      body: input,
      ...(opts?.signal !== undefined ? { signal: opts.signal } : {}),
    });

  return {
    auth: { login },
    app: {
      funnels: {
        leads: { list, get, update },
      },
    },
  };
}
