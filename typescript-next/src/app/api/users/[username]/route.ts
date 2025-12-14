import { NextRequest, NextResponse } from "next/server";

interface RouteParams {
    params: {
        username: string;
    };
}

export async function GET(request: NextRequest, { params }: RouteParams) {
    const { username } = params;
    const baseUrl = "https://example.com";
    const actorId = `${baseUrl}/users/${username}`;

    const accept = request.headers.get("Accept") || "application/activity+json";

    // Create actor data
    const actor = {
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
        // Return Protocol Buffer format
        return new NextResponse("Binary protobuf data would be here", {
            headers: { "Content-Type": "application/x-xq" },
        });
    }

    return NextResponse.json(actor, {
        headers: { "Content-Type": "application/activity+json" },
    });
}
