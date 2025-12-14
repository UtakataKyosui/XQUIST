package dev.xq.handlers

import io.ktor.http.*
import io.ktor.server.application.*
import io.ktor.server.response.*
import kotlinx.serialization.Serializable

@Serializable
data class WebFingerLink(
    val rel: String,
    val type: String? = null,
    val href: String? = null
)

@Serializable
data class WebFingerResponse(
    val subject: String,
    val aliases: List<String>,
    val links: List<WebFingerLink>
)

suspend fun webfinger(call: ApplicationCall) {
    val resource = call.request.queryParameters["resource"]
    
    if (resource == null) {
        call.respond(HttpStatusCode.BadRequest, mapOf("error" to "Missing resource parameter"))
        return
    }
    
    // Parse acct:user@domain format
    val cleanResource = resource.removePrefix("acct:")
    val parts = cleanResource.split("@")
    
    if (parts.size != 2) {
        call.respond(HttpStatusCode.BadRequest, mapOf("error" to "Invalid resource format"))
        return
    }
    
    val (username, domain) = parts
    val actorUrl = "https://$domain/users/$username"
    
    call.respond(WebFingerResponse(
        subject = "acct:$username@$domain",
        aliases = listOf(actorUrl),
        links = listOf(
            WebFingerLink(
                rel = "self",
                type = "application/activity+json",
                href = actorUrl
            ),
            WebFingerLink(
                rel = "self",
                type = "application/x-xq",
                href = actorUrl
            )
        )
    ))
}
