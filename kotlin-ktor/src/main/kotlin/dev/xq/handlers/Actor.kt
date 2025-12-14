package dev.xq.handlers

import io.ktor.http.*
import io.ktor.server.application.*
import io.ktor.server.response.*
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

@Serializable
data class PublicKeyResponse(
    val id: String,
    val owner: String,
    val publicKeyPem: String
)

@Serializable
data class ActorResponse(
    @SerialName("@context")
    val context: List<String>,
    val id: String,
    val type: String,
    val preferredUsername: String,
    val name: String,
    val summary: String,
    val inbox: String,
    val outbox: String,
    val followers: String,
    val following: String,
    val publicKey: PublicKeyResponse
)

suspend fun getActor(call: ApplicationCall) {
    val username = call.parameters["username"] ?: return
    val baseUrl = "https://example.com"
    val actorId = "$baseUrl/users/$username"
    
    val accept = call.request.headers["Accept"] ?: "application/activity+json"
    
    if (accept.contains("application/x-xq")) {
        // Return Protocol Buffer format
        call.response.header(HttpHeaders.ContentType, "application/x-xq")
        call.respondText("Binary protobuf data would be here")
        return
    }
    
    call.response.header(HttpHeaders.ContentType, "application/activity+json")
    call.respond(ActorResponse(
        context = listOf(
            "https://www.w3.org/ns/activitystreams",
            "https://w3id.org/security/v1"
        ),
        id = actorId,
        type = "Person",
        preferredUsername = username,
        name = "User $username",
        summary = "A sample XQ user",
        inbox = "$actorId/inbox",
        outbox = "$actorId/outbox",
        followers = "$actorId/followers",
        following = "$actorId/following",
        publicKey = PublicKeyResponse(
            id = "$actorId#main-key",
            owner = actorId,
            publicKeyPem = "-----BEGIN PUBLIC KEY-----\n...\n-----END PUBLIC KEY-----"
        )
    ))
}
