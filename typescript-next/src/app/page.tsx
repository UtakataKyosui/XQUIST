import Link from "next/link";

export default function Home() {
    return (
        <main
            style={{
                maxWidth: "800px",
                margin: "0 auto",
                padding: "2rem",
            }}
        >
            <h1 style={{ marginBottom: "1rem" }}>🚀 XQ Next</h1>
            <p style={{ marginBottom: "2rem", color: "#666" }}>
                XQ Protocol implementation with Next.js
            </p>

            <section style={{ marginBottom: "2rem" }}>
                <h2 style={{ marginBottom: "1rem" }}>API Endpoints</h2>
                <ul style={{ listStyle: "none" }}>
                    <li style={{ marginBottom: "0.5rem" }}>
                        <Link
                            href="/api/health"
                            style={{ color: "#0070f3" }}
                        >
                            GET /api/health
                        </Link>{" "}
                        - Health check
                    </li>
                    <li style={{ marginBottom: "0.5rem" }}>
                        <Link
                            href="/api/nodeinfo"
                            style={{ color: "#0070f3" }}
                        >
                            GET /api/nodeinfo
                        </Link>{" "}
                        - NodeInfo 2.1
                    </li>
                    <li style={{ marginBottom: "0.5rem" }}>
                        <Link
                            href="/api/webfinger?resource=acct:alice@example.com"
                            style={{ color: "#0070f3" }}
                        >
                            GET /api/webfinger
                        </Link>{" "}
                        - WebFinger
                    </li>
                    <li style={{ marginBottom: "0.5rem" }}>
                        <Link
                            href="/api/users/alice"
                            style={{ color: "#0070f3" }}
                        >
                            GET /api/users/:username
                        </Link>{" "}
                        - Actor info
                    </li>
                    <li style={{ marginBottom: "0.5rem" }}>
                        <code>POST /api/users/:username/inbox</code> - Receive activity
                    </li>
                    <li style={{ marginBottom: "0.5rem" }}>
                        <Link
                            href="/api/users/alice/outbox"
                            style={{ color: "#0070f3" }}
                        >
                            GET /api/users/:username/outbox
                        </Link>{" "}
                        - Activity history
                    </li>
                </ul>
            </section>

            <section>
                <h2 style={{ marginBottom: "1rem" }}>Content Negotiation</h2>
                <ul style={{ listStyle: "disc", paddingLeft: "1.5rem" }}>
                    <li>
                        <code>Accept: application/x-xq</code> → Protocol Buffers format
                    </li>
                    <li>
                        <code>Accept: application/activity+json</code> → JSON-LD format
                    </li>
                </ul>
            </section>
        </main>
    );
}
