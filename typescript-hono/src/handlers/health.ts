/**
 * Health check handler
 */

import { Context } from "hono";

export async function healthHandler(c: Context) {
    return c.json({
        status: "ok",
        version: "0.1.0",
    });
}
