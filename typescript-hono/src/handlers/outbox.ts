/**
 * Outbox handler
 */

import { Context } from "hono";

export async function outboxHandler(c: Context) {
    const username = c.req.param("username");
    const baseUrl = "https://example.com";
    const actorId = `${baseUrl}/users/${username}`;

    const accept = c.req.header("Accept") || "application/activity+json";

    // Create sample collection
    const collection = {
        "@context": "https://www.w3.org/ns/activitystreams",
        id: `${actorId}/outbox`,
        type: "OrderedCollection",
        totalItems: 1,
        orderedItems: [
            {
                "@context": "https://www.w3.org/ns/activitystreams",
                id: `${actorId}/activities/1`,
                type: "Create",
                actor: actorId,
                object: {
                    id: `${actorId}/notes/1`,
                    type: "Note",
                    content: "<p>Hello from XQ!</p>",
                    attributedTo: actorId,
                },
                to: ["https://www.w3.org/ns/activitystreams#Public"],
            },
        ],
    };

    if (accept.includes("application/x-xq")) {
        // For XQ format
        c.header("Content-Type", "application/x-xq");
        return c.body("Binary protobuf data would be here");
    }

    c.header("Content-Type", "application/activity+json");
    return c.json(collection);
}
