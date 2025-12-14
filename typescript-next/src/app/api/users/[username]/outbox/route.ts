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
        // Return Protocol Buffer format
        return new NextResponse("Binary protobuf data would be here", {
            headers: { "Content-Type": "application/x-xq" },
        });
    }

    return NextResponse.json(collection, {
        headers: { "Content-Type": "application/activity+json" },
    });
}
