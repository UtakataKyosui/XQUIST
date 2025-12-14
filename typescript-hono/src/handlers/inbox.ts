/**
 * Inbox handler
 */

import { Context } from "hono";

export async function inboxHandler(c: Context) {
    const username = c.req.param("username");
    const contentType = c.req.header("Content-Type") || "";

    console.log(
        `Received activity for ${username} (content-type: ${contentType})`
    );

    if (contentType.includes("application/x-xq")) {
        // Parse XQ Protocol Buffer
        const body = await c.req.arrayBuffer();
        console.log(`XQ binary data received: ${body.byteLength} bytes`);

        // In real implementation:
        // 1. Decode protobuf using @bufbuild/protobuf
        // 2. Verify HTTP Signature
        // 3. Process activity based on type

        return c.text("Accepted", 202);
    }

    // For JSON-LD/ActivityPub format
    try {
        const activity = await c.req.json();
        console.log(
            `JSON-LD Activity received: ${activity.type} from ${activity.actor}`
        );

        // Process based on activity type
        switch (activity.type) {
            case "Follow":
                console.log(`Follow request from ${activity.actor}`);
                break;
            case "Create":
                console.log(`Create activity from ${activity.actor}`);
                break;
            case "Like":
                console.log(`Like from ${activity.actor}`);
                break;
            case "Announce":
                console.log(`Boost from ${activity.actor}`);
                break;
            default:
                console.log(`Unhandled activity type: ${activity.type}`);
        }

        return c.text("Accepted", 202);
    } catch (e) {
        console.error("Failed to parse activity:", e);
        return c.text("Bad Request", 400);
    }
}
