/**
 * NodeInfo handler
 */

import { Context } from "hono";

export async function nodeinfoHandler(c: Context) {
    return c.json({
        version: "2.1",
        software: {
            name: "xq-hono",
            version: "0.1.0",
        },
        protocols: ["xq", "activitypub"],
        openRegistrations: false,
    });
}
