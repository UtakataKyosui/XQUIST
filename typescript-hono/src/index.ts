/**
 * XQ Protocol - Hono Implementation
 *
 * A sample implementation of the XQ protocol using Hono.
 */

import { Hono } from "hono";
import { cors } from "hono/cors";
import { logger } from "hono/logger";

import { healthHandler } from "./handlers/health";
import { nodeinfoHandler } from "./handlers/nodeinfo";
import { webfingerHandler } from "./handlers/webfinger";
import { actorHandler } from "./handlers/actor";
import { inboxHandler } from "./handlers/inbox";
import { outboxHandler } from "./handlers/outbox";

const app = new Hono();

// Middleware
app.use("*", logger());
app.use("*", cors());

// Routes
app.get("/health", healthHandler);
app.get("/nodeinfo", nodeinfoHandler);
app.get("/.well-known/webfinger", webfingerHandler);
app.get("/users/:username", actorHandler);
app.post("/users/:username/inbox", inboxHandler);
app.get("/users/:username/outbox", outboxHandler);

// Start server
const port = 3000;
console.log(`🚀 XQ Hono server running on http://localhost:${port}`);

export default {
    port,
    fetch: app.fetch,
};
