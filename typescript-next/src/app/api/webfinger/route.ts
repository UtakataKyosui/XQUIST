import { NextRequest, NextResponse } from "next/server";

export async function GET(request: NextRequest) {
    const resource = request.nextUrl.searchParams.get("resource");

    if (!resource) {
        return NextResponse.json(
            { error: "Missing resource parameter" },
            { status: 400 }
        );
    }

    // Parse acct:user@domain format
    const cleanResource = resource.replace(/^acct:/, "");
    const parts = cleanResource.split("@");

    if (parts.length !== 2) {
        return NextResponse.json(
            { error: "Invalid resource format" },
            { status: 400 }
        );
    }

    const [username, domain] = parts;
    const actorUrl = `https://${domain}/users/${username}`;

    return NextResponse.json({
        subject: `acct:${username}@${domain}`,
        aliases: [actorUrl],
        links: [
            {
                rel: "self",
                type: "application/activity+json",
                href: actorUrl,
            },
            {
                rel: "self",
                type: "application/x-xq",
                href: actorUrl,
            },
        ],
    });
}
