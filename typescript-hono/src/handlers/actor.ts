/**
 * Actor handler
 */

import { Context } from "hono";

interface ActorResponse {
    "@context": string[];
    id: string;
    type: string;
    preferredUsername: string;
    name: string;
    summary: string;
    inbox: string;
    outbox: string;
    followers: string;
    following: string;
    publicKey: {
        id: string;
        owner: string;
        publicKeyPem: string;
    };
}

export async function actorHandler(c: Context) {
    const username = c.req.param("username");
    const baseUrl = "https://example.com";
    const actorId = `${baseUrl}/users/${username}`;

    const accept = c.req.header("Accept") || "application/activity+json";

    // Create actor data
    const actor: ActorResponse = {
        "@context": [
            "https://www.w3.org/ns/activitystreams",
            "https://w3id.org/security/v1",
        ],
        id: actorId,
        type: "Person",
        preferredUsername: username,
        name: `User ${username}`,
        summary: "A sample XQ user",
        inbox: `${actorId}/inbox`,
        outbox: `${actorId}/outbox`,
        followers: `${actorId}/followers`,
        following: `${actorId}/following`,
        publicKey: {
            id: `${actorId}#main-key`,
            owner: actorId,
            publicKeyPem:
                "-----BEGIN PUBLIC KEY-----\n...\n-----END PUBLIC KEY-----",
        },
    };

    if (accept.includes("application/x-xq")) {
        // For XQ format, we would encode to protobuf
        // This is a placeholder - in real implementation, use @bufbuild/protobuf
        c.header("Content-Type", "application/x-xq");
        return c.body("Binary protobuf data would be here");
    }

    // Return JSON-LD format
    c.header("Content-Type", "application/activity+json");
    return c.json(actor);
}
