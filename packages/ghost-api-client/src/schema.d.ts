export interface paths {
    "/api/v1/capabilities": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Report read-only console features and actual attached execution configuration. */
        get: operations["getCapabilities"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/console/jobs": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /**
         * List bounded job summaries in descending (created_at, id) order.
         * @description Continuations are live, not snapshots. Each admitted read still scans and sorts
         *     the finite store. Record count, serialized bytes, directory work and concurrent
         *     blocking reads are bounded before returning bounded page/text projections.
         */
        get: operations["listConsoleJobs"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/console/jobs/{id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Read bounded job metadata without returning input, result or artifact contents. */
        get: operations["getConsoleJob"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/console/openapi.json": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Read the versioned read-only console OpenAPI document. */
        get: operations["getConsoleOpenApi"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
}
export type webhooks = Record<string, never>;
export interface components {
    schemas: {
        Capabilities: {
            console_mode: components["schemas"]["ConsoleMode"];
            execution: components["schemas"]["ExecutionCapabilities"];
            features: components["schemas"]["ConsoleFeatures"];
            /** Format: int32 */
            schema_version: number;
            service: string;
            version: string;
        };
        /** @enum {string} */
        Consistency: "live";
        ConsoleFeatures: {
            artifacts: boolean;
            cancel: boolean;
            history: boolean;
            inspection: boolean;
            job_details: boolean;
            jobs: boolean;
            research: boolean;
            submit: boolean;
            workflows: boolean;
        };
        /** @enum {string} */
        ConsoleMode: "read_only";
        ErrorResponse: {
            error: string;
        };
        ExecutionCapabilities: {
            /** @description Attached scheduler configuration, not a worker-health assertion. */
            enabled: boolean;
            max_concurrent: number;
            max_queued: number;
        };
        JobDetail: {
            /** Format: date-time */
            created_at: string;
            description: string | null;
            description_truncated: boolean;
            /** @description Untrusted operator text; truncation does not redact secrets. */
            error: string | null;
            error_truncated: boolean;
            /** Format: uuid */
            id: string;
            /** @description Only availability is exposed, never raw result contents or paths. */
            result_available: boolean;
            status: components["schemas"]["JobStatus"];
            type: string;
            /** Format: date-time */
            updated_at: string;
        };
        /** @enum {string} */
        JobStatus: "pending" | "running" | "succeeded" | "failed" | "cancelled";
        JobSummary: {
            /** Format: date-time */
            created_at: string;
            /** @description Untrusted operator text, limited to 512 Unicode scalar values. */
            description: string | null;
            description_truncated: boolean;
            /** Format: uuid */
            id: string;
            status: components["schemas"]["JobStatus"];
            type: string;
            /** Format: date-time */
            updated_at: string;
        };
        JobsPage: {
            consistency: components["schemas"]["Consistency"];
            jobs: components["schemas"]["JobSummary"][];
            next_cursor: string | null;
        };
    };
    responses: never;
    parameters: never;
    requestBodies: never;
    headers: never;
    pathItems: never;
}
export type $defs = Record<string, never>;
export interface operations {
    getCapabilities: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Read-only console capabilities */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Capabilities"];
                };
            };
            /** @description Missing or invalid bearer token */
            401: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorResponse"];
                };
            };
        };
    };
    listConsoleJobs: {
        parameters: {
            query?: {
                /** @description Page size (default 50) */
                limit?: number;
                /** @description Exact lowercase status filter */
                status?: components["schemas"]["JobStatus"];
                /** @description Opaque live continuation bound to the exact status filter */
                cursor?: string;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Bounded live page */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["JobsPage"];
                };
            };
            /** @description Invalid query or cursor */
            400: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorResponse"];
                };
            };
            /** @description Missing or invalid bearer token */
            401: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorResponse"];
                };
            };
            /** @description Job store unavailable */
            500: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorResponse"];
                };
            };
            /** @description Bounded history unavailable or resource budget exceeded */
            503: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorResponse"];
                };
            };
        };
    };
    getConsoleJob: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Job UUID */
                id: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Bounded job metadata */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["JobDetail"];
                };
            };
            /** @description Invalid job ID */
            400: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorResponse"];
                };
            };
            /** @description Missing or invalid bearer token */
            401: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorResponse"];
                };
            };
            /** @description Job not found */
            404: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorResponse"];
                };
            };
            /** @description Job store unavailable */
            500: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorResponse"];
                };
            };
            /** @description Bounded history unavailable or resource budget exceeded */
            503: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorResponse"];
                };
            };
        };
    };
    getConsoleOpenApi: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description OpenAPI 3.1 console contract */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": Record<string, never>;
                };
            };
            /** @description Missing or invalid bearer token */
            401: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ErrorResponse"];
                };
            };
        };
    };
}
