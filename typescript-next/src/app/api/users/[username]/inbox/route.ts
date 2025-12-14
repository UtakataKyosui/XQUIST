import { NextRequest, NextResponse } from "next/server";

interface RouteParams {
    params: {
        username: string;
    };
}

export async function POST(request: NextRequest, { params }: RouteParams) {
    const { username } = params;
    const contentType = request.headers.get("Content-Type") || "";

    console.log(
        `Received activity for ${username} (content-type: ${contentType})`
    );

    if (contentType.includes("application/x-xq")) {
        // Parse XQ Protocol Buffer
        const body = await request.arrayBuffer();
        console.log(`XQ binary data received: ${body.byteLength} bytes`);

        // In real implementation:
        // 1. Decode protobuf using @bufbuild/protobuf
        // 2. Verify HTTP Signature
        // 3. Process activity based on type

        return new NextResponse("Accepted", { status: 202 });
    }

    // For JSON-LD/ActivityPub format
    try {
        const activity = await request.json();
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

        return new NextResponse("Accepted", { status: 202 });
    } catch (e) {
        console.error("Failed to parse activity:", e);
        return new NextResponse("Bad Request", { status: 400 });
    }
}
