import { NextResponse } from "next/server";

export async function GET() {
    return NextResponse.json({
        version: "2.1",
        software: {
            name: "xq-next",
            version: "0.1.0",
        },
        protocols: ["xq", "activitypub"],
        openRegistrations: false,
    });
}
