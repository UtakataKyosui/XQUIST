/**
 * WebFinger handler
 */

import { Context } from "hono";

export async function webfingerHandler(c: Context) {
    const resource = c.req.query("resource");

    if (!resource) {
        return c.json({ error: "Missing resource parameter" }, 400);
    }

    // Parse acct:user@domain format
    const cleanResource = resource.replace(/^acct:/, "");
    const parts = cleanResource.split("@");

    if (parts.length !== 2) {
        return c.json({ error: "Invalid resource format" }, 400);
    }

    const [username, domain] = parts;
    const actorUrl = `https://${domain}/users/${username}`;

    return c.json({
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
